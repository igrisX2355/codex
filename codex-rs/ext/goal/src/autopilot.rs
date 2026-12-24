//! Detects explicit long-running requests in the opening user prompt and starts a
//! durable goal so the host keeps driving the task after the model stops.
//!
//! The provider only ever sees ordinary turns. Continuation is host-driven here,
//! so it survives model/provider rotation (for example a CLIProxy rotator) and
//! does not depend on the model advertising the `persistent` reasoning effort.

use codex_protocol::ThreadId;

/// Minimum duration that counts as an explicit long-running request. Shorter
/// spans ("run the tests for 5 minutes") are ordinary tasks, not autopilot.
const MIN_DURATION_SECONDS: i64 = 10 * 60;

/// Phrases that indicate the user wants sustained work rather than a single pass.
const RUN_CUES: &[&str] = &[
    "run",
    "work",
    "keep going",
    "keep working",
    "keep at",
    "continue",
    "carry on",
    "operate",
    "go for",
    "don't stop",
    "do not stop",
    "stay on",
    "grind",
];

/// Phrases that combine with a duration to describe a bounded budget.
const DEADLINE_CUES: &[&str] = &["min", "minimum", "at least", "for the next", "for at least"];

/// Phrases that describe an open-ended "keep going until it is done" request.
const UNTIL_DONE_CUES: &[&str] = &[
    "until done",
    "until it is done",
    "until complete",
    "until completed",
    "until it is complete",
    "until finished",
    "until it is finished",
    "until it works",
    "until it passes",
    "until tests pass",
    "until the tests pass",
    "until achieved",
    "until it is achieved",
    "until the task is done",
    "until everything works",
    "till done",
    "till complete",
    "till it works",
    "to completion",
];

/// A detected request to keep working for a bounded or open-ended period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PersistentIntent {
    /// Explicit deadline in seconds. `None` means "until achieved".
    pub deadline_seconds: Option<i64>,
}

impl PersistentIntent {
    pub fn is_until_done(&self) -> bool {
        self.deadline_seconds.is_none()
    }
}

/// Parses a user prompt for an explicit request to run for a sustained period.
///
/// Returns `Some` only when the text both names a duration of at least ten
/// minutes (or an open-ended "until done" goal) and contains a persistence cue,
/// which keeps ordinary references to time ("the timeout is two hours") from
/// silently starting a goal.
pub fn detect_persistent_intent(text: &str) -> Option<PersistentIntent> {
    let lower = text.to_ascii_lowercase();
    let run_cue = contains_any(&lower, RUN_CUES);

    if let Some(seconds) = detect_duration_seconds(&lower)
        && seconds >= MIN_DURATION_SECONDS
        && (run_cue || contains_any(&lower, DEADLINE_CUES))
    {
        return Some(PersistentIntent {
            deadline_seconds: Some(seconds),
        });
    }

    if run_cue && contains_any(&lower, UNTIL_DONE_CUES) {
        return Some(PersistentIntent {
            deadline_seconds: None,
        });
    }

    None
}

/// Builds the persisted goal objective from the opening prompt, capped at the
/// protocol objective limit so creation cannot fail on long prompts.
pub fn objective_from_prompt(text: &str) -> String {
    const MAX_CHARS: usize = 4_000;
    let trimmed = text.trim();
    if trimmed.chars().count() <= MAX_CHARS {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(MAX_CHARS - 1).collect();
    out.push('…');
    out
}

/// Creates a durable active goal with an unlimited token budget and, when the
/// request named one, a wall-clock deadline. Returns `None` when an unfinished
/// goal already exists (the insert is a no-op in that case).
pub async fn start_persistent_goal(
    state_db: &codex_state::StateRuntime,
    thread_id: ThreadId,
    intent: PersistentIntent,
    user_text: &str,
) -> Result<Option<codex_state::ThreadGoal>, String> {
    let objective = objective_from_prompt(user_text);
    let goal = state_db
        .thread_goals()
        .insert_thread_goal(
            thread_id,
            &objective,
            codex_state::ThreadGoalStatus::Active,
            /*token_budget*/ None,
        )
        .await
        .map_err(|err| err.to_string())?;
    let Some(goal) = goal else {
        return Ok(None);
    };

    if let Some(seconds) = intent.deadline_seconds {
        let deadline_at_ms = now_millis().saturating_add(seconds.saturating_mul(1_000));
        state_db
            .thread_goals()
            .set_thread_goal_deadline(thread_id, &goal.goal_id, deadline_at_ms, seconds)
            .await
            .map_err(|err| err.to_string())?;
    }

    Ok(Some(goal))
}

/// Current Unix time in milliseconds, saturating on clock errors.
pub(crate) fn now_millis() -> i64 {
    use std::time::SystemTime;
    use std::time::UNIX_EPOCH;

    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => i64::try_from(duration.as_millis()).unwrap_or(i64::MAX),
        Err(_) => 0,
    }
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

/// Returns the largest duration mentioned in the text, in seconds.
fn detect_duration_seconds(text: &str) -> Option<i64> {
    let normalized: String = text
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect();
    let tokens: Vec<&str> = normalized.split_whitespace().collect();

    let mut best: Option<i64> = None;
    let mut index = 0;
    while index < tokens.len() {
        let token = tokens[index];
        let Ok(number) = token
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse::<i64>()
        else {
            index += 1;
            continue;
        };
        let digits = token.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 {
            index += 1;
            continue;
        }
        let attached = &token[digits..];

        if let Some(unit_seconds) = (!attached.is_empty())
            .then(|| unit_seconds_for(attached))
            .flatten()
        {
            let total = number.saturating_mul(unit_seconds);
            best = Some(best.map_or(total, |current| current.max(total)));
            index += 1;
            continue;
        }
        if let Some(next) = tokens.get(index + 1)
            && let Some(unit_seconds) = unit_seconds_for(next)
        {
            let total = number.saturating_mul(unit_seconds);
            best = Some(best.map_or(total, |current| current.max(total)));
            index += 2;
            continue;
        }
        index += 1;
    }
    best
}

fn unit_seconds_for(token: &str) -> Option<i64> {
    match token {
        "hour" | "hours" | "hr" | "hrs" | "h" => Some(3_600),
        "minute" | "minutes" | "min" | "mins" | "m" => Some(60),
        "day" | "days" | "d" => Some(86_400),
        _ => None,
    }
}
