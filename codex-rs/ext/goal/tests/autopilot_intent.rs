use codex_goal_extension::detect_persistent_intent;
use codex_goal_extension::objective_from_prompt;

#[test]
fn detects_explicit_hourly_runtime() {
    assert_eq!(
        Some(7_200),
        detect_persistent_intent("keep working on this for at least 2 hours")
            .and_then(|intent| intent.deadline_seconds)
    );
    assert_eq!(
        Some(14_400),
        detect_persistent_intent("run for 4h and do not stop")
            .and_then(|intent| intent.deadline_seconds)
    );
}

#[test]
fn detects_until_done_requests() {
    let intent = detect_persistent_intent("keep going until the tests pass").expect("intent");
    assert!(intent.is_until_done());
}

#[test]
fn ignores_short_or_incidental_time_mentions() {
    assert_eq!(None, detect_persistent_intent("run this for 5 minutes"));
    assert_eq!(None, detect_persistent_intent("the timeout is two hours"));
    assert_eq!(None, detect_persistent_intent("for up to 2 hours, monitor the job"));
}

#[test]
fn caps_objective_without_splitting_utf8() {
    let prompt = "x".repeat(4_100);
    let objective = objective_from_prompt(&prompt);
    assert_eq!(4_000, objective.chars().count());
    assert!(objective.ends_with('…'));
}
