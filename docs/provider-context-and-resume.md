# Provider context compatibility and fresh CLI resumes

## Standalone context on Responses requests

Native goal continuation supplies the objective as untrusted `agent/goal_objective`
context. Other orchestration features can also supply named context. With
`untrusted_as_tool_output` enabled, canonical history represents this as a named
`function_call_output` without a `call_id`. It is not the result of a model-issued
function call, so assigning it a made-up call ID would be incorrect.

Not every Responses-compatible gateway or upstream accepts that representation.
The provider property `supports_standalone_tool_outputs` controls its outbound
encoding:

- Built-in OpenAI defaults to `true`, retaining the native representation.
- Custom providers default to `false`. Named standalone text outputs become
  ordinary user-message items containing explicitly labeled untrusted external
  context. The JSON envelope preserves the namespace, name, exact output text,
  and optional success value.
- Providers that accept the native representation can explicitly opt in with
  `supports_standalone_tool_outputs = true` in their provider table.

This is provider capability negotiation, not an HTTP retry workaround. The same
projection runs before both HTTP and WebSocket request construction, including
background compaction. Deterministic message IDs keep equivalent projected
prefixes stable for WebSocket continuation. Real function-call/output pairs keep
their original `call_id` values. Unsupported structured standalone output fails
locally and explicitly rather than losing media or silently sending invalid input.

Only the outgoing request copy changes. Existing rollouts, goals, compaction
checkpoints, tool results, subagent messages, and orchestration context are not
rewritten. This also handles standalone context retained before a feature flag
was changed. No GoalBuddy-specific rewriting or dependency is introduced.

The transport remains independently selected by the provider's
`supports_websockets` capability. This change does not enable WebSocket support
in a gateway that lacks it and does not disable any Codex orchestration feature.
The historical `responses_websockets_v2` feature name is not proof of an actual
WebSocket connection.

## Local startup and resume settings

Local TUI startup resumes and `codex exec resume` explicitly request
`thread/resume.settingsSource = "currentConfig"`. App-server reloads the current
configuration layers, applies launch overrides and managed requirements, and
does not restore saved execution settings over them. This includes the model,
provider, reasoning effort, service tier, summary selection, personality, and
permission settings. Removing a setting uses the current default rather than
resurrecting its saved value. Conversation history and native goal state remain.

The settings-source field is optional. Omission or `"saved"` retains the existing
app-server API behavior for older clients. TUI navigation, reconnects, side
conversations, and remote/cloud ownership retain their existing settings policy.
An invalid local config during resume is an error, not permission to silently
reuse an old in-memory config.
Deploy the rebuilt local app-server along with the CLI. An older independently
running local daemon can ignore a new optional protocol field; an embedded
server built into the same binary does not have that version mismatch.

Only explicit launch model/effort choices are forwarded as overrides. Resolved
values from the initial working directory are not pinned over configuration
reloaded for the resumed thread's working directory. This avoids replacing a
fresh project-specific model with an earlier in-memory selection.

An idle, unobserved, directly addressable loaded thread can be shut down and
resumed with current settings. An active/shared thread, or a parent-owned v2
subagent, cannot be rebuilt this way; the server reports a conflict rather than
silently ignoring the request or interrupting another owner's work.
This policy also rejects cold direct resumes of parent-owned children; ordinary
navigation still attaches through the existing parent-owned path.

Portable context projection changes the wire role from a standalone tool result
to an explicitly labeled user-context message. It preserves text and identifiers
on real tools, but cannot reproduce every provider's native tool-role semantics.
Native-capable providers should opt in instead. Conversation instructions and
thread-owned state are preserved rather than treated as stale global config.

Changing a provider is allowed for portable retained history. Before starting
inference, the server rejects provider changes when retained history contains
opaque encrypted content or unknown response items. The latest compaction
replacement is inspected instead of superseded pre-compaction items. No
encrypted item is deleted to make a provider change appear successful. Matching
provider IDs retain existing behavior; a provider ID alone cannot detect an
endpoint's internal upstream/account change.
Histories with rollback events are checked conservatively across all stored
items and replacement snapshots, since a rolled-back compaction may not be the
retained checkpoint. This can reject a provider migration that a full replay
could prove portable; it never deletes opaque history to force acceptance.

## Regression checks

From `codex-rs`, using the existing locked dependencies:

```sh
cargo test --offline --locked -p codex-model-provider-info --lib
cargo test --offline --locked -p codex-config --lib model_provider_proto
cargo test --offline --locked -p codex-core --lib standalone_context_projection
cargo test --offline --locked -p codex-core --test all standalone_goal_context_respects_provider_capability_on_both_transports
cargo test --offline --locked -p codex-core --test all standalone_goal_context_preserves_websocket_continuation
cargo test --offline --locked -p codex-app-server --lib provider_resume
cargo test --offline --locked -p codex-app-server --test all thread_resume_current_config
cargo test --offline --locked -p codex-tui --lib resume_model_settings_use_current_config
cargo test --offline --locked -p codex-tui --lib local_launch_resume_uses_current_config
cargo test --offline --locked -p codex-tui --lib rebuild_config_for_resume_or_fallback
```

The transport fixture covers HTTP/WebSocket crossed with native/compatible
standalone-output support, real call/output identifier preservation, and immutable
canonical input. Resume fixtures cover loading a changed on-disk model, clearing
saved reasoning effort, current approval policy, and replacing an unavailable
saved provider for portable history. Unit fixtures cover encrypted arguments,
encrypted reasoning/compaction, and compacted replacement histories.

The `test/goal-resume-9router` branch runs the fork regression workflow and the
Termux Android ARM64 workflow. Both use sccache's local disk backend, saved and
restored as separate 4 GiB Actions cache snapshots, with incremental compilation
disabled and cached Cargo source downloads. This avoids one cache service write
per compilation; the initial direct-GHA trial reported cache write errors. The first
run populates the compiler cache; later runs can reuse compatible compilations.
The only release build is `aarch64-linux-android`; Linux-hosted test executables
are used for regression validation, not published as additional CLI builds.
The build verifies the Android linker and AArch64 ELF architecture before
uploading `codex-termux-aarch64` with a checksum. It does not install or replace
the local binary. CI regenerates stable/experimental app-server exports and
the Python contract and requires the generated artifacts to be checked in.

For a deployment check, capture redacted request metadata and input item shapes
at the Codex-to-9Router and 9Router-to-upstream boundaries. Never record API keys
or goal/tool text unnecessarily. Verify normal chat, goal creation/continuation,
post-compaction goal updates, GoalBuddy orchestration, subagent messages, and real
tool results on every supported transport. A mock regression does not establish
which upstream generated a historical gateway error or prove a live deployment's
WebSocket capabilities.
