use app::models::{Flag, ValueType};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_factory_makes_a_flag_of_each_type(_app: Application) -> laravel::Result<()> {
    let created = [
        Flag::factory().create().await?,
        Flag::factory().string().create().await?,
        Flag::factory().number().create().await?,
        Flag::factory().json().create().await?,
    ];

    let saved = Flag::query().order_by(Flag::id.asc()).get().await?;

    let types: Vec<_> = saved.iter().map(|flag| flag.value_type).collect();
    assert_eq!(
        types,
        [
            ValueType::Boolean,
            ValueType::String,
            ValueType::Number,
            ValueType::Json
        ]
    );

    for (saved, created) in saved.iter().zip(&created) {
        assert_eq!(saved.key, created.key);
        assert_eq!(saved.default_value, created.default_value);
    }

    assert!(saved[0].default_value.is_boolean());
    assert!(saved[1].default_value.is_string());
    assert!(saved[2].default_value.is_number());
    assert!(saved[3].default_value.is_object());

    Ok(())
}

#[laravel::test]
async fn keys_are_unique(_app: Application) -> laravel::Result<()> {
    create!(Flag::factory() { key: "checkout-redesign" }).await?;

    let duplicate = create!(Flag::factory() { key: "checkout-redesign" }).await;

    assert!(duplicate.is_err());

    Ok(())
}
