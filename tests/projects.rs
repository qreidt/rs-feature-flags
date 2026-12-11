use app::models::{ApiKey, Environment, Flag, Project, SdkConnection, User};
use app::seeders;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_factory_makes_a_project(_app: Application) -> laravel::Result<()> {
    let created = Project::factory().create().await?;

    let saved = Project::query().first_or_fail().await?;

    assert_eq!(saved.key, created.key);
    assert!(
        saved
            .key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
        "{} isn't a slug",
        saved.key
    );
    assert!(!saved.name.is_empty());
    assert!(saved.description.is_some());

    Ok(())
}

#[laravel::test]
async fn project_keys_are_unique(_app: Application) -> laravel::Result<()> {
    create!(Project::factory() { key: "checkout" }).await?;

    let duplicate = create!(Project::factory() { key: "checkout" }).await;

    assert!(duplicate.is_err());

    Ok(())
}

#[laravel::test]
async fn a_flag_may_have_no_project(_app: Application) -> laravel::Result<()> {
    let flag = Flag::factory().create().await?;

    let saved = Flag::query().with(Flag::project).first_or_fail().await?;

    assert_eq!(saved.id, flag.id);
    assert_eq!(saved.project_id, None);
    assert!(saved.project.is_none());

    Ok(())
}

#[laravel::test]
async fn a_project_has_flags_and_a_flag_its_project(_app: Application) -> laravel::Result<()> {
    let checkout = create!(Project::factory() { key: "checkout" }).await?;
    let redesign = create!(Flag::factory() { project_id: Some(checkout.id) }).await?;
    Flag::factory().create().await?;

    let project = Project::query().with(Project::flags).first_or_fail().await?;
    let flag = Flag::query()
        .with(Flag::project)
        .filter(Flag::id.eq(redesign.id))
        .first_or_fail()
        .await?;

    assert_eq!(
        project.flags.iter().map(|flag| flag.id).collect::<Vec<_>>(),
        [redesign.id]
    );
    assert_eq!(
        flag.project.as_ref().map(|project| project.key.as_str()),
        Some("checkout")
    );

    Ok(())
}

#[laravel::test]
async fn unloaded_relationships_stay_out_of_the_json(_app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let flag = create!(Flag::factory() { project_id: Some(project.id) }).await?;

    let project = serde_json::to_value(&project)?;
    let flag = serde_json::to_value(&flag)?;

    assert!(project.get("flags").is_none(), "{project}");
    assert!(flag.get("project").is_none(), "{flag}");
    assert_eq!(flag["project_id"], project["id"]);

    Ok(())
}

#[laravel::test]
async fn a_project_with_flags_cant_be_deleted(_app: Application) -> laravel::Result<()> {
    let used = Project::factory().create().await?;
    let flag = create!(Flag::factory() { project_id: Some(used.id) }).await?;
    let empty = Project::factory().create().await?;

    assert!(used.clone().delete().await.is_err());
    assert!(Project::find(used.id).await?.is_some());
    assert!(Flag::find(flag.id).await?.is_some());

    empty.clone().delete().await?;
    assert!(Project::find(empty.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_seeder_puts_checkout_redesign_in_checkout(app: Application) -> laravel::Result<()> {
    app.seed(seeders::projects).await;
    app.seed(seeders::flags).await;

    let checkout = Project::query()
        .with(Project::flags)
        .filter(Project::key.eq("checkout"))
        .first_or_fail()
        .await?;

    assert_eq!(checkout.name, "Checkout");
    assert_eq!(checkout.description.as_deref(), Some("Cart, payment and order pages."));
    let keys: Vec<_> = checkout.flags.iter().map(|flag| flag.key.as_str()).collect();
    assert_eq!(keys, ["checkout-redesign"]);

    Ok(())
}

#[laravel::test]
async fn the_flags_seeder_works_alone(app: Application) -> laravel::Result<()> {
    app.seed(seeders::flags).await;

    let redesign = Flag::query()
        .filter(Flag::key.eq("checkout-redesign"))
        .first_or_fail()
        .await?;

    assert_eq!(redesign.project_id, None);

    Ok(())
}

async fn find(key: &str) -> laravel::Result<Project> {
    Project::query().filter(Project::key.eq(key)).first_or_fail().await
}

#[laravel::test]
async fn a_guest_is_sent_from_the_list_and_create_routes_to_sign_in(app: Application) {
    app.get("/projects").await.assert_redirect_to("/login").assert_guest();
    app.get("/projects/create")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    app.post("/projects")
        .form([("key", "checkout"), ("name", "Checkout")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn projects_are_listed_by_name_with_their_flag_counts(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let search = create!(Project::factory() { key: "search", name: "Search" }).await?;
    let checkout = create!(Project::factory() { key: "checkout", name: "Checkout" }).await?;
    for _ in 0..3 {
        create!(Flag::factory() { project_id: Some(checkout.id) }).await?;
    }
    create!(Flag::factory() { project_id: Some(search.id) }).await?;
    Flag::factory().create().await?;

    app.get("/projects")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Index")
        .has_count("projects", 2)
        .equals("projects.0.key", "checkout")
        .equals("projects.0.flags_count", 3)
        .equals("projects.1.key", "search")
        .equals("projects.1.flags_count", 1)
        .missing("projects.0.flags");

    Ok(())
}

#[laravel::test]
async fn an_empty_list_has_no_projects(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/projects")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Projects/Index")
        .has_count("projects", 0);

    Ok(())
}

#[laravel::test]
async fn the_create_form_renders(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/projects/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Create");

    Ok(())
}

#[laravel::test]
async fn creating_saves_and_returns_to_the_list(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/projects")
        .acting_as(&admin)
        .form([
            ("key", "checkout"),
            ("name", "Checkout"),
            ("description", "Cart, payment and order pages."),
        ])
        .await
        .assert_redirect_to("/projects");
    app.post("/projects")
        .acting_as(&admin)
        .form([("key", "search"), ("name", "Search"), ("description", "")])
        .await
        .assert_redirect_to("/projects");

    let checkout = find("checkout").await?;
    assert_eq!(checkout.name, "Checkout");
    assert_eq!(checkout.description.as_deref(), Some("Cart, payment and order pages."));
    assert_eq!(find("search").await?.description, None);

    Ok(())
}

#[laravel::test]
async fn bad_input_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    create!(Project::factory() { key: "taken" }).await?;

    let long_key = "a".repeat(65);
    let keys = [
        ("Checkout", "lowercase letters"),
        ("1-shop", "start with a letter"),
        ("has space", "lowercase letters"),
        ("create", "The keys create and none are reserved."),
        ("none", "The keys create and none are reserved."),
        ("taken", "already been taken"),
        ("", "required"),
        (long_key.as_str(), "64"),
    ];
    for (key, message) in keys {
        app.post("/projects")
            .acting_as(&admin)
            .form([("key", key), ("name", "Shop")])
            .await
            .assert_invalid_messages(&[("key", message)]);
    }

    let long_name = "a".repeat(101);
    for (name, message) in [("", "required"), (long_name.as_str(), "100")] {
        app.post("/projects")
            .acting_as(&admin)
            .form([("key", "shop"), ("name", name)])
            .await
            .assert_invalid_messages(&[("name", message)]);
    }

    app.assert_database_count("projects", 1).await;

    Ok(())
}

#[laravel::test]
async fn only_admins_create_projects(app: Application) -> laravel::Result<()> {
    for user in [
        User::factory().viewer().create().await?,
        User::factory().editor().create().await?,
    ] {
        app.get("/projects").acting_as(&user).await.assert_ok();
        app.get("/projects/create").acting_as(&user).await.assert_forbidden();
        app.post("/projects")
            .acting_as(&user)
            .form([("key", "checkout"), ("name", "Checkout")])
            .await
            .assert_forbidden();
    }

    app.assert_database_count("projects", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_guest_is_sent_from_the_edit_routes_to_sign_in(app: Application) -> laravel::Result<()> {
    create!(Project::factory() { key: "checkout" }).await?;

    app.get("/projects/checkout/edit").await.assert_redirect_to("/login");
    app.put("/projects/checkout")
        .form([("name", "Shop")])
        .await
        .assert_redirect_to("/login");
    app.delete("/projects/checkout").await.assert_redirect_to("/login");

    app.assert_database_count("projects", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_edit_form_renders_with_the_flag_count(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let checkout = create!(Project::factory() { key: "checkout", name: "Checkout" }).await?;
    for _ in 0..2 {
        create!(Flag::factory() { project_id: Some(checkout.id) }).await?;
    }

    app.get("/projects/checkout/edit")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Edit")
        .equals("project.key", "checkout")
        .equals("project.name", "Checkout")
        .equals("project.flags_count", 2);

    Ok(())
}

#[laravel::test]
async fn an_update_renames_and_the_key_cannot_change(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    create!(Project::factory() { key: "checkout", name: "Checkout" }).await?;

    app.put("/projects/checkout")
        .acting_as(&admin)
        .form([("key", "shop"), ("name", "Shop"), ("description", "")])
        .await
        .assert_redirect_to("/projects");

    let project = find("checkout").await?;
    assert_eq!(project.name, "Shop");
    assert_eq!(project.description, None);
    app.assert_database_count("projects", 1).await;

    app.put("/projects/checkout")
        .acting_as(&admin)
        .form([("name", "")])
        .await
        .assert_invalid_messages(&[("name", "required")]);

    Ok(())
}

#[laravel::test]
async fn deleting_an_empty_project_returns_to_the_list(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    create!(Project::factory() { key: "checkout" }).await?;

    app.delete("/projects/checkout")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/projects");

    app.assert_database_count("projects", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_project_with_flags_is_not_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let checkout = create!(Project::factory() { key: "checkout" }).await?;
    let search = create!(Project::factory() { key: "search" }).await?;
    for _ in 0..3 {
        create!(Flag::factory() { project_id: Some(checkout.id) }).await?;
    }
    create!(Flag::factory() { project_id: Some(search.id) }).await?;

    for (key, message) in [
        ("checkout", "Move or delete its 3 flags first."),
        ("search", "Move or delete its 1 flag first."),
    ] {
        app.delete(format!("/projects/{key}"))
            .acting_as(&admin)
            .await
            .assert_invalid_messages(&[("project", message)]);
    }

    app.assert_database_count("projects", 2).await;
    app.assert_database_count("flags", 4).await;

    Ok(())
}

#[laravel::test]
async fn only_admins_edit_and_delete_projects(app: Application) -> laravel::Result<()> {
    create!(Project::factory() { key: "checkout", name: "Checkout" }).await?;

    for user in [
        User::factory().viewer().create().await?,
        User::factory().editor().create().await?,
    ] {
        app.get("/projects/checkout/edit")
            .acting_as(&user)
            .await
            .assert_forbidden();
        app.put("/projects/checkout")
            .acting_as(&user)
            .form([("name", "Shop")])
            .await
            .assert_forbidden();
        app.delete("/projects/checkout")
            .acting_as(&user)
            .await
            .assert_forbidden();
    }

    assert_eq!(find("checkout").await?.name, "Checkout");

    Ok(())
}

#[laravel::test]
async fn unknown_keys_are_not_found(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/projects/nope/edit")
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.put("/projects/nope")
        .acting_as(&admin)
        .form([("name", "Shop")])
        .await
        .assert_not_found();
    app.delete("/projects/nope").acting_as(&admin).await.assert_not_found();

    Ok(())
}

/// `flags` flags, `connections` SDK connections and `keys` API keys in a new project.
async fn used_project(key: &str, flags: usize, connections: usize, keys: usize) -> laravel::Result<Project> {
    let project = create!(Project::factory() { key }).await?;
    let environment = Environment::factory().create().await?;
    for _ in 0..flags {
        create!(Flag::factory() { project_id: Some(project.id) }).await?;
    }
    for _ in 0..connections {
        create!(SdkConnection::factory() { environment: &environment, project_id: Some(project.id) }).await?;
    }
    for _ in 0..keys {
        ApiKey::issue(&environment, Some(&project), "Checkout service").await?;
    }

    Ok(project)
}

#[laravel::test]
async fn a_project_used_by_a_connection_or_key_is_not_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    used_project("web", 0, 1, 0).await?;
    used_project("backend", 0, 1, 2).await?;
    used_project("checkout", 3, 1, 1).await?;

    for (key, message) in [
        ("web", "Move or delete its 1 SDK connection first."),
        ("backend", "Move or delete its 1 SDK connection and 2 API keys first."),
        (
            "checkout",
            "Move or delete its 3 flags, 1 SDK connection and 1 API key first.",
        ),
    ] {
        app.delete(format!("/projects/{key}"))
            .acting_as(&admin)
            .await
            .assert_invalid_messages(&[("project", message)]);
    }

    app.assert_database_count("projects", 3).await;
    app.assert_database_count("sdk_connections", 3).await;
    app.assert_database_count("api_keys", 3).await;

    Ok(())
}

#[laravel::test]
async fn the_edit_form_counts_what_uses_the_project(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    used_project("checkout", 3, 1, 2).await?;

    app.get("/projects/checkout/edit")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("project.flags_count", 3)
        .equals("project.sdk_connections_count", 1)
        .equals("project.api_keys_count", 2);

    Ok(())
}
