# Custom Codex: Windows and Termux

Custom source is on **`main`**. Latest changes:
- **9Router goals:** preserve native goal context and real tool-call IDs on HTTP and WebSocket.
- **Fresh resume settings:** local CLI restarts/resumes use the current config, including model changes.
- **Builds:** Windows x64 and Termux Android ARM64 artifacts are available from successful Actions runs.

See [goal compatibility and resume details](docs/provider-context-and-resume.md).
The upstream introduction and installers remain below; those installers do **not** install this fork's changes.

## Fork changes and usage

- **Hide delegated chats:** optionally hide newly agent-created background tasks
  from the resume/fork picker and `/agents` list without deleting, archiving, or
  stopping them. Ordinary chats receiving task messages stay visible.
- **Recover from provider session/context limits:** recognize structured errors
  such as `session_turn_limit_exceeded`, compact automatically, and continue the
  running task after a successful summary. Recovery allows at most **two
  compaction attempts per user turn**, including repeated limits after success.
  If recovery fails, it stops and suggests `/compact`, then `continue the task`.
- **Custom provider codes:** add exact context-related error codes rather than
  relying on English error text. Authentication, policy, quota, and general
  service failures are not treated as reasons to compact.
- **Separate Actions builds:** Windows x64 and Termux Android ARM64 artifacts,
  plus a session regression-test workflow. Superseded builds are cancelled
  automatically; documentation-only changes do not rebuild the binaries.

### Enable the optional behavior

Edit `~/.codex/config.toml` (`$HOME\.codex\config.toml` on Windows):

```toml
# Root-level settings go before [tui] or any other table.
auto_compact_on_context_error = true
# Optional: only codes that your provider fixes by summarizing context.
auto_compact_error_codes = ["vendor_context_full"]

[tui]
hide_delegated_chats = true
```

Merge these keys into your existing config; do not duplicate `[tui]` or overwrite
your provider/API-key settings. Restart Codex after editing. Both switches
default to `false`; additional error codes default to an empty list.

Hiding is reversible by setting `hide_delegated_chats = false`. Explicit task-ID
access and inter-task messaging remain available. Older tasks without the new
source metadata remain visible. A “Sent by Codex from task …” heading alone is
not used to decide whether a chat should be hidden.

Recovery reuses existing compaction, preserves the session, and does not submit
a synthetic user message. Existing transport retry limits still apply within
each compaction attempt. Unknown streamed errors must retain structured JSON to
match custom codes. Providers that reject summarization itself may still need
`/new` with a handoff summary; compaction cannot guarantee a server-side quota
reset. See [configuration details](docs/config.md#fork-specific-session-options).

### Download and run this fork

Open this repository's **Actions** tab, choose a successful run for the desired
source commit, and download its artifact. Builds can also be started manually
with **Run workflow**, selecting the desired branch (including `main`):

| Workflow | Artifact | Contents |
| --- | --- | --- |
| Termux Android ARM64 | `codex-termux-aarch64` | ARM64 Android binary archive and SHA-256 file |
| Fork Windows x64 | `codex-windows-x64` | Windows CLI/server/helper ZIP and SHA-256 file |
| Fork session regression tests | No binary | Config, API, recovery, and chat-filter regression results |

Extract the downloaded artifact ZIP first. On Termux, check the inner archive
and install the executable only after closing any old Codex sessions:

```sh
sha256sum -c codex-termux-aarch64.tar.gz.sha256
tar -xzf codex-termux-aarch64.tar.gz
mkdir -p "$HOME/.local/bin"
install -m 755 codex-aarch64-linux-android "$HOME/.local/bin/codex"
export PATH="$HOME/.local/bin:$PATH"
codex --version
codex --no-daemon
```

Add that PATH entry to your shell startup file if desired; use `command -v codex`
to confirm which installation is selected. On Windows, extract the inner
`codex-windows-x64.zip`, keep its executables together, and run
`.\codex.exe --no-daemon` from PowerShell. These are custom build artifacts,
not a guarantee of a complete standalone daemon installation; use `--no-daemon`
if the CLI reports that no complete local package is available.

If an existing launcher runs `codex-native`, preserve that launcher and replace
only its native executable after closing old sessions.

Your config and sessions continue to use `~/.codex` unless `CODEX_HOME` overrides
it. Back up that directory before replacing an existing installation. Do not
put API keys in this repository or in bug reports.

### Branch safety

An active repository ruleset blocks force-pushes and deletion of `termux-build`,
with no configured bypass actors. Normal fast-forward pushes are allowed; this
is history protection, not a requirement for pull-request review or passing CI.

---

## Upstream Codex documentation

<p align="center"><strong>Codex CLI</strong> is a coding agent from OpenAI that runs locally on your computer.
<p align="center">
  <img src="https://github.com/openai/codex/blob/main/.github/codex-cli-splash.png" alt="Codex CLI splash" width="80%" />
</p>
</br>
If you want Codex in your code editor (VS Code, Cursor, Windsurf), <a href="https://developers.openai.com/codex/ide">install in your IDE.</a>
</br>If you want the desktop app experience, run <code>codex app</code> or visit <a href="https://chatgpt.com/codex?app-landing-page=true">the Codex App page</a>.
</br>If you are looking for the <em>cloud-based agent</em> from OpenAI, <strong>Codex Web</strong>, go to <a href="https://chatgpt.com/codex">chatgpt.com/codex</a>.</p>

---

## Quickstart

### Installing and running Codex CLI

Run the following on Mac or Linux to install Codex CLI:

```shell
curl -fsSL https://chatgpt.com/codex/install.sh | sh
```

Run the following on Windows to install Codex CLI:

```shell
powershell -ExecutionPolicy ByPass -c "irm https://chatgpt.com/codex/install.ps1 | iex"
```

The standalone installers download from `https://releases.openai.com/codex` by default and fall back to GitHub Releases if a metadata or asset download is unavailable. To force GitHub Releases, set `CODEX_INSTALLER_USE_RELEASES_OPENAI_COM` to `false` (`0` and `no` are also accepted):

```shell
curl -fsSL https://chatgpt.com/codex/install.sh | CODEX_INSTALLER_USE_RELEASES_OPENAI_COM=false sh
```

```powershell
$env:CODEX_INSTALLER_USE_RELEASES_OPENAI_COM='false'; irm https://chatgpt.com/codex/install.ps1 | iex
```

Codex CLI can also be installed via the following package managers:

```shell
# Install using npm
npm install -g @openai/codex
```

```shell
# Install using Homebrew
brew install --cask codex
```

Then simply run `codex` to get started.

<details>
<summary>You can also go to the <a href="https://github.com/openai/codex/releases/latest">latest GitHub Release</a> and download the appropriate binary for your platform.</summary>

Each GitHub Release contains many executables, but in practice, you likely want one of these:

- macOS
  - Apple Silicon/arm64: `codex-aarch64-apple-darwin.tar.gz`
  - x86_64 (older Mac hardware): `codex-x86_64-apple-darwin.tar.gz`
- Linux
  - x86_64: `codex-x86_64-unknown-linux-musl.tar.gz`
  - arm64: `codex-aarch64-unknown-linux-musl.tar.gz`

Each archive contains a single entry with the platform baked into the name (e.g., `codex-x86_64-unknown-linux-musl`), so you likely want to rename it to `codex` after extracting it.

</details>

### Using Codex with your ChatGPT plan

Run `codex` and select **Sign in with ChatGPT**. We recommend signing into your ChatGPT account to use Codex as part of your Plus, Pro, Business, Edu, or Enterprise plan. [Learn more about what's included in your ChatGPT plan](https://help.openai.com/en/articles/11369540-codex-in-chatgpt).

You can also use Codex with an API key, but this requires [additional setup](https://developers.openai.com/codex/auth#sign-in-with-an-api-key).

## Docs

- [**Codex Documentation**](https://developers.openai.com/codex)
- [**Contributing**](./docs/contributing.md)
- [**Installing & building**](./docs/install.md)
- [**Open source fund**](./docs/open-source-fund.md)

This repository is licensed under the [Apache-2.0 License](LICENSE).
