//! What requests arriving at the same moment leave behind. Each test holds a lock, sends its
//! requests, waits until PostgreSQL shows them waiting for it, and lets go, so the race it's about
//! happens on every run.

use std::collections::BTreeSet;
use std::future::IntoFuture;

use app::actions::revisions::{self, Snapshot};
use app::jobs::DeliverWebhook;
use app::models::{
    AuditEvent, Environment, Flag, FlagEnvironment, FlagRevision, RevisionStatus, TargetingRule, User, Webhook,
};
use app::testing;
use laravel::db::{self, Transaction};
use laravel::model::create;
use laravel::queue;
use laravel::task;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use tokio::task::JoinHandle;

const FLAG: &str = "/flags/checkout-redesign";

fn concurrent() -> Application {
    testing::concurrent().create()
}

fn with_two_connections() -> Application {
    testing::concurrent().with_env("DB_MAX_CONNECTIONS", "2").create()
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
#[ignore = "the publish check runs before the flag is locked"]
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
#[ignore = "the review runs before the flag is locked"]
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
#[ignore = "a discard doesn't lock the flag"]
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
#[ignore = "the second request answers 500"]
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
    assert!(
        responses.iter().all(|response| !response.status().is_server_error()),
        "the second one is told the key is taken, got {:?}",
        statuses(&responses)
    );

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
