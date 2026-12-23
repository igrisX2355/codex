# Configuration

For basic configuration instructions, see [this documentation](https://developers.openai.com/codex/config-basic).

For advanced configuration instructions, see [this documentation](https://developers.openai.com/codex/config-advanced).

For a full configuration reference, see [this documentation](https://developers.openai.com/codex/config-reference).

## Lifecycle hooks

Admins can set top-level `allow_managed_hooks_only = true` in
`requirements.toml` to ignore user, project, and session hook configs while
still allowing managed hooks from requirements and managed config layers. This
setting is only supported in `requirements.toml`; putting it in `config.toml`
does not enable managed-hooks-only mode.

## Fork-specific session options

Add these to `~/.codex/config.toml` (root-level settings must precede `[tui]`):

```toml
auto_compact_on_context_error = true
auto_compact_error_codes = ["vendor_context_full"]

[tui]
hide_delegated_chats = true
```

Both switches default to `false`; custom error codes default to an empty list.

`hide_delegated_chats` hides newly created delegated/background tasks from the
resume/fork picker and `/agents` chat list. It does not delete or archive them,
stop their work, or disable inter-task messaging. Set it to `false` to show them
again; explicit task IDs remain usable. Existing tasks without delegation source
metadata remain visible. Receiving a message headed “Sent by Codex from task …”
does not make an ordinary chat a delegated task.

`auto_compact_on_context_error` enables recovery while sampling a running task
after a recognized provider context or session-turn-limit failure. Built-in codes
include `session_turn_limit_exceeded`, `conversation_turn_limit_exceeded`,
`context_window_exceeded`, and the existing context-window error. Additional
codes are matched exactly against structured JSON errors, not arbitrary message
text. Custom codes require a transport path that preserves the JSON error body;
unknown streamed errors that only retain a human-readable message cannot match.
Only configure codes for errors actually fixed by summarizing context.

Recovery uses the existing compaction implementation and continues the same
task after success, without submitting a synthetic user turn. At most two
recovery compaction calls are allowed per user turn, including repeated limits
after an apparently successful compaction. Existing transport-level compaction
retries still apply. Cancellation is honored; authentication/policy errors do
not trigger context recovery. If recovery fails or is unavailable, the normal
error is displayed along with advice to try `/compact`, then send
`continue the task`. It does not automatically send that message or loop forever.

This does not replace existing proactive/manual compaction behavior or force
summarization in token-budget/compaction-disabled sessions. Existing compaction
preservation and validation rules remain in force. A provider that refuses even
the summarization request may still require `/new` and a handoff summary; the
client cannot guarantee that compaction resets a provider's server-side quota.
