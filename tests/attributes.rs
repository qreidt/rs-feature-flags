use app::models::{Attribute, DataType};
use app::seeders;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_factory_makes_a_string_attribute(_app: Application) -> laravel::Result<()> {
    Attribute::factory().create().await?;

    let saved = Attribute::query().first_or_fail().await?;

    assert!(
        saved
            .key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
        "{} isn't a slug",
        saved.key
    );
    assert_eq!(saved.data_type, DataType::String);
    assert!(saved.enum_values.is_empty());
    assert!(!saved.identifier);
    assert!(!saved.archived);

    Ok(())
}

#[laravel::test]
async fn attribute_keys_are_unique(_app: Application) -> laravel::Result<()> {
    create!(Attribute::factory() { key: "plan" }).await?;

    let duplicate = create!(Attribute::factory() { key: "plan" }).await;

    assert!(duplicate.is_err());

    Ok(())
}

#[laravel::test]
async fn a_key_with_a_dot_saves(_app: Application) -> laravel::Result<()> {
    let attribute = create!(Attribute::factory() { key: "account.plan" }).await?;

    let saved = Attribute::find(attribute.id).await?.expect("the attribute was saved");

    assert_eq!(saved.key, "account.plan");

    Ok(())
}

#[laravel::test]
async fn each_data_type_saves_and_loads(_app: Application) -> laravel::Result<()> {
    let string = Attribute::factory().string().create().await?;
    let number = Attribute::factory().number().create().await?;
    let boolean = Attribute::factory().boolean().create().await?;
    let enumeration = Attribute::factory().enumeration(&["free", "pro"]).create().await?;

    for (attribute, data_type, json) in [
        (string, DataType::String, "string"),
        (number, DataType::Number, "number"),
        (boolean, DataType::Boolean, "boolean"),
        (enumeration, DataType::Enum, "enum"),
    ] {
        let saved = Attribute::find(attribute.id).await?.expect("the attribute was saved");
        assert_eq!(saved.data_type, data_type);
        assert_eq!(serde_json::to_value(&saved)?["data_type"], json);
    }

    Ok(())
}

#[laravel::test]
async fn an_enum_keeps_its_values_in_order(_app: Application) -> laravel::Result<()> {
    let values = Json(vec!["pro".to_owned(), "free".to_owned(), "enterprise".to_owned()]);
    let attribute = create!(Attribute::factory().enumeration(&[]) {
        key: "plan",
        enum_values: values,
    })
    .await?;

    let saved = Attribute::find(attribute.id).await?.expect("the attribute was saved");

    assert_eq!(*saved.enum_values, ["pro", "free", "enterprise"]);
    assert_eq!(
        serde_json::to_value(&saved)?["enum_values"],
        serde_json::json!(["pro", "free", "enterprise"])
    );

    Ok(())
}

#[laravel::test]
async fn identifier_and_archived_save(_app: Application) -> laravel::Result<()> {
    let attribute = Attribute::factory().identifier().archived().create().await?;

    let saved = Attribute::find(attribute.id).await?.expect("the attribute was saved");

    assert!(saved.identifier);
    assert!(saved.archived);

    Ok(())
}

#[laravel::test]
async fn the_seeder_adds_the_five_example_attributes(app: Application) -> laravel::Result<()> {
    app.seed(seeders::attributes).await;

    let attributes = Attribute::query().order_by(Attribute::id.asc()).get().await?;

    let declared: Vec<_> = attributes
        .iter()
        .map(|attribute| (attribute.key.as_str(), attribute.data_type))
        .collect();
    assert_eq!(
        declared,
        [
            ("id", DataType::String),
            ("email", DataType::String),
            ("country", DataType::String),
            ("plan", DataType::Enum),
            ("age", DataType::Number),
        ]
    );
    let plan = &attributes[3];
    assert_eq!(*plan.enum_values, ["free", "pro", "enterprise"]);
    let identifiers: Vec<_> = attributes
        .iter()
        .filter(|attribute| attribute.identifier)
        .map(|attribute| attribute.key.as_str())
        .collect();
    assert_eq!(identifiers, ["id"]);
    assert!(attributes.iter().all(|attribute| !attribute.archived));

    Ok(())
}
