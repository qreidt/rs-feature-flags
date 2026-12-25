use std::collections::HashSet;

use app::evaluation::{FlagDefinition, Rollout, RuleDefinition, SavedGroups, bucket, evaluate};
use serde::Deserialize;
use serde_json::{Map, Value, json};

/// One case of the fixture that feature 5's TypeScript SDK tests read too.
#[derive(Deserialize)]
struct Case {
    name: String,
    flag: FlagDefinition,
    /// None unless the case's rules name a group.
    #[serde(default)]
    saved_groups: SavedGroups,
    attributes: Map<String, Value>,
    expected: Value,
}

/// One case of the fixture that feature 5's SDK checks its own hash against.
#[derive(Deserialize)]
struct BucketCase {
    key: String,
    value: String,
    bucket: u32,
}

#[test]
fn every_fixture_case_evaluates_as_expected() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("fixtures/evaluation-cases.json")).expect("the fixture is a list of cases");

    let failures: Vec<String> = cases
        .iter()
        .filter_map(|case| {
            let evaluation = evaluate(&case.flag, &case.attributes, &case.saved_groups);
            let actual = serde_json::to_value(evaluation).expect("an evaluation serializes");

            (actual != case.expected).then(|| format!("{}: expected {}, got {actual}", case.name, case.expected))
        })
        .collect();

    assert!(!cases.is_empty(), "the fixture has no cases");
    assert!(
        failures.is_empty(),
        "{} of {} cases failed:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

#[test]
fn every_bucket_case_matches() {
    let cases: Vec<BucketCase> =
        serde_json::from_str(include_str!("fixtures/bucket-cases.json")).expect("the fixture is a list of cases");

    let failures: Vec<String> = cases
        .iter()
        .filter_map(|case| {
            let actual = bucket(&case.key, &case.value);

            (actual != case.bucket)
                .then(|| format!("{}:{}: expected {}, got {actual}", case.key, case.value, case.bucket))
        })
        .collect();

    assert!(!cases.is_empty(), "the fixture has no cases");
    assert!(
        failures.is_empty(),
        "{} of {} cases failed:
{}",
        failures.len(),
        cases.len(),
        failures.join(
            "
"
        )
    );
}

/// `checkout-redesign`, default `false`, with one rule serving `true` to `percentage` of everyone.
fn rollout_to(percentage: u32) -> FlagDefinition {
    FlagDefinition {
        key: "checkout-redesign".into(),
        enabled: true,
        default_value: Some(json!(false)),
        rules: vec![RuleDefinition {
            id: 1,
            conditions: vec![],
            rollout: Some(Rollout {
                percentage,
                hash_attribute: "id".into(),
            }),
            value: json!(true),
        }],
    }
}

/// The ids from `u_1` to `u_10000` that the rule serves.
fn served(flag: &FlagDefinition) -> HashSet<String> {
    (1..=10_000)
        .map(|number| format!("u_{number}"))
        .filter(|id| {
            let attributes = Map::from_iter([("id".to_string(), json!(id))]);

            evaluate(flag, &attributes, &SavedGroups::new()).value == Some(json!(true))
        })
        .collect()
}

#[test]
fn a_quarter_rollout_serves_about_a_quarter_of_users() {
    let served = served(&rollout_to(25)).len();

    assert!(
        (2_400..=2_600).contains(&served),
        "{served} of 10,000 users were served"
    );
}

#[test]
fn widening_a_rollout_keeps_everyone_in() {
    let quarter = served(&rollout_to(25));
    let half = served(&rollout_to(50));

    let dropped: Vec<_> = quarter.difference(&half).collect();
    assert!(
        dropped.is_empty(),
        "{} users left when the rollout widened: {dropped:?}",
        dropped.len()
    );
    assert!(half.len() > quarter.len());
}
