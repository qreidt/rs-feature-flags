use laravel::db::{Json, seeder};
use laravel::model::create;
use serde_json::json;

use crate::actions::revisions;
use crate::models::{
    Attribute, Condition, Environment, Flag, FlagEnvironment, GroupKind, Operator, Project, SavedGroup, SdkConnection,
    TargetingRule, User, ValueType,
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
