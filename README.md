# Custom Codex: Windows and Termux

## Fork features and configuration

**The custom implementation and build workflows live on [`termux-build`](https://github.com/igrisX2355/codex/tree/termux-build), not this `main` branch.** This section documents the fork; the upstream introduction remains below. Upstream installers do not install these custom changes.

- **Hide delegated task chats:** optionally hide newly marked delegated tasks from the resume/fork picker and agents list without deleting their history or disabling task messaging. Older tasks without source metadata remain visible.
- **Automatic context-limit recovery:** recognize structured provider errors such as `session_turn_limit_exceeded`, compact, and resume the running task after successful compaction. Recovery is bounded to two compaction attempts per user turn; existing transport retries still apply.
- **Custom provider error codes:** opt in exact context-related codes. Authentication, policy, quota, and general service failures are not reasons to compact. Custom matching requires preserved structured error JSON.
- **Windows and Termux builds:** separate GitHub Actions workflows produce Windows x64 and Android ARM64 binaries; a separate session regression workflow checks recovery and chat filtering. No local compilation is required.

### Enable the optional features

Configuration is **TOML, not YAML**. Merge these settings into `~/.codex/config.toml` (`$HOME\.codex\config.toml` on Windows), preserving existing providers, credentials, and tables:

```toml
# Place root-level keys before any [table] headers.
auto_compact_on_context_error = true
# Optional: add only provider-specific codes resolved by compaction.
auto_compact_error_codes = ["vendor_context_full"]

[tui]
hide_delegated_chats = true
```

Do not duplicate an existing `[tui]` table: add its setting to that table. Both switches default to `false`; custom codes default to an empty list. Restart Codex after editing. Hiding is reversible and does not prevent explicit task-ID access. A “Sent by Codex from task …” heading alone does not identify a hidden task.

If recovery fails, Codex stops and suggests `/compact`, followed by `continue the task`. A provider that refuses summarization may still require `/new` and a handoff summary; compaction cannot guarantee a server-side quota reset. See the [full fork configuration documentation](https://github.com/igrisX2355/codex/blob/termux-build/docs/config.md#fork-specific-session-options).

### Downloads and installation

In this repository's **Actions** tab, select a successful run on `termux-build` for the desired source commit:

| Workflow | Artifact | Platform |
| --- | --- | --- |
| Termux Android ARM64 | `codex-termux-aarch64` | Android ARM64 / Termux |
| Fork Windows x64 | `codex-windows-x64` | Windows x64 |
| Fork session regression tests | No binary | Session/configuration regression checks |

Extract the artifact ZIP, verify the included SHA-256 checksum, then extract its inner archive. On Termux, the executable is `codex-aarch64-linux-android`; on Windows, keep the extracted CLI/server/helper executables together. See [full installation instructions](https://github.com/igrisX2355/codex/tree/termux-build#download-and-run-this-fork).

Standalone builds may require `--no-daemon` if no complete local package is installed. If your existing `codex` launcher already supplies that flag and executes `codex-native`, preserve the launcher and replace only its native executable. Close other sessions before replacing their executable, or install via an atomic rename; running sessions retain the old binary until restarted.

Your configuration, credentials, and sessions remain in `~/.codex` unless `CODEX_HOME` overrides it. Back them up before changing installations, and never commit API keys. The `termux-build` branch has force-push and deletion protection; this statement does not imply protection for `main`.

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
