# Rebuild the TUI as a calm 4-zone Command Center with palette and editor ergonomics

Branch `feat/tui-command-center-ui` -> `main`, 2026-12-26.

**Decision:** Replace the redundant 2-line header + cramped bottom prompt with
a 4-zone Command Center frame: split top telemetry bar (left identity + cwd,
right active dot + readiness + gate), hairline breadcrumb/scroll rule,
consistent-margin workspace body, Amp-inspired mode-colored composer hairline
(`INSERT` / `NORMAL` / `FILTER` / `PALETTE` / `SETTINGS` / `CONFIRM`),
spacious `❯` composer with inline cursor editing and ghost completion, and a
dedicated keycap footer bar. Add a `^O` Command Palette, direct `^P` Fleet
Picker (with pinned bottom inspector and `^R`/`^S`/`^I` actions), live `^T`
theme cycling across curated 256-color palettes (including full-width
`Role::Selected` highlight bands), and theme-unified TUI `show`/`plan` cards.
Promote the `tui-pages` Labs flag into permanent behavior.

**Context:** The previous frame duplicated active/readiness state across header
and tagline, centered short views into floating vertical islands with uneven
margins, crammed a 40-cell `[>_]::[tj:...]` prompt and hints onto one bottom
row (hiding hints at 80 columns), ignored Left/Right/Delete/readline editing
keys, and rendered `show`/`plan` monochrome inside themed viewports.

**Considered:** Adding an external TUI framework (ratatui/crossterm) --
rejected to preserve the zero-dependency std-only binary and 100-line file
discipline. Copying a chat-centric agent UI verbatim -- rejected; Terminal
Jarvis is a multi-agent fleet command center, so the Home surface centers on
Active Helm, Ready Fleet quick-switch grid, and direct picker/palette actions.
Opening the palette on `/` -- rejected because slash commands (`/debug`,
`/theme`, `/help`) are typed directly and tested over PTY; `^O` avoids all
collision while preserving standard readline editing (`^A`/`^E`/`^K`/`^W`/`^U`).

**Consequence:** Every TUI surface shares one 12-role palette, consistent
container alignment, and zero-flicker surgical repaints. Headless CLI contracts
(`--plain`, `--json`, `card-show`, `card-plan`, exit codes) and the chat-mode
fallback remain intact. The `tui-pages` flag is removed per `docs/flags.md`,
and TUI golden snapshots are re-recorded for the new layout.
