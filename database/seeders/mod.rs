use laravel::db::{Json, seeder};
use laravel::model::{IntoRow, create, row};
use serde_json::json;

use crate::actions::revisions;
use crate::models::{
    Attribute, Condition, Environment, Flag, FlagEnvironment, GroupKind, Operator, Project, SavedGroup, SdkConnection,
    TargetingRule, User, ValueType, Webhook,
};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    // One user per role, password `password`, for checking what each can do.
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;
    create!(User::factory().editor() {
        name: "Ana Souza",
        email: "editor@example.com",
    })
    .await?;
    create!(User::factory().viewer() {
        name: "Bruno Lima",
        email: "viewer@example.com",
    })
    .await?;

    environments().await?;
    projects().await?;
    saved_groups().await?;
    attributes().await?;
    flags().await?;
    sdk_connections().await
}

#[seeder(without_events)]
pub async fn environments() -> laravel::Result<()> {
    // One insert each, so the ids follow this order, which is the order the admin lists them in.
    for (key, description, protected) in [
        ("development", "Local machines and preview builds.", false),
        ("staging", "Pre-release checks.", false),
        ("production", "Live traffic.", true),
    ] {
        create!(Environment::factory() { key, description, protected }).await?;
    }

    Ok(())
}

#[seeder(without_events)]
pub async fn projects() -> laravel::Result<()> {
    create!(Project::factory() {
        key: "checkout",
        name: "Checkout",
        description: "Cart, payment and order pages.",
    })
    .await?;

    Ok(())
}

#[seeder(without_events)]
pub async fn saved_groups() -> laravel::Result<()> {
    let ids: Vec<String> = (1..=5).map(|n| format!("u_{n}")).collect();
    create!(SavedGroup::factory() {
        key: "beta-testers",
        name: "Beta testers",
        description: "People trying features before everyone else.",
        kind: GroupKind::Ids,
        attribute: "id",
        ids: Json(ids),
    })
    .await?;

    let conditions = vec![Condition::new("email", Operator::Contains, &["@example.com"])];
    create!(SavedGroup::factory().conditions() {
        key: "internal-staff",
        name: "Internal staff",
        description: "Everyone signed in with a company email.",
        conditions: Json(conditions),
    })
    .await?;

    Ok(())
}

#[seeder(without_events)]
pub async fn attributes() -> laravel::Result<()> {
    // One insert each, so the ids follow this order.
    create!(Attribute::factory().string().identifier() {
        key: "id",
        description: "Your user's id.",
    })
    .await?;
    create!(Attribute::factory().string() {
        key: "email",
        description: "Sign-in email.",
    })
    .await?;
    create!(Attribute::factory().string() {
        key: "country",
        description: "Two-letter country code, like BR.",
    })
    .await?;
    create!(Attribute::factory().enumeration(&["free", "pro", "enterprise"]) {
        key: "plan",
        description: "Billing plan.",
    })
    .await?;
    create!(Attribute::factory().number() {
        key: "age",
        description: "In years.",
    })
    .await?;

    Ok(())
}

#[seeder(without_events)]
pub async fn flags() -> laravel::Result<()> {
    // Only when the projects seeder ran, so `db:seed flags` still works without it.
    let checkout = Project::query().filter(Project::key.eq("checkout")).first().await?;

    let flags = create!([
        Flag::factory() {
            key: "checkout-redesign",
            description: "Serves the new checkout flow.",
            project_id: checkout.map(|project| project.id),
            value_type: ValueType::Boolean,
            default_value: json!(false),
        },
        Flag::factory() {
            key: "welcome-message",
            description: "The greeting on the home page.",
            value_type: ValueType::String,
            default_value: json!("Welcome back!"),
        },
        Flag::factory() {
            key: "max-upload-mb",
            description: "The largest upload allowed, in megabytes.",
            value_type: ValueType::Number,
            default_value: json!(25),
        },
        Flag::factory() {
            key: "pricing-config",
            description: "Plans shown on the pricing page.",
            value_type: ValueType::Json,
            default_value: json!({ "plans": ["free", "pro"], "trial_days": 14 }),
        },
    ])
    .await?;
    // Seeders mute events, so the listener that publishes each new flag's revision 1 doesn't run.
    for flag in &flags {
        revisions::create_first(flag).await?;
    }

    // Only when the environments seeder ran, so `db:seed flags` still works without it.
    if let Some(development) = Environment::query()
        .filter(Environment::key.eq("development"))
        .first()
        .await?
    {
        let row = create!(FlagEnvironment {
            flag: &flags[0],
            environment: &development,
            enabled: true,
        })
        .await?;

        let conditions = Json(vec![Condition::new("country", Operator::In, &["BR", "PT"])]);
        create!(TargetingRule {
            flag_environment: &row,
            position: 1,
            description: "Launch markets get the new checkout first.",
            conditions,
            value: json!(true),
        })
        .await?;

        create!(TargetingRule {
            flag_environment: &row,
            position: 2,
            description: "Half of everyone else gets the new checkout.",
            conditions: Json(vec![]),
            rollout_percentage: 50,
            value: json!(true),
        })
        .await?;
    }

    Ok(())
}

#[seeder(without_events)]
pub async fn sdk_connections() -> laravel::Result<()> {
    // Only when the environments seeder ran, so `db:seed sdk_connections` still works without it.
    if let Some(development) = Environment::query()
        .filter(Environment::key.eq("development"))
        .first()
        .await?
    {
        create!(SdkConnection {
            name: "Example web app",
            environment: &development,
        })
        .await?;
    }

    Ok(())
}

/// What the load tests in `tests/load` run on: 1,000 flags, each on in all three environments with
/// one to five rules, a group of 10,000 IDs, 20 SDK connections and 5 webhooks. They publish
/// `load-published`, the only text flag.
#[seeder(without_events)]
pub async fn load() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;
    environments().await?;
    let ids: Vec<String> = (1..=10_000).map(|n| format!("user-{n}")).collect();
    create!(SavedGroup::factory() {
        key: "load-testers",
        name: "Load testers",
        ids: Json(ids),
    })
    .await?;

    create!(Flag::factory() {
        key: "load-published",
        value_type: ValueType::String,
        default_value: json!("v0"),
    })
    .await?;
    let flags = (1..1_000).map(|n| {
        row!(Flag {
            key: format!("load-{n:04}"),
            value_type: ValueType::Boolean,
            description: "Filled in by the load seeder.",
            default_value: json!(false),
        })
    });
    Flag::insert(flags).await?;
    for flag in Flag::query().get().await? {
        revisions::create_first(&flag).await?;
    }

    let flags = Flag::query().order_by(Flag::id.asc()).get().await?;
    let environments = Environment::query().order_by(Environment::id.asc()).get().await?;
    for environment in &environments {
        let mut rows = Vec::new();
        for flag in &flags {
            rows.push(row!(FlagEnvironment {
                flag,
                flag_revision_id: flag.live_revision_id()?,
                environment,
                enabled: true,
            }));
        }
        FlagEnvironment::insert(rows).await?;
    }
    let rows = FlagEnvironment::query()
        .with(FlagEnvironment::flag)
        .order_by(FlagEnvironment::id.asc())
        .get()
        .await?;
    // One statement can't bind every rule's columns.
    for rows in rows.chunks(500) {
        let rules = rows
            .iter()
            .flat_map(|row| (1..=row.id % 5 + 1).map(move |position| (row, position)));
        TargetingRule::insert(rules.map(|(row, position)| load_rule(row, position))).await?;
    }

    for n in 0..20 {
        create!(SdkConnection {
            name: format!("Load app {}", n + 1),
            environment: &environments[n % environments.len()],
        })
        .await?;
    }
    // Straight into the table, since the form takes no plain `http` address but this machine's.
    for n in 1..=5 {
        create!(Webhook::factory() {
            name: format!("Load receiver {n}"),
            url: format!("http://receiver:9100/{n}"),
        })
        .await?;
    }

    Ok(())
}

/// Rules of every shape evaluation handles, one kind per position. The fifth serves half of
/// everyone.
fn load_rule(row: &FlagEnvironment, position: u64) -> impl IntoRow<TargetingRule> {
    let (conditions, rollout_percentage) = match position {
        1 if row.flag_id.is_multiple_of(10) => (vec![Condition::new("id", Operator::InGroup, &["load-testers"])], None),
        1 => (vec![Condition::new("country", Operator::In, &["BR", "PT", "AO"])], None),
        2 => (vec![Condition::new("plan", Operator::Equals, &["enterprise"])], None),
        3 => (vec![Condition::new("age", Operator::GreaterThanOrEqual, &["65"])], None),
        4 => (
            vec![
                Condition::new("email", Operator::Contains, &["@example.com"]),
                Condition::new("plan", Operator::NotEquals, &["free"]),
            ],
            Some(25),
        ),
        _ => (vec![], Some(50)),
    };
    let value = match row.flag.value_type {
        ValueType::String => json!("rule"),
        _ => json!(true),
    };

    row!(TargetingRule {
        flag_environment: row,
        position: position as i32,
        conditions: Json(conditions),
        value,
        rollout_percentage,
        hash_attribute: "id",
    })
}
