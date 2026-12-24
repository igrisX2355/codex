//! Extension crate for the `/goal` feature.

mod accounting;
mod analytics;
mod api;
mod autopilot;
mod events;
mod extension;
mod metrics;
mod runtime;
mod steering;
mod tool;

pub use api::GoalObjectiveUpdate;
pub use api::GoalService;
pub use api::GoalServiceError;
pub use api::GoalSetOutcome;
pub use api::GoalSetRequest;
pub use api::GoalTokenBudgetUpdate;
pub use autopilot::PersistentIntent;
pub use autopilot::detect_persistent_intent;
pub use autopilot::objective_from_prompt;
pub use autopilot::start_persistent_goal;
pub use codex_tools::CREATE_GOAL_TOOL_NAME;
pub use codex_tools::GET_GOAL_TOOL_NAME;
pub use codex_tools::UPDATE_GOAL_TOOL_NAME;
pub use extension::GoalExtension;
pub use extension::GoalExtensionConfig;
pub use extension::install_with_backend;
pub use runtime::GoalRuntimeHandle;
pub use runtime::PreviousGoalSnapshot;
pub use tool::CreateGoalRequest;
