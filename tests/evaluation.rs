use app::evaluation::{FlagDefinition, evaluate};
use serde::Deserialize;
use serde_json::{Map, Value};

/// One case of the fixture that feature 5's TypeScript SDK tests read too.
#[derive(Deserialize)]
struct Case {
    name: String,
    flag: FlagDefinition,
    attributes: Map<String, Value>,
    expected: Value,
}

#[test]
fn every_fixture_case_evaluates_as_expected() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("fixtures/evaluation-cases.json")).expect("the fixture is a list of cases");

    let failures: Vec<String> = cases
        .iter()
        .filter_map(|case| {
            let actual =
                serde_json::to_value(evaluate(&case.flag, &case.attributes)).expect("an evaluation serializes");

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
