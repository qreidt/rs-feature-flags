//! What requests arriving at the same moment leave behind. Each test holds a lock, sends its
//! requests, waits until PostgreSQL shows them waiting for it, and lets go, so the race it's about
//! happens on every run.

use std::collections::{BTreeMap, BTreeSet};
use std::future::IntoFuture;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use app::actions::open_streams;
use app::actions::payloads::shared_key;
use app::actions::revisions::{self, Snapshot};
use app::jobs::DeliverWebhook;
use app::listeners::sdk_payloads::{self, PayloadWatch};
use app::models::{
    AuditEvent, Environment, Flag, FlagEnvironment, FlagRevision, Invitation, ReaderUsage, RevisionStatus, Role,
    SdkConnection, TargetingRule, User, ValueType, Webhook,
};
use app::testing;
use laravel::cache;
use laravel::db::{self, Transaction};
use laravel::model::{create, update};
use laravel::queue;
use laravel::task;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::json;
use tokio::task::JoinHandle;

const FLAG: &str = "/flags/checkout-redesign";

fn concurrent() -> Application {
    testing::concurrent().create()
}

fn with_two_connections() -> Application {
    testing::concurrent().with_env("DB_MAX_CONNECTIONS", "2").create()
}

fn with_its_own_cache() -> Application {
    testing::concurrent().with_env("CACHE_STORE", "memory").create()
}

/// Sends the requests at once, each on a task of its own.
fn send(requests: impl IntoIterator<Item = TestRequest>) -> Vec<JoinHandle<TestResponse>> {
    requests
        .into_iter()
        .map(|request| task::spawn(request.into_future()))
        .collect()
}

async fn responses(sent: Vec<JoinHandle<TestResponse>>) -> laravel::Result<Vec<TestResponse>> {
    let mut responses = Vec::new();
    for response in sent {
        responses.push(task::timeout(60.seconds(), response).await??);
    }

    Ok(responses)
}

/// The responses' statuses in order. A saved form is a 303 here and a refused one a 422, since both
/// answer a browser with a redirect.
fn statuses(responses: &[TestResponse]) -> Vec<u16> {
    let mut statuses: Vec<u16> = responses
        .iter()
        .map(|response| match response.status() {
            status if !status.is_redirection() => status.as_u16(),
            _ if response.error().is_some() => 422,
            _ => 303,
        })
        .collect();
    statuses.sort_unstable();

    statuses
}

/// Waits until `count` connections to this database wait for a lock. `held` is the transaction
/// holding it, which asks on its own connection, since the waiting ones may be the whole pool.
async fn waiting(held: &mut Transaction<'_>, count: i64) -> laravel::Result<()> {
    for _ in 0..1_000 {
        // PostgreSQL keeps one reading of its activity per transaction until told to drop it.
        db::query!(held, "SELECT pg_stat_clear_snapshot()").statement().await?;
        let waiting = db::query!(
            held,
            "SELECT count(*) FROM pg_stat_activity WHERE datname = current_database() AND wait_event_type = 'Lock'"
        )
        .scalar::<i64>()
        .await?;
        if waiting == Some(count) {
            return Ok(());
        }
        task::sleep(10.milliseconds()).await;
    }

    panic!("{count} requests never waited for the lock at once");
}

async fn lock_flag(held: &mut Transaction<'_>, flag: &Flag) -> laravel::Result<()> {
    db::query!(held, "SELECT id FROM flags WHERE id = {flag.id} FOR UPDATE")
        .statement()
        .await?;

    Ok(())
}

async fn lock_revision(held: &mut Transaction<'_>, revision: &FlagRevision) -> laravel::Result<()> {
    db::query!(
        held,
        "SELECT id FROM flag_revisions WHERE id = {revision.id} FOR UPDATE"
    )
    .statement()
    .await?;

    Ok(())
}

/// The flag `checkout-redesign`, with the environments `production`, which only admins publish to,
/// and `staging`.
async fn checkout() -> laravel::Result<Flag> {
    create!(Environment::factory() { key: "production", protected: true }).await?;
    create!(Environment::factory() { key: "staging" }).await?;
    let flag = create!(Flag::factory() { key: "checkout-redesign" }).await?;

    Flag::find_or_fail(flag.id).await
}

fn switch(app: &Application, user: &User, environment: &str, enabled: bool) -> TestRequest {
    app.put(format!("{FLAG}/environments/{environment}"))
        .acting_as(user)
        .form([("enabled", enabled.to_string())])
}

fn add_rule(app: &Application, user: &User, description: &str) -> TestRequest {
    app.post(format!("{FLAG}/environments/staging/rules"))
        .acting_as(user)
        .json(json!({ "description": description, "conditions": [], "value": "true" }))
}

fn publish(app: &Application, user: &User, number: i32) -> TestRequest {
    app.post(format!("{FLAG}/revisions/{number}/publications"))
        .acting_as(user)
}

fn discard(app: &Application, user: &User, number: i32) -> TestRequest {
    app.delete(format!("{FLAG}/revisions/{number}")).acting_as(user)
}

async fn live(flag: &Flag) -> laravel::Result<FlagRevision> {
    let flag = Flag::find_or_fail(flag.id).await?;

    FlagRevision::find_with_rows(flag.live_revision_id()?).await
}

async fn drafts(flag: &Flag) -> laravel::Result<Vec<FlagRevision>> {
    flag.revisions()
        .filter(FlagRevision::status.eq(RevisionStatus::Draft))
        .get()
        .await
}

async fn is_on(revision: &FlagRevision, environment: &str) -> laravel::Result<bool> {
    let environment = Environment::query()
        .filter(Environment::key.eq(environment))
        .first_or_fail()
        .await?;
    let state = Snapshot::from(&FlagRevision::find_with_rows(revision.id).await?);

    Ok(state
        .environments
        .get(&environment.id)
        .is_some_and(|state| state.enabled))
}

async fn events(action: &str) -> laravel::Result<Vec<AuditEvent>> {
    AuditEvent::query().filter(AuditEvent::action.eq(action)).get().await
}

#[laravel::test(app = concurrent)]
async fn first_changes_at_once_open_one_draft_holding_them_all(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;

    let mut held = db::begin().await?;
    lock_flag(&mut held, &flag).await?;
    let sent = send((1..=20).map(|n| add_rule(&app, &editor, &format!("rule {n}"))));
    // Every connection the pool has left. The other requests wait for one of them.
    waiting(&mut held, 9).await?;
    held.commit().await?;
    assert_eq!(statuses(&responses(sent).await?), [303; 20]);

    let drafts = drafts(&flag).await?;
    assert_eq!(drafts.len(), 1);
    let rules = TargetingRule::query()
        .has_where(
            TargetingRule::flag_environment,
            FlagEnvironment::flag_revision_id.eq(drafts[0].id),
        )
        .get()
        .await?;
    let descriptions: BTreeSet<_> = rules.iter().filter_map(|rule| rule.description.clone()).collect();
    let positions: BTreeSet<_> = rules.iter().map(|rule| rule.position).collect();
    assert_eq!(descriptions.len(), 20);
    assert_eq!(positions, (1..=20).collect());
    assert_eq!(events("revision.opened").await?.len(), 1);

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn publishing_a_draft_twice_at_once_publishes_it_once(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let queue = queue::fake();
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;
    create!(Webhook::factory() { name: "Everywhere" }).await?;
    switch(&app, &editor, "staging", true).await.assert_redirect_to(FLAG);

    let mut held = db::begin().await?;
    lock_flag(&mut held, &flag).await?;
    let sent = send([publish(&app, &editor, 2), publish(&app, &editor, 2)]);
    waiting(&mut held, 2).await?;
    held.commit().await?;

    assert_eq!(statuses(&responses(sent).await?), [303, 404]);
    assert_eq!(live(&flag).await?.number, 2);
    assert_eq!(events("revision.published").await?.len(), 1);
    queue.assert_pushed_times::<DeliverWebhook>(1);

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn an_edit_right_behind_a_publish_opens_the_next_draft(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;
    switch(&app, &editor, "staging", true).await.assert_redirect_to(FLAG);

    let mut held = db::begin().await?;
    lock_flag(&mut held, &flag).await?;
    let mut sent = send([publish(&app, &editor, 2)]);
    waiting(&mut held, 1).await?;
    sent.extend(send([add_rule(&app, &editor, "late")]));
    waiting(&mut held, 2).await?;
    held.commit().await?;

    assert_eq!(statuses(&responses(sent).await?), [303, 303]);
    let live = live(&flag).await?;
    assert_eq!(live.number, 2);
    assert!(live.flag_environments.iter().all(|row| row.targeting_rules.is_empty()));
    let draft = revisions::open_draft(&flag).await?.expect("the edit opened a draft");
    let draft = FlagRevision::find_with_rows(draft.id).await?;
    assert_eq!(draft.number, 3);
    assert_eq!(draft.flag_environments[0].targeting_rules.len(), 1);
    assert!(
        draft.flag_environments[0].enabled,
        "the draft starts from what was published"
    );

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn an_edit_right_before_a_publish_is_not_lost(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;
    switch(&app, &editor, "staging", true).await.assert_redirect_to(FLAG);

    let mut held = db::begin().await?;
    lock_flag(&mut held, &flag).await?;
    let mut sent = send([add_rule(&app, &editor, "early")]);
    waiting(&mut held, 1).await?;
    sent.extend(send([publish(&app, &editor, 2)]));
    waiting(&mut held, 2).await?;
    held.commit().await?;

    responses(sent).await?[0].assert_redirect_to(FLAG);
    let revision = match revisions::open_draft(&flag).await? {
        Some(draft) => FlagRevision::find_with_rows(draft.id).await?,
        None => live(&flag).await?,
    };
    assert_eq!(revision.flag_environments[0].targeting_rules.len(), 1);

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn an_editors_publish_never_carries_a_production_change(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;
    switch(&app, &editor, "staging", true).await.assert_redirect_to(FLAG);

    let mut held = db::begin().await?;
    lock_flag(&mut held, &flag).await?;
    let mut sent = send([switch(&app, &editor, "production", true)]);
    waiting(&mut held, 1).await?;
    sent.extend(send([publish(&app, &editor, 2)]));
    waiting(&mut held, 2).await?;
    held.commit().await?;
    responses(sent).await?;

    assert!(
        !is_on(&live(&flag).await?, "production").await?,
        "only an admin may publish to production"
    );

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn a_publish_tells_webhooks_every_change_it_makes_live(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let queue = queue::fake();
    let admin = User::factory().create().await?;
    let flag = checkout().await?;
    create!(Webhook::factory() { name: "Everywhere" }).await?;
    switch(&app, &admin, "staging", true).await.assert_redirect_to(FLAG);

    let mut held = db::begin().await?;
    lock_flag(&mut held, &flag).await?;
    let mut sent = send([switch(&app, &admin, "production", true)]);
    waiting(&mut held, 1).await?;
    sent.extend(send([publish(&app, &admin, 2)]));
    waiting(&mut held, 2).await?;
    held.commit().await?;
    assert_eq!(statuses(&responses(sent).await?), [303, 303]);

    let told: BTreeSet<String> = queue
        .pushed::<DeliverWebhook>()
        .iter()
        .map(|pushed| {
            let body: serde_json::Value = serde_json::from_str(&pushed.job().body).expect("a JSON body");
            body["environment"]["key"].as_str().expect("a key").to_owned()
        })
        .collect();
    assert!(is_on(&live(&flag).await?, "production").await?);
    assert_eq!(told, BTreeSet::from(["production".to_owned(), "staging".to_owned()]));

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn a_publish_records_every_change_it_makes_live(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let admin = User::factory().create().await?;
    let flag = checkout().await?;
    switch(&app, &admin, "staging", true).await.assert_redirect_to(FLAG);

    let mut held = db::begin().await?;
    lock_flag(&mut held, &flag).await?;
    let mut sent = send([switch(&app, &admin, "production", true)]);
    waiting(&mut held, 1).await?;
    sent.extend(send([publish(&app, &admin, 2)]));
    waiting(&mut held, 2).await?;
    held.commit().await?;
    responses(sent).await?;

    let published = events("revision.published").await?;
    let recorded = published
        .iter()
        .any(|event| event.details["summary"].to_string().contains("production"));
    assert_eq!(is_on(&live(&flag).await?, "production").await?, recorded);

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn a_discard_right_before_a_publish_wins(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;
    switch(&app, &editor, "staging", true).await.assert_redirect_to(FLAG);
    let draft = drafts(&flag).await?.remove(0);

    let mut held = db::begin().await?;
    lock_revision(&mut held, &draft).await?;
    let mut sent = send([discard(&app, &editor, 2)]);
    waiting(&mut held, 1).await?;
    sent.extend(send([publish(&app, &editor, 2)]));
    waiting(&mut held, 2).await?;
    held.commit().await?;

    assert_eq!(statuses(&responses(sent).await?), [303, 404]);
    assert_eq!(live(&flag).await?.number, 1, "a discarded draft never goes live");

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn a_publish_right_before_a_discard_wins(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;
    switch(&app, &editor, "staging", true).await.assert_redirect_to(FLAG);
    let draft = drafts(&flag).await?.remove(0);

    let mut held = db::begin().await?;
    lock_revision(&mut held, &draft).await?;
    let mut sent = send([publish(&app, &editor, 2)]);
    waiting(&mut held, 1).await?;
    sent.extend(send([discard(&app, &editor, 2)]));
    waiting(&mut held, 2).await?;
    held.commit().await?;

    assert_eq!(statuses(&responses(sent).await?), [303, 404]);
    let live = live(&flag).await?;
    assert_eq!((live.number, live.status), (2, RevisionStatus::Published));

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn an_edit_right_behind_a_discard_opens_the_next_draft(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;
    switch(&app, &editor, "staging", true).await.assert_redirect_to(FLAG);
    let discarded = drafts(&flag).await?.remove(0);

    let mut held = db::begin().await?;
    lock_revision(&mut held, &discarded).await?;
    let mut sent = send([discard(&app, &editor, 2)]);
    waiting(&mut held, 1).await?;
    sent.extend(send([add_rule(&app, &editor, "late")]));
    waiting(&mut held, 2).await?;
    held.commit().await?;

    assert_eq!(statuses(&responses(sent).await?), [303, 303]);
    let draft = revisions::open_draft(&flag).await?.expect("the edit opened a draft");
    let draft = FlagRevision::find_with_rows(draft.id).await?;
    assert_eq!(draft.number, 3);
    assert_eq!(draft.flag_environments[0].targeting_rules.len(), 1);
    assert!(
        !draft.flag_environments[0].enabled,
        "the draft starts from the live revision, not from the discarded one"
    );

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn restoring_twice_at_once_opens_one_draft(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;
    switch(&app, &editor, "staging", true).await.assert_redirect_to(FLAG);
    publish(&app, &editor, 2).await.assert_redirect_to(FLAG);
    let restore = || app.post(format!("{FLAG}/revisions/1/restorations")).acting_as(&editor);

    let mut held = db::begin().await?;
    lock_flag(&mut held, &flag).await?;
    let sent = send([restore(), restore()]);
    waiting(&mut held, 2).await?;
    held.commit().await?;

    assert_eq!(statuses(&responses(sent).await?), [303, 409]);
    assert_eq!(drafts(&flag).await?.len(), 1);

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn moving_rules_at_once_keeps_every_rule_at_its_own_position(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;
    for n in 1..=5 {
        add_rule(&app, &editor, &format!("rule {n}"))
            .await
            .assert_redirect_to(FLAG);
    }
    let rules = TargetingRule::query()
        .order_by(TargetingRule::position.asc())
        .get()
        .await?;
    let moves = [
        (0, "down"),
        (1, "up"),
        (2, "down"),
        (3, "up"),
        (4, "up"),
        (0, "down"),
        (4, "up"),
    ];

    let mut held = db::begin().await?;
    lock_flag(&mut held, &flag).await?;
    let sent = send(moves.map(|(at, direction)| {
        app.put(format!("{FLAG}/environments/staging/rules/{}/position", rules[at].id))
            .acting_as(&editor)
            .form([("direction", direction)])
    }));
    waiting(&mut held, 7).await?;
    held.commit().await?;

    assert_eq!(statuses(&responses(sent).await?), [303; 7]);
    let moved = TargetingRule::query()
        .order_by(TargetingRule::position.asc())
        .get()
        .await?;
    let positions: Vec<_> = moved.iter().map(|rule| rule.position).collect();
    let origins: BTreeSet<_> = moved.iter().map(|rule| rule.origin_id).collect();
    assert_eq!(positions, [1, 2, 3, 4, 5]);
    assert_eq!(origins, rules.iter().map(|rule| rule.origin_id).collect());

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn creating_one_key_twice_at_once_makes_one_flag(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let editor = User::factory().editor().create().await?;
    let create = || {
        app.post("/flags").acting_as(&editor).form([
            ("key", "checkout-redesign"),
            ("value_type", "boolean"),
            ("default_value", "false"),
        ])
    };

    // Inserts wait for this lock and reads don't, so both requests find the key free.
    let mut held = db::begin().await?;
    db::query!(held, "LOCK TABLE flags IN SHARE MODE").statement().await?;
    let sent = send([create(), create()]);
    waiting(&mut held, 2).await?;
    held.commit().await?;
    let responses = responses(sent).await?;

    app.assert_database_count("flags", 1).await;
    app.assert_database_count("flag_revisions", 1).await;
    assert_eq!(statuses(&responses), [303, 422]);

    // The `unique` rule refuses a third one, and the second got the same words.
    let words = |response: &TestResponse| response.error().map(ToString::to_string);
    assert_eq!(responses.iter().find_map(words), words(&create().await));

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn creating_one_key_twice_at_once_is_a_field_error(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let admin = User::factory().create().await?;
    let forms = [
        ("/projects", json!({ "key": "checkout", "name": "Checkout" })),
        ("/environments", json!({ "key": "checkout" })),
        (
            "/saved-groups",
            json!({ "key": "checkout", "name": "Checkout", "kind": "ids", "attribute": "id", "ids": "u_1" }),
        ),
        ("/attributes", json!({ "key": "checkout", "data_type": "string" })),
    ];

    let mut held = db::begin().await?;
    db::query!(
        held,
        "LOCK TABLE projects, environments, saved_groups, attributes IN SHARE MODE"
    )
    .statement()
    .await?;
    let sent = forms.map(|(path, form)| {
        let create = || app.post(path).acting_as(&admin).json(&form);
        (path, send([create(), create()]))
    });
    waiting(&mut held, 8).await?;
    held.commit().await?;

    for (path, sent) in sent {
        let responses = responses(sent).await?;
        assert_eq!(statuses(&responses), [303, 422], "{path}");
        let refused = responses.iter().find(|response| response.error().is_some());
        refused
            .expect("one of the two is refused")
            .assert_invalid_messages(&[("key", "The key has already been taken.")]);
    }

    Ok(())
}

#[laravel::test(app = with_two_connections)]
async fn writes_finish_when_they_outnumber_the_connections(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;

    let sent = send((1..=50).map(|n| match n % 2 {
        0 => add_rule(&app, &editor, &format!("rule {n}")),
        _ => switch(&app, &editor, "staging", n % 4 == 1),
    }));

    assert_eq!(statuses(&responses(sent).await?), [303; 50]);
    assert_eq!(drafts(&flag).await?.len(), 1);
    app.assert_database_count("targeting_rules", 25).await;

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn guesses_at_once_stay_within_the_sign_in_limit(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    create!(User::factory() { email: "admin@example.com" }).await?;
    // Checking a password starts with finding its user, and nothing else about signing in reads them.
    let checked = testing::count_reads_of("users");

    let sent = send((1..=50).map(|n| {
        app.post("/login")
            .form([("email", "admin@example.com"), ("password", &format!("guess-{n}"))])
    }));
    assert_eq!(statuses(&responses(sent).await?), [422; 50]);

    let checked = checked.load(Ordering::Relaxed);
    assert_eq!(
        checked, 5,
        "{checked} of the 50 guesses were checked against the password"
    );

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn the_sign_in_limit_counts_guesses_on_every_instance(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let other = testing::another_instance(&app).await;
    create!(User::factory() { email: "admin@example.com" }).await?;
    let sign_in = |instance: &Application, password: &str| {
        instance
            .post("/login")
            .form([("email", "admin@example.com"), ("password", password)])
    };

    for instance in [&app, &other, &app, &other, &app] {
        sign_in(instance, "a-guess").await.assert_invalid(&["email"]);
    }
    for instance in [&app, &other] {
        sign_in(instance, "password")
            .await
            .assert_invalid(&["email"])
            .assert_guest();
    }

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn accepting_an_invitation_twice_at_once_makes_one_user(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let admin = User::factory().create().await?;
    let (invitation, link) = Invitation::issue("ana@example.com", Role::Editor, &admin).await?;
    let path = link
        .strip_prefix(laravel::config().app.url.trim_end_matches('/'))
        .expect("the link names the app")
        .to_owned();
    let accept = || {
        app.post(&path).form([
            ("name", "Ana Souza"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
    };

    let mut held = db::begin().await?;
    db::query!(held, "SELECT id FROM invitations WHERE id = {invitation.id} FOR UPDATE")
        .statement()
        .await?;
    let sent = send([accept(), accept()]);
    waiting(&mut held, 2).await?;
    held.commit().await?;

    assert_eq!(statuses(&responses(sent).await?), [303, 404]);
    let invited = User::query().filter(User::email.eq("ana@example.com")).count().await?;
    assert_eq!(invited, 1);

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn inviting_one_email_twice_at_once_leaves_one_invitation(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let (ana, bia) = (User::factory().create().await?, User::factory().create().await?);
    let invite = |admin: &User| {
        app.post("/invitations")
            .acting_as(admin)
            .form([("email", "caro@example.com"), ("role", "editor")])
    };

    // Inserts wait for this lock and reads don't, so both requests find no invitation.
    let mut held = db::begin().await?;
    db::query!(held, "LOCK TABLE invitations IN SHARE MODE")
        .statement()
        .await?;
    let sent = send([invite(&ana), invite(&bia)]);
    waiting(&mut held, 2).await?;
    held.commit().await?;
    let responses = responses(sent).await?;

    let pending = Invitation::query().filter(Invitation::is_pending()).count().await?;
    assert_eq!(pending, 1);
    assert_eq!(statuses(&responses), [303, 422]);

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn admins_demoting_each_other_leave_an_admin(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let (ana, bia) = (User::factory().create().await?, User::factory().create().await?);
    let demote = |admin: &User, other: &User| {
        app.put(format!("/users/{}", other.id))
            .acting_as(admin)
            .form([("role", "viewer")])
    };

    let mut held = db::begin().await?;
    db::query!(held, "SELECT id FROM users FOR UPDATE").statement().await?;
    let sent = send([demote(&ana, &bia), demote(&bia, &ana)]);
    waiting(&mut held, 2).await?;
    held.commit().await?;

    assert_eq!(statuses(&responses(sent).await?), [303, 422]);
    let admins = User::query().filter(User::role.eq(Role::Admin)).count().await?;
    assert_eq!(admins, 1);

    Ok(())
}

const WATCH: &str = "watch-sdk-payloads";

/// Whether a payload has the flag on.
const ENABLED: &str = "features.checkout-redesign.enabled";

/// An SDK connection to `staging`, where the flag is on with one rule.
async fn staging_reader(flag: &Flag) -> laravel::Result<(SdkConnection, FlagEnvironment, TargetingRule)> {
    let staging = Environment::query()
        .filter(Environment::key.eq("staging"))
        .first_or_fail()
        .await?;
    let row = create!(FlagEnvironment::factory() { flag, environment: &staging }).await?;
    let rule = create!(TargetingRule::factory() { flag_environment: &row, value: flag.default_value.clone() }).await?;
    let connection = create!(SdkConnection::factory() { environment: &staging }).await?;

    Ok((connection, row, rule))
}

/// What the payload serves for the flag: its default value and its one rule's value.
async fn served(app: &Application, connection: &SdkConnection) -> (String, String) {
    let response = app.get(format!("/api/sdk/{}", connection.client_key)).await;
    let flag = &response.assert_ok().json()["features"]["checkout-redesign"];
    let text = |value: &serde_json::Value| value.as_str().expect("the flag serves text").to_owned();

    (text(&flag["default_value"]), text(&flag["rules"][0]["value"]))
}

#[laravel::test(app = concurrent)]
async fn readers_on_two_instances_only_see_published_payloads(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let other = testing::another_instance(&app).await;
    let editor = User::factory().editor().create().await?;
    create!(Environment::factory() { key: "staging" }).await?;
    let flag = create!(Flag::factory().string() { key: "checkout-redesign", default_value: json!("v0") }).await?;
    let (connection, _, rule) = staging_reader(&flag).await?;

    let done = Arc::new(AtomicBool::new(false));
    let ticking = [&app, &other].map(|instance| {
        let (instance, done) = (instance.clone(), Arc::clone(&done));
        task::spawn(async move {
            while !done.load(Ordering::Relaxed) {
                instance.tick(WATCH).await?;
                task::sleep(10.milliseconds()).await;
            }

            // The last publish may have come after the last tick.
            instance.tick(WATCH).await
        })
    });
    let readers = [&app, &other, &app, &other, &app, &other].map(|instance| {
        let (instance, connection, done) = (instance.clone(), connection.clone(), Arc::clone(&done));
        task::spawn(async move {
            let mut seen = BTreeSet::new();
            while !done.load(Ordering::Relaxed) {
                seen.insert(served(&instance, &connection).await);
                // A read from memory waits for nothing, so without this nobody else would get to run.
                task::sleep(1.milliseconds()).await;
            }

            seen
        })
    });

    for n in 1..=20 {
        let value = format!("v{n}");
        app.put(format!("{FLAG}/default-value"))
            .acting_as(&editor)
            .form([("default_value", &value)])
            .await
            .assert_redirect_to(FLAG);
        app.put(format!("{FLAG}/environments/staging/rules/{}", rule.id))
            .acting_as(&editor)
            .json(json!({ "conditions": [], "value": value }))
            .await
            .assert_redirect_to(FLAG);
        publish(&app, &editor, n + 1).await.assert_redirect_to(FLAG);
    }
    done.store(true, Ordering::Relaxed);

    for reader in readers {
        let seen = reader.await?;
        assert!(seen.len() > 1, "the reader ran while the publishes did");
        for (default_value, rule_value) in &seen {
            assert_eq!(default_value, rule_value, "a payload mixes two revisions");
        }
    }
    for last in ticking {
        last.await??;
    }
    for instance in [&app, &other] {
        assert_eq!(
            served(instance, &connection).await,
            ("v20".to_owned(), "v20".to_owned())
        );
    }

    Ok(())
}

fn read(instance: &Application, connection: &SdkConnection) -> TestRequest {
    instance.get(format!("/api/sdk/{}", connection.client_key))
}

/// What the SDK sends once a stream has told it of a change.
fn refresh(instance: &Application, connection: &SdkConnection) -> TestRequest {
    read(instance, connection).header("cache-control", "max-age=0")
}

#[laravel::test(app = concurrent)]
async fn the_old_payload_is_served_while_the_new_one_is_built(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let (connection, mut row, _) = staging_reader(&checkout().await?).await?;
    app.tick(WATCH).await?;
    update!(row { enabled: false }).await?;

    let mut held = db::begin().await?;
    db::query!(held, "LOCK TABLE flags").statement().await?;
    let ticking = {
        let app = app.clone();
        task::spawn(async move { app.tick(WATCH).await })
    };
    waiting(&mut held, 1).await?;
    read(&app, &connection).await.assert_json_path(ENABLED, true);
    held.commit().await?;
    ticking.await??;

    read(&app, &connection).await.assert_json_path(ENABLED, false);

    Ok(())
}

/// A stream may hear of a change from one server, and its app then reads from another.
#[laravel::test(app = concurrent)]
async fn a_refresh_is_up_to_date_on_an_instance_that_has_not_ticked(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let other = testing::another_instance(&app).await;
    let (connection, mut row, _) = staging_reader(&checkout().await?).await?;
    other.tick(WATCH).await?;

    update!(row { enabled: false }).await?;

    read(&other, &connection).await.assert_json_path(ENABLED, true);
    refresh(&other, &connection).await.assert_json_path(ENABLED, false);

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn a_deleted_key_stops_on_every_instance(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let other = testing::another_instance(&app).await;
    let (connection, ..) = staging_reader(&checkout().await?).await?;
    for instance in [&app, &other] {
        instance.tick(WATCH).await?;
        read(instance, &connection).await.assert_ok();
    }

    connection.clone().delete().await?;

    read(&app, &connection).await.assert_not_found();
    other.tick(WATCH).await?;
    read(&other, &connection).await.assert_not_found();

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn a_key_deleted_during_a_tick_stays_deleted(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let (connection, ..) = staging_reader(&checkout().await?).await?;

    // The tick has read the connections and waits for the API keys.
    let mut held = db::begin().await?;
    db::query!(held, "LOCK TABLE api_keys").statement().await?;
    let ticking = {
        let app = app.clone();
        task::spawn(async move { app.tick(WATCH).await })
    };
    waiting(&mut held, 1).await?;
    connection.clone().delete().await?;
    held.commit().await?;
    ticking.await??;

    read(&app, &connection).await.assert_not_found();

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn known_keys_need_no_answer_from_the_database(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let (connection, ..) = staging_reader(&checkout().await?).await?;
    app.tick(WATCH).await?;
    read(&app, &connection).await.assert_ok();

    let mut held = db::begin().await?;
    db::query!(held, "LOCK TABLE sdk_connections").statement().await?;
    let asked = Instant::now();
    app.tick(WATCH).await?;
    assert!(asked.elapsed() < Duration::from_secs(3), "the tick waits for a second");
    read(&app, &connection).await.assert_ok();
    held.commit().await?;

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn an_instance_takes_the_payload_another_one_built(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let other = testing::another_instance(&app).await;
    let (connection, mut row, _) = staging_reader(&checkout().await?).await?;
    other.tick(WATCH).await?;
    update!(row { enabled: false }).await?;
    app.tick(WATCH).await?;

    // A build would wait for this table.
    let mut held = db::begin().await?;
    db::query!(held, "LOCK TABLE flags").statement().await?;
    other.tick(WATCH).await?;
    let groups = read(&app, &connection).await.json()["groups_version"]
        .as_str()
        .expect("a version")
        .to_owned();
    for (encoding, query) in [
        ("identity", String::new()),
        ("gzip", String::new()),
        ("identity", format!("?groups={groups}")),
        ("gzip", format!("?groups={groups}")),
    ] {
        let url = format!("/api/sdk/{}{query}", connection.client_key);
        let read = |instance: &Application| instance.get(&url).header("accept-encoding", encoding);
        let (built, taken) = (read(&app).await, read(&other).await);
        assert_eq!(taken.header("etag"), built.header("etag"));
        assert_eq!(taken.bytes(), built.bytes());
    }
    held.commit().await?;

    read(&other, &connection).await.assert_json_path(ENABLED, false);

    Ok(())
}

/// Each change has a version, and both servers build while the other change comes in. An old payload that finishes last
/// mustn't replace the newer one, in memory or in Redis.
#[laravel::test(app = concurrent)]
async fn changes_at_once_end_on_the_newest_payload_everywhere(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let other = testing::another_instance(&app).await;
    let (connection, mut checkout, _) = staging_reader(&checkout().await?).await?;
    let banner = create!(Flag::factory() { key: "banner" }).await?;
    let staging = Environment::find_or_fail(connection.environment_id).await?;
    let mut banner = create!(FlagEnvironment::factory() { flag: &banner, environment: &staging }).await?;

    for enabled in [false, true, false, true, false] {
        task::try_join!(
            update!(checkout { enabled }),
            app.tick(WATCH),
            update!(banner { enabled }),
            other.tick(WATCH),
        )?;
        for instance in [&app, &other] {
            instance.tick(WATCH).await?;
            read(instance, &connection)
                .await
                .assert_json_path(ENABLED, enabled)
                .assert_json_path("features.banner.enabled", enabled);
        }
    }

    // One that just started has only Redis to take it from.
    let mut held = db::begin().await?;
    db::query!(held, "LOCK TABLE flags").statement().await?;
    read(&testing::another_instance(&app).await, &connection)
        .await
        .assert_json_path(ENABLED, false)
        .assert_json_path("features.banner.enabled", false);
    held.commit().await?;

    Ok(())
}

/// A server that stops right after its commit announces nothing. The first one to build its payload again finds the
/// change, an hour later at most.
#[laravel::test(app = concurrent)]
async fn a_change_nobody_announced_reaches_every_instance(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let other = testing::another_instance(&app).await;
    let (connection, ..) = staging_reader(&checkout().await?).await?;
    for instance in [&app, &other] {
        instance.tick(WATCH).await?;
    }
    create!(Flag {
        key: "unannounced",
        value_type: ValueType::Boolean,
        default_value: json!(false)
    })
    .quietly()
    .await?;

    // Redis drops its copy after a minute, and doesn't travel along.
    let key = shared_key(sdk_payloads::version().await?, (connection.environment_id, None));
    assert!(cache::forget(&key).await?);
    app.travel(61.minutes());
    for instance in [&app, &other] {
        instance.tick(WATCH).await?;
        read(instance, &connection)
            .await
            .assert_ok()
            .assert_json_path("features.unannounced.key", "unannounced");
    }

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn refreshes_arriving_after_a_publish_share_one_build(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let editor = User::factory().editor().create().await?;
    let flag = checkout().await?;
    let (connection, ..) = staging_reader(&flag).await?;
    app.tick(WATCH).await?;
    switch(&app, &editor, "production", true).await.assert_redirect_to(FLAG);
    let admin = User::factory().create().await?;
    publish(&app, &admin, 2).await.assert_redirect_to(FLAG);

    let builds = testing::count_reads_of("flags");
    let sent = send((0..100).map(|_| refresh(&app, &connection)));
    assert_eq!(statuses(&responses(sent).await?), [200; 100]);

    let builds = builds.load(Ordering::Relaxed);
    assert_eq!(builds, 1, "100 refreshes built the payload {builds} times");

    Ok(())
}

/// Waits until `count` readers have found their connection, the last thing each waits for before it
/// joins the build when the cache is in memory.
async fn joined(connections: &AtomicUsize, count: usize) {
    while connections.load(Ordering::Relaxed) < count {
        task::sleep(10.milliseconds()).await;
    }
}

#[laravel::test(app = with_its_own_cache)]
async fn a_failed_build_answers_every_reader_waiting_for_it(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let flag = checkout().await?;
    let (connection, ..) = staging_reader(&flag).await?;
    let read = || app.get(format!("/api/sdk/{}", connection.client_key));

    let mut held = db::begin().await?;
    db::query!(held, "LOCK TABLE flags").statement().await?;
    let connections = testing::count_reads_of("sdk_connections");
    let sent = send((0..20).map(|_| read()));
    joined(&connections, 20).await;
    waiting(&mut held, 1).await?;
    db::query!(
        held,
        "SELECT pg_cancel_backend(pid) FROM pg_stat_activity WHERE datname = current_database() AND wait_event_type = 'Lock'"
    )
    .statement()
    .await?;

    // The table is still locked, so a reader that started its own build would wait here.
    assert_eq!(statuses(&responses(sent).await?), [500; 20]);
    held.commit().await?;
    read().await.assert_ok();

    Ok(())
}

#[laravel::test(app = with_its_own_cache)]
async fn readers_outlive_the_one_building_their_payload(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let flag = checkout().await?;
    let (connection, ..) = staging_reader(&flag).await?;
    let read = || app.get(format!("/api/sdk/{}", connection.client_key));

    let mut held = db::begin().await?;
    db::query!(held, "LOCK TABLE flags").statement().await?;
    let connections = testing::count_reads_of("sdk_connections");
    let building = send([read()]).remove(0);
    waiting(&mut held, 1).await?;
    let sent = send((0..5).map(|_| read()));
    joined(&connections, 6).await;
    building.abort();
    held.commit().await?;

    assert_eq!(statuses(&responses(sent).await?), [200; 5]);

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn every_stream_on_two_instances_hears_of_a_change_once(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let other = testing::another_instance(&app).await;
    let instances = [&app, &other];
    let flag = checkout().await?;
    let (connection, mut row, _) = staging_reader(&flag).await?;
    let staging = Environment::find_or_fail(connection.environment_id).await?;

    let sent = send(
        instances
            .iter()
            .flat_map(|instance| (0..100).map(|_| instance.get(format!("/api/sdk/{}/stream", connection.client_key)))),
    );
    for instance in instances {
        let payloads = instance.resolve::<PayloadWatch>().await;
        while payloads.streams() < 100 {
            task::sleep(10.milliseconds()).await;
        }
        instance.tick("record-open-streams").await?;
    }
    assert_eq!(open_streams::count_in(&staging).await?, 200);

    update!(row { enabled: false }).await?;
    let builds = testing::count_reads_of("flags");
    for instance in instances {
        instance.tick(WATCH).await?;
    }
    // Past its hour, a stream ends at the next tick, after sending any change it hasn't yet.
    for instance in instances {
        instance.travel(2.hours());
        instance.tick(WATCH).await?;
    }

    let mut heard = BTreeMap::new();
    for response in responses(sent).await? {
        *heard
            .entry(response.text().matches("event: payload").count())
            .or_insert(0) += 1;
    }
    assert_eq!(
        heard,
        BTreeMap::from([(2, 200)]),
        "each stream names the payload it opened on, then the new one"
    );
    let builds = builds.load(Ordering::Relaxed);
    assert!(
        (1..=2).contains(&builds),
        "100 streams took {builds} builds, not one for the change and one after its hour in memory"
    );
    for instance in instances {
        instance.tick("record-open-streams").await?;
    }
    assert_eq!(open_streams::count_in(&staging).await?, 0);

    Ok(())
}

#[laravel::test(app = concurrent)]
async fn usage_counts_from_two_instances_add_up(app: Application) -> laravel::Result<()> {
    testing::migrate_fresh(&app).await;
    let other = testing::another_instance(&app).await;
    let flag = checkout().await?;
    let (connection, ..) = staging_reader(&flag).await?;
    let read = |instance: &Application| instance.get(format!("/api/sdk/{}", connection.client_key));

    for _ in 0..3 {
        let sent = send((0..30).map(|_| read(&app)).chain((0..40).map(|_| read(&other))));
        assert_eq!(statuses(&responses(sent).await?), [200; 70]);

        let mut held = db::begin().await?;
        db::query!(held, "LOCK TABLE reader_usage IN SHARE MODE")
            .statement()
            .await?;
        let (first, second, ready) = tokio::join!(
            app.tick("flush-reader-usage"),
            other.tick("flush-reader-usage"),
            async {
                waiting(&mut held, 2).await?;
                held.commit().await
            }
        );
        first?;
        second?;
        ready?;
    }

    let usage = ReaderUsage::query().get().await?;
    assert_eq!(usage.iter().map(|hour| hour.requests).sum::<i64>(), 210);

    Ok(())
}
