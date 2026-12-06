use app::evaluation::Payload;
use serde_json::Value;

#[test]
fn the_fixture_round_trips_through_payload() {
    let fixture: Value = serde_json::from_str(include_str!("fixtures/sdk-payload.json")).expect("the fixture is JSON");

    let payload: Payload = serde_json::from_value(fixture.clone()).expect("the fixture is a payload");

    assert_eq!(payload.environment, "production");
    assert_eq!(
        payload.features.keys().collect::<Vec<_>>(),
        [
            "checkout-redesign",
            "max-upload-mb",
            "pricing-config",
            "welcome-message"
        ]
    );
    assert_eq!(serde_json::to_value(&payload).expect("a payload serializes"), fixture);
}
