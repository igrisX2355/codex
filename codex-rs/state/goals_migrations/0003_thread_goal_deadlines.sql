CREATE TABLE thread_goal_deadlines (
    thread_id TEXT PRIMARY KEY NOT NULL,
    goal_id TEXT NOT NULL,
    deadline_at_ms INTEGER NOT NULL,
    budget_seconds INTEGER NOT NULL,
    created_at_ms INTEGER NOT NULL
);
