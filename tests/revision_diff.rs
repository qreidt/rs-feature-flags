use std::collections::{BTreeMap, BTreeSet};

use app::actions::revisions::{Change, EnvironmentState, RuleState, Snapshot, diff, reached, summarize};
use app::evaluation::Rollout;
use app::models::{Condition, Operator};
use serde_json::{Value, json};

const PRODUCTION: u64 = 3;

fn rule(origin_id: u64) -> RuleState {
    RuleState {
        origin_id,
        description: None,
        conditions: vec![Condition::new("country", Operator::In, &["BR", "PT"])],
        value: json!(true),
        rollout: None,
    }
}

fn snapshot(default_value: Value, environments: &[(u64, bool, Vec<RuleState>)]) -> Snapshot {
    Snapshot {
        default_value,
        environments: environments
            .iter()
            .map(|(id, enabled, rules)| {
                (
                    *id,
                    EnvironmentState {
                        enabled: *enabled,
                        rules: rules.clone(),
                    },
                )
            })
            .collect(),
    }
}

fn production(rules: Vec<RuleState>) -> Snapshot {
    snapshot(json!(false), &[(PRODUCTION, true, rules)])
}

#[test]
fn the_same_state_has_no_changes() {
    let live = production(vec![rule(12), rule(15)]);

    assert_eq!(diff(&live, &live.clone()), []);
}

#[test]
fn a_new_default_value_is_one_change() {
    let changes = diff(
        &production(vec![]),
        &snapshot(json!(true), &[(PRODUCTION, true, vec![])]),
    );

    assert_eq!(
        changes,
        [Change::DefaultValue {
            from: json!(false),
            to: json!(true)
        }]
    );
}

#[test]
fn a_missing_row_reads_as_off_with_no_rules() {
    let without_row = snapshot(json!(false), &[]);
    let off_row = snapshot(json!(false), &[(PRODUCTION, false, vec![])]);

    assert_eq!(diff(&without_row, &off_row), []);
    assert_eq!(
        diff(&without_row, &production(vec![])),
        [Change::Switch {
            environment_id: PRODUCTION,
            from: false,
            to: true
        }]
    );
}

#[test]
fn rules_are_added_removed_and_edited_by_origin() {
    let mut edited = rule(15);
    edited.value = json!(false);

    let changes = diff(
        &production(vec![rule(12), rule(15)]),
        &production(vec![edited.clone(), rule(20)]),
    );

    assert_eq!(
        changes,
        [
            Change::RuleRemoved {
                environment_id: PRODUCTION,
                number: 1,
                rule: rule(12)
            },
            Change::RuleEdited {
                environment_id: PRODUCTION,
                number: 1,
                from: rule(15),
                to: edited
            },
            Change::RuleAdded {
                environment_id: PRODUCTION,
                number: 2,
                rule: rule(20)
            },
        ]
    );
}

#[test]
fn a_new_rollout_is_its_own_change() {
    let ten = Rollout {
        percentage: 10,
        hash_attribute: "id".into(),
    };
    let mut before = rule(12);
    before.rollout = Some(ten.clone());
    let mut after = rule(12);
    after.rollout = Some(Rollout {
        percentage: 25,
        ..ten.clone()
    });

    assert_eq!(
        diff(&production(vec![before]), &production(vec![after.clone()])),
        [Change::Rollout {
            environment_id: PRODUCTION,
            number: 1,
            rule: after,
            from: Some(ten),
            to: Some(Rollout {
                percentage: 25,
                hash_attribute: "id".into()
            })
        }]
    );
}

#[test]
fn a_swap_is_one_move() {
    let changes = diff(
        &production(vec![rule(12), rule(15), rule(20)]),
        &production(vec![rule(12), rule(20), rule(15)]),
    );

    assert_eq!(changes.len(), 1, "{changes:?}");
    assert!(matches!(
        changes[0],
        Change::RuleMoved {
            environment_id: PRODUCTION,
            from: 2,
            to: 3,
            ..
        } | Change::RuleMoved {
            environment_id: PRODUCTION,
            from: 3,
            to: 2,
            ..
        }
    ));
}

#[test]
fn a_rule_added_on_top_moves_nothing() {
    let changes = diff(
        &production(vec![rule(12), rule(15)]),
        &production(vec![rule(20), rule(12), rule(15)]),
    );

    assert_eq!(
        changes,
        [Change::RuleAdded {
            environment_id: PRODUCTION,
            number: 1,
            rule: rule(20)
        }]
    );
}

#[test]
fn environments_are_compared_apart() {
    let staging = 2;
    let live = snapshot(
        json!(false),
        &[(staging, false, vec![]), (PRODUCTION, true, vec![rule(12)])],
    );
    let draft = snapshot(json!(false), &[(staging, true, vec![]), (PRODUCTION, true, vec![])]);

    assert_eq!(
        diff(&live, &draft),
        [
            Change::Switch {
                environment_id: staging,
                from: false,
                to: true
            },
            Change::RuleRemoved {
                environment_id: PRODUCTION,
                number: 1,
                rule: rule(12)
            },
        ]
    );
}

#[test]
fn a_draft_reaches_the_environments_its_changes_touch() {
    let staging = 2;
    let live = snapshot(
        json!(false),
        &[(staging, false, vec![]), (PRODUCTION, true, vec![rule(12)])],
    );
    let draft = snapshot(
        json!(false),
        &[(staging, true, vec![]), (PRODUCTION, true, vec![rule(12)])],
    );

    assert_eq!(reached(&draft, &diff(&live, &draft)), BTreeSet::from([staging]));
}

#[test]
fn a_new_default_value_reaches_every_environment_the_draft_has_on() {
    let (development, staging) = (1, 2);
    let live = snapshot(
        json!(false),
        &[
            (development, true, vec![]),
            (staging, false, vec![]),
            (PRODUCTION, true, vec![rule(12)]),
        ],
    );
    let mut draft = live.clone();
    draft.default_value = json!(true);

    assert_eq!(
        reached(&draft, &diff(&live, &draft)),
        BTreeSet::from([development, PRODUCTION])
    );
}

#[test]
fn no_changes_reach_nothing() {
    let live = production(vec![rule(12)]);

    assert!(reached(&live, &diff(&live, &live)).is_empty());
}

fn keys() -> BTreeMap<u64, String> {
    BTreeMap::from([(2, "staging".to_owned()), (PRODUCTION, "production".to_owned())])
}

#[test]
fn a_summary_counts_each_environments_changes_on_one_line() {
    let staging = 2;
    let mut edited = rule(12);
    edited.value = json!(false);
    let live = snapshot(
        json!(false),
        &[(staging, false, vec![]), (PRODUCTION, true, vec![rule(12), rule(15)])],
    );
    let draft = snapshot(
        json!(true),
        &[(staging, true, vec![]), (PRODUCTION, false, vec![edited, rule(20)])],
    );

    assert_eq!(
        summarize(&diff(&live, &draft), &keys()),
        "default value changed · staging: switched on · production: switched off, 3 rules changed"
    );
}

#[test]
fn one_rule_change_reads_singular() {
    let live = production(vec![rule(12)]);

    assert_eq!(
        summarize(&diff(&live, &production(vec![])), &keys()),
        "production: 1 rule changed"
    );
}

#[test]
fn no_changes_read_as_such_and_unknown_environments_are_left_out() {
    let live = production(vec![]);
    let elsewhere = snapshot(json!(false), &[(PRODUCTION, true, vec![]), (99, true, vec![])]);

    assert_eq!(summarize(&diff(&live, &live), &keys()), "No changes");
    assert_eq!(summarize(&diff(&live, &elsewhere), &keys()), "No changes");
}
