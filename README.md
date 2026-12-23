<div align="center">

# Terminal Jarvis

**Switch between AI coding agents without leaving your terminal.**

[![npm](https://img.shields.io/npm/v/terminal-jarvis.svg?logo=npm&style=flat-square)](https://www.npmjs.com/package/terminal-jarvis)
[![crates.io](https://img.shields.io/crates/v/terminal-jarvis.svg?logo=rust&style=flat-square)](https://crates.io/crates/terminal-jarvis)
[![CI](https://img.shields.io/github/actions/workflow/status/BA-CalderonMorales/terminal-jarvis/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/BA-CalderonMorales/terminal-jarvis/actions/workflows/ci.yml?query=branch%3Amain)
[![License: MIT](https://img.shields.io/badge/license-MIT-yellow.svg?style=flat-square)](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/LICENSE)

[Quick start](#quick-start) · [Install](#install) · [Commands](#commands) · [Agent catalog](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/supported-agents.md) · [Docs](#docs)

</div>

Use one picker for **Codex, Claude Code, OpenCode, GitHub Copilot, Aider** and more.
See which tools are ready, choose a default, and preview the exact command before
launching it. Each agent keeps its own login and settings.

![Terminal Jarvis showing agent readiness, switching to Codex and previewing a headless command](https://raw.githubusercontent.com/BA-CalderonMorales/terminal-jarvis/main/docs/demo-tui.gif)

<div align="center">

[Still image](https://raw.githubusercontent.com/BA-CalderonMorales/terminal-jarvis/main/docs/demo-tui.png) · [How we recorded this session on Omarchy](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/demo.md)

</div>

## Quick Start

**Try the switcher** with Node.js 18.17 or newer. The npm launcher downloads
and verifies the matching Terminal Jarvis binary on first use.

```sh
npx terminal-jarvis tui
```

Type `list` and press **Enter**. Filter by typing `opencode`. Use **↑** or **↓**
to highlight OpenCode, then press **Enter** to make it your default without
launching it. Type `exit` to return to your shell.

**Compare two agents** before installing either one. Ask Terminal Jarvis how
each CLI accepts a task without opening its interactive interface.

```sh
npx terminal-jarvis plan codex headless
npx terminal-jarvis plan opencode headless
```

Look for the `command` line. Codex uses `codex exec` and OpenCode uses
`opencode run`. Both plans flag headless execution as `dangerous` and show
the confirmation flags it requires. Neither preview runs an agent.

> **Before you run an agent**
>
> Coding agents can edit files and execute shell commands.
> Review the plan and try unfamiliar tools in a disposable workspace
> such as [GitHub Codespaces](https://github.com/codespaces).
> Terminal Jarvis does not sandbox the agent.

## Install

Pick one method for regular use. All three provide `terminal-jarvis`.
The npm package also provides the short command `tj`.

| Method | Install command |
|---|---|
| [npm](https://www.npmjs.com/package/terminal-jarvis) | `npm install -g terminal-jarvis` |
| [Homebrew](https://github.com/BA-CalderonMorales/homebrew-terminal-jarvis) | `brew install BA-CalderonMorales/homebrew-terminal-jarvis/terminal-jarvis` |
| [Cargo](https://crates.io/crates/terminal-jarvis) | `cargo install terminal-jarvis` |

[Download a native binary](https://github.com/BA-CalderonMorales/terminal-jarvis/releases/latest) for Linux, macOS or Windows, or see the [installation guide](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/installation.md) for supported architectures and PATH troubleshooting.

## Commands

### Switch from the shell

```sh
terminal-jarvis list                 # Browse the catalog
terminal-jarvis show opencode        # Inspect OpenCode's capabilities
terminal-jarvis use opencode         # Save OpenCode as the default
terminal-jarvis current              # Confirm the selection
terminal-jarvis plan headless        # Preview the default agent's command
```

The [catalog](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/supported-agents.md)
lists 25 CLIs, including retiring and retired tools. Support varies by agent,
action and platform. Check the [support matrix](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/support-matrix.md)
for evidence and verification dates.

### Preview a change

```sh
terminal-jarvis install opencode --dry-run
terminal-jarvis uninstall opencode --dry-run
```

These previews show how Terminal Jarvis would install or remove OpenCode.
Review the command and its source before dropping `--dry-run`.

### Use plans in scripts

```sh
terminal-jarvis plan codex headless --json
```

Read `data.command` for the argument list (`["codex", "exec"]` here) and
`data.effect` for the risk classification. Use `--plain` for line-oriented output.
See [automation](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/usage.md#automation) for the JSON fields and [usage](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/usage.md) for noninteractive confirmation rules.

<details>
<summary><strong>Command reference</strong></summary>

Use these after `terminal-jarvis` in a shell. A *harness* is the catalog
entry for an agent CLI, such as `codex` or `opencode`.

| Command | What it does |
|---|---|
| `tui` | Open the interactive switcher. A bare `terminal-jarvis` also works in a terminal. |
| `list` / `show <harness>` | Browse the catalog or inspect one entry. |
| `graveyard` | Find retirement dates and suggested replacements. |
| `check` | Check the local setup, including version probes for installed tools. |
| `auth help <harness>` | Look up login and credential setup. |
| `use <harness>` / `current` | Set or display the active agent. |
| `plan [harness] <capability>` | Inspect a command without running it. |
| `run [harness] [capability] [args...]` | Run an agent capability subject to its launch checks. |
| `<harness> [args...]` | Invoke an agent directly through the launch checks. |
| `install <harness>` / `update [harness]` / `uninstall <harness>` | Manage an agent. Preview changes with `--dry-run`. |
| `security` / `security audit` / `security <harness>` | Check local setup and inspect security plans. |
| `gate status` / `gate list` / `gate enable trivy` / `gate run trivy` / `gate disable` | Inspect, configure or run a local scan. |
| `config show` | Inspect the active configuration. |
| `version --verbose` / `--version` | Check the installation source or version. |
| `self-update --dry-run` | Preview the update command for Terminal Jarvis itself. |

In the switcher, `home` or `clear` returns to the welcome screen. Use `exit` to leave.

On builds that include [feature flags](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/flags.md),
`terminal-jarvis settings` lists the available options and their current values.

</details>

## Docs

| I want to… | Start here |
|---|---|
| Fix a missing tool, slow scan or blocked install | [Troubleshooting](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/troubleshooting/index.md) |
| Understand launch checks and optional Trivy scans | [Security gates](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/security-gates.md) · [Maintainer guide](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/maintainer.md) |
| Understand how the nine capabilities work | [Capability contract](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/harness-capability-contract.md) · [Agent sources](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/harness-sources.md) |
| Build, test or contribute | [Development](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/development.md) · [Architecture decisions](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/architecture-decision-records/README.md) |
| Check what shipped | [Changelog](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/CHANGELOG.md) · [Legacy notes](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/legacy-notes.md) |

Workspace scans are off by default. If you enable the Trivy gate and Trivy is
missing, Terminal Jarvis warns and continues without scanning. Use
`terminal-jarvis gate status` to check your configuration.

## Layout

From a checkout, run `cargo run -- list` to inspect the catalog. The Rust CLI
uses only the standard library at runtime.

| Path | What's there |
|---|---|
| `harnesses/<agent>/` | One `index.toml` for the agent and one per capability, such as `headless/index.toml`. |
| `src/cli/`, `src/tui/` | Shell commands and the interactive switcher. |
| `src/contracts/`, `src/catalog/` | Shared types and catalog validation. |
| `src/context/`, `src/diagnostics/` | Active agent, platform detection and readiness checks. |
| `src/runtime/`, `src/security/`, `src/gates/` | Command execution, permissions and workspace scans. |
| `flags/`, `gates/` | [Feature flags](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/flags.md) and scanner definitions. |
| `tests/`, `scripts/` | Integration tests, verification and release tooling. |

[All documentation](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/index.md) · [Why Terminal Jarvis exists](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/docs/what-is-this.md) · [MIT license](https://github.com/BA-CalderonMorales/terminal-jarvis/blob/main/LICENSE)

Listed in [Awesome Gemini CLI](https://github.com/Piebald-AI/awesome-gemini-cli).
