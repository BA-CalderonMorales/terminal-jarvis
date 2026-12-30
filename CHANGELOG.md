# Changelog

## [0.1.28] - 2026-12-30

### Added

- adopt Blood-port learnings (pre-compiled catalog, read-only host, calm TUI chrome) (#251)

## [0.1.27] - 2026-12-26

### Added

- **tui**: full-width centered Command Center, prism-bloom intro, clean install streaming, and updated demo (#249)
- **tui**: redesign TUI as 4-zone Command Center with palette, inline editor, and themed cards (#248)

## [0.1.26] - 2026-12-26

### Added

- **tui,cli**: sharpen TUI overlays, CLI tables/check UX, idle CPU, and settings panel (#246)
- **tui**: ship the TUI pages behind the tui-pages Labs flag (#240)
- **gates**: offer Semgrep, Opengrep and Grype behind scanner-choice (#239)
- **flags**: declare feature flags as data and add the settings command (#237)

### Fixed

- **security**: bump scripts/demo Go version to 1.26.11 (#243)

## [0.1.25] - 2026-11-22

0.1.24 was prepared but never published, so its changes (below) reach
users for the first time in this release, together with everything merged
since.

### Added

- `uninstall --dry-run` previews the removal command, its effect and the exact
  consent token instead of exiting 5.
- `--no-input --confirm=<capability>:<agent>` lets a headless run consent to an
  installer whose script cannot be pre-scanned (support `unknown`). Without it
  the run exits 5 and names the script host and both ways forward: review it in
  a terminal, or confirm it. A wrong token is rejected with the exact token it
  expected.
- `plan` and the install/update consent line carry a retirement line (verb,
  date and successor) before the flags, so nobody installs a departing tool
  without reading it. `list` gains a STATUS column (maintained, retiring,
  retired) with retired and retiring counts in its footer; `--plain` appends
  `status=` after `support=`.

### Changed

- `--dry-run` is unconditional past consent: an `unknown` installer previews
  with exit 0 because nothing executes. Unclaimed capabilities (`stub`,
  `manual`, `unsupported`, `disabled`) and incompatible platforms still block.
- Amp and Claude Code install with their own installers, and eca, forge, goose,
  hermes and openclaw use script installers. Every one is `unknown` (consent
  required) and fail-closed: a failed download exits non-zero and never reaches
  the shell.
- Nine harnesses were re-verified on 2026-11-15 (amp, claude, eca, forge,
  goose, hermes, jules, openclaw, opencode) and carry real sources in place of
  the internal placeholders. Other npm installs now pin `@latest` (Letta stays
  untagged so npm can pick a release that matches the host's Node). The Jules
  rows say "retiring" with the 2026-12-31 shutdown date, and ECA keeps its own
  `eca` installer, not the separate `eca-cli` one.
- opencode moves to `@opencode/cli` (V2). `update` runs `npm update -g
  @opencode/cli` and does not migrate an existing V1 `opencode-ai` install;
  follow opencode's V1 migration guide to remove the old package.
- The styled `list` table shows STATUS in place of SUPPORT; `--plain` keeps
  `support=`.
- `uninstall` on a script-installed harness with no documented remover (forge)
  says so and points at the vendor docs; OpenClaw declares its documented
  removal. Forge's vendor installer removes an existing npm install before it
  downloads, so a failed download can leave no forge.
- A retirement is a date, not a status. A `sunset_at` still ahead reads as
  `retiring`/`retires`; one already reached reads as `retired`. Both stay out
  of the maintained fleet, and `list`, `show`, `graveyard`, the dashboard and
  `check` say which. `check` warns about a retired harness and only informs
  about a retiring one, and a retiring selection stays healthy. `graveyard
  --plain` and `--json` add `state=retired|scheduled`. Jules (shutting down
  2026-12-31, successor Antigravity) is the first retiring entry; Gemini CLI
  stays `retired`.

### Fixed

- `check` exits 0 on a fresh machine. An uninstalled harness, an unset
  credential (a harness that needs all of several names still warns), no
  selected harness, a config directory not created yet, a
  source build without distribution metadata, and the embedded gate catalog
  are reported as information instead of errors or warnings, and an install
  channel that cannot be identified (an extracted archive) warns instead of
  failing, since `update` already refuses with guidance; only broken
  state (a shadowed or unreadable executable, including a selected one; an
  unknown or retired selection; a credential or distribution value that is
  set but blank or malformed) asks for attention. An
  uninstalled harness now suggests `terminal-jarvis install <name>`.
- Catalog evidence older than its refresh window no longer blocks install,
  update, launch, or readiness. In 0.1.23, rows that aged past 30 or 90
  days refused to run, `--dry-run` included, and installed tools read as not
  ready; the only fix was a catalog refresh users cannot make. `plan` and
  `show` still report evidence age.

## [0.1.24] - 2026-11-04

### Added

- `graveyard` lists retired harnesses with the retirement date, what happened,
  and the vendor's successor; `--plain` and `--json` carry the same record.
  Gemini CLI was retired for consumers on 2026-06-18 and is the first entry.
  Retired tools keep their install and removal truth but are counted apart
  from the maintained fleet, shown with a `[sunset]` chip in the picker, and
  never reported as ready.
- The path picker is now an overlay: arrows move a cursor, typing narrows the
  fleet live, Enter selects, Esc closes, and digits still jump by picker
  position while the filter is empty. The frame's status rule always names the
  active harness, fleet readiness, and gate posture.
- `--json` for `list`, `show`, and `plan` publishes structured catalog fields
  beside the rendered text, so a tool can decide from fields.
- `Tab` completes command and agent names in the prompt, `?` opens help, and
  the first-use conversation notice is accepted with a bare `Enter` instead of
  a retyped command.

### Changed

- `?` opens help and `q` leaves from normal mode; a terminal that shrinks below
  the frame announces the switch to the line prompt instead of changing
  silently.

### Fixed

- Paging and Tab decode through the real terminal input path; completion after
  Unicode whitespace stays on valid character boundaries.
- Compact frames keep gate posture visible. Frame navigation shares the painted
  row budget, and picker rows retain the active marker within their cell budget,
  including clipped wide-character descriptions.
- Streaming preserves the original dangerous-execution intent requirements.
  Direct and run-style install/update commands verify the agent binary without
  changing the active selection.
- Interactive agent launches keep the terminal even when a capability is named
  explicitly; piped output follows the resolved capability and interaction mode.
- Install and update receipts check the agent binary, rather than treating an
  available package manager as proof the agent can be launched.
- Local version probes drain both output streams within a three-second deadline,
  cap captured output, clean up ordinary descendants, and reject failed commands.

- Uninstall prefers a harness's own documented remover, inverts npm/uv/cargo
  installs otherwise, and re-checks the binary so a copy from another channel
  is reported as incomplete instead of removed.
- `cursor-agent` installed a third-party PyPI package instead of Cursor's CLI;
  it now uses Cursor's official installer. `pi` installs with the
  `--ignore-scripts` flag its docs require.
- Arrow keys decode again: the escape replay fed the already-consumed `Esc`
  back into the decoder, so every CSI key arrived as `Ignored`.

## [0.1.23] - 2026-10-29

### Fixed

- Conversation turns now pass the ordinary launch guards and workspace gate.
  Dangerous turns require `converse --allow-dangerous ...`; state-changing
  turns confirm before running. Ctrl+C and Esc end the conversation and leave
  cancellation usable for subsequent commands.
- Current-directory `harnesses/` and `gates/` no longer replace installed or
  bundled policy. Set explicit catalog environment overrides for custom data.
- Freshness uses the runtime UTC date. Stale rows remain inspectable but cannot
  execute. Seven expired verified rows are downgraded to expected, retaining
  their actual evidence dates; no upstream verification is claimed by this bump.
- Streamed commands own ordinary descendants on Unix and use suspended-start
  Job Objects on Windows. Output queues, long-line chunks, and conversation
  replies are bounded. Interactive terminal launches keep terminal ownership.
- PTY fixtures isolate terminal settings and UI mode, set real geometry, and
  clean up on failure. Unix-only card snapshots no longer break Windows builds.


- The scheduled mutation run no longer fails on ten surviving mutants. The
  nightly was red on `main` for three nights while every pull request stayed
  green: a pull request mutates only its own diff and the full suite runs only
  nightly, so a gap in unchanged code was invisible until the schedule found
  it. Two of the ten were killable and now are -- the auth note's env-mode
  comparison and the candidate list's platform guard each have a test that
  separates the two branches. The rest are paths a linux runner cannot observe
  (a Windows-only rename arm, a deadline boundary only a race can hit, a
  comment filter whose two variants parse identically) and are excluded with
  their reasoning attached. One exclusion had silently stopped matching after
  the file moved under it; it is re-anchored, and it was the schedule that
  caught that.
- The tui names the terminal window. The window and the tab said `foot` -- the
  terminal that launched the tui -- because nothing set a title, and the README
  recording shows it. It reads `terminal-jarvis` now.

## [0.1.22] - 2026-10-21

### Fixed

- The npm release path ships one publisher. The tag job and the stable, beta,
  and recovery workflows call `scripts/bash/release/logic/publish-npm.sh`
  instead of carrying inline `npm publish` blocks, so the exact rehearsed bytes
  are the ones that run.
- A published version and every moved dist-tag are confirmed by polling until
  the registry serves them (600 seconds), not by one immediate read. v0.1.21
  published successfully and was reported as failed because npm acknowledges a
  write before it serves it; that false failure cannot recur.
- The tag npm job checks out the repository before it calls the publisher. On
  v0.1.21 it downloaded only an artifact, so the script was absent and the job
  died with exit 127 after crates.io, the GitHub release, and the Homebrew tap
  had already shipped.
- The tag npm job falls back to `NPM_TOKEN` while the npm Trusted Publisher is
  being registered, so a release is not blocked on an external setting. Once
  the publisher is registered, removing the token makes OIDC the only path.
- `publish-npm --dry-run` validates the stage and prints the publish or retag
  action without touching the registry, and `--dist-tags` accepts a single
  channel for the manual workflows.
- The publisher refuses a `--version` that does not match `Cargo.toml`.

### Added

- `scripts/bash/verify/index.sh workflow-checkout` fails when any workflow job
  invokes a repository script without `actions/checkout`; it runs in verify
  step 11.
- The publish rehearsal covers the single-tag and dry-run paths, and the npm
  toolchain guard matrix lives in its own rehearsal script.

## [0.1.21] - 2026-10-18

### Fixed

- Running a tool no longer stops at a consent prompt. An interactive launch
  (`ui`, a bare `run`) hands the terminal to the harness, which asks its own
  questions; the `Continue with ui:<harness>? [y/N]` keystroke in front of it
  was friction with nothing to review, and its default was NO. State-changing
  headless runs still confirm, and a dangerous capability still needs
  `--allow-dangerous`.
- Command output no longer gains a blank line: the frame closed an already
  closed line, so the centered body jumped a row whenever a command finished.
- A streamed install can be cancelled. Ctrl+C or Esc stops the child and
  returns the prompt with `cancelled` in the card; the session's SIGINT
  handler had been swallowing Ctrl+C while a stream ran, so a hung installer
  left the tui with no way out.
- A streamed child gets no controlling terminal, so an installer that reads
  `/dev/tty` (hermes does, for a `sudo` prompt) can no longer reach past our
  pipes and paint over the frame -- it fails closed instead of bricking the
  run.
- The viewport floor drops from 50 to 40 columns, and the consent question
  falls back to `Continue? [Y/n]` when the frame cannot hold the full line: a
  narrow terminal is composed and clipped by the frame, never wrapped by the
  terminal itself, and the bracket is always visible.
- The consent bracket is the real default on every surface. The terminal
  strategy hardcoded `[y/N]`, so an install asked `Continue with
  download:x? [y/N]` and Enter *declined* it -- the opposite of the documented
  intent, and inconsistent with the frame. The lead also wraps to the real
  terminal width now.
- A narrow terminal stays on the frame. The floor drops to 20 columns and
  `size()` no longer widens a narrow window to a floor, so the frame composes
  at the REAL size and clips its own rows (`cols - 2`) instead of the terminal
  wrapping a long install line and walking the prompt up the screen.
- A running install says how to leave it: the modeline reads `esc or ctrl-c
  cancels` for the duration, and the log is capped so a chatty installer cannot
  grow the body without bound.
- `modeline::prompt` no longer panics when the prompt is wider than the frame
  and there is no scroll badge: the gap saturates.
- A blank line in an install log stays blank. `classify` labelled every empty
  line `INFO`, so a tool's paragraph breaks became rows that read as content --
  `info` with nothing after it, which is the extra line that showed up after an
  install. Blank input now passes through as spacing.
- The frame never grows past the terminal. `Drop for Session` printed the
  alt-screen exit with `println!` -- a stray newline after the last frame,
  which scrolls the restored screen by a row -- where `suspend` already used
  `print!`.
- Esc is one keypress again, and a quick second Esc is no longer swallowed:
  the escape resolver treated `Esc Esc` as an Alt combo and decoded the pair to
  `Ignored`, eating both. An Alt combo also replays its key now (the replay
  used to decode to `Ignored` and eat the key as well).
- The escape resolver no longer deadlocks the reader. Its continuation thread
  blocked in a `read` while holding the stdin lock, so the next keypress waited
  on a mutex instead of the parked byte -- the tui froze until another key
  arrived. It now waits for readiness within the window, so the lock is never
  held past it.
- Normal mode has a way back. Esc entered it, but nothing left it: `i`, `a` and
  Esc all did nothing there, so the prompt was dead until the session
  restarted. `i` and Esc both return to Insert now, and the modeline says so
  (`esc or i to type`).
- The escape resolver no longer hands one keypress back twice. It parked the
  continuation byte *after* sending it, racing the reader's own bookkeeping, so
  a fast `Esc Esc` could produce two Escapes.
- The release path stops at the boundary instead of after it. The npm publisher
  now requires a dist-tag-capable client -- npm 11.21.0+ in the 11.x line, or
  12.2.0+ in the 12.x line -- before it touches the registry, and CI installs
  one: a client that can publish but not retag ships a release whose `latest`,
  `stable`, and `beta` still point at the previous version.
- The two rerunnable proofs require the contrast they advertise. `claim-earned`
  fails when the pre-fix binary already refuses the stand-in (printing the
  diagnostic), and `windows-clippy` fails when the pre-fix tree passes strict
  clippy, so a baseline that cannot fail -- or a working tree that cannot pass
  -- is no longer recorded as an old-fails/new-passes `ok`. Both scripts are
  executable through the verify index again, as `docs/development.md` documents
  them.
- The claim inventory no longer overstates its own mechanisms. A row's
  `held_by` is selected by manifest schema, capability, and support state
  instead of by field name: a gate manifest reports `asserted` (the gate loader
  parses it; the catalog shape gate never sees it), and `effect`/`network`/
  `interaction` report `asserted` on a capability `effect_truth` does not arm
  (92 rows). An `unknown` row's empty platform scope is `asserted`, not
  `inert`, because `guard_policy` admits it once a terminal session consents.
- `local-cd --check-auth` no longer advises renewing an npm automation token the
  tag release does not use; it says the OIDC publish needs no local login and
  that only the manual channel workflows use `NPM_TOKEN`.

### Changed

- The frame is one themed surface. The active theme now paints body content,
  not only the chrome: the header, the first-boot primer, `status`, `help`,
  the `list` heading, and the install/update verdict cards all name a role
  (`title`, `accent`, `label`, `value`, `ok`, `warn`, `err`, `rule`) that the
  theme resolves. `/theme` repaints everything, and each of the six themes is
  a full design rather than three colours.
- Section headings name the screen on every layout (`commands ───`,
  `readiness ───`, `ready now ───`, `one install away ───`), so moving between
  screens is legible.
- The header shows the working directory again. The brand tagline was dead
  signal and is now the lowest-priority tail, so a roomy terminal shows the
  path and a narrow one keeps the readiness verdict.
- Narrow viewports drop a table's secondary column instead of clipping it:
  `help` and the primer lose their purpose column below the width the full
  table needs, and any remaining overflow is clipped rather than allowed to
  spill past the frame.
- `help` aligns every purpose column to the longest command, and the primer's
  rule spans the command block.
- A lifecycle run owns the screen: `install`, `update`, and a run start from a
  clean body, so the primer and the previous command's output yield to the task
  under way instead of accumulating on top of it.
- The live log lost its wall-clock stamp. Rows read `info   message`,
  `warn   message`, `error  message` -- the level in its theme role, the
  message as body text -- and the runner keeps the level a line declares
  instead of guessing over the whole line. A row that is not a classified log
  line (a gate note, an advisory) passes through untouched.
- The verdict card is scannable: `✓ installed droid · 3.2s · now active`, and a
  failed run answers `✗ ...` instead of a bare line.
- Raw mode is held for the whole run, so a key typed while the child works no
  longer echoes into the frame.
- A command's first frame lands before the guard chain blocks: typing
  `install droid` and pressing Enter now shows the plan and the consent
  question at once, so the second Enter is an informed one instead of a guess
  at a screen that never changed. Typed-ahead input is read unbuffered, so a
  pasted or quickly typed line no longer stalls behind `std::io::stdin()`'s
  internal buffer while the reader waits on a `poll` that cannot see it.
- The decision is at the cursor. A consent question now takes the prompt row
  -- `Continue with download:crush? [Y/n]` sits where you are already looking
  -- and the body bottom-anchors for the decision, so the plan it is asking
  about sits directly above the question instead of in the middle of the
  frame.
- The plan is one sentence for every install mechanism:
  `install crush · npm · @charmland/crush`,
  `install droid · remote script · app.factory.ai`,
  `install aider · uv tool · aider-chat@latest`. The raw argv said neither the
  mechanism nor where the bytes come from, and `sh -c 'curl … | sh'` reads as a
  dare rather than a plan.
- A run is a log. The body bottom-anchors while a command streams or a
  transcript grows, so the newest row sits directly above the prompt instead of
  in the middle of the frame; the primer and one-shot cards (`status`, `help`,
  `show`, `list`) stay centered. Chat mode no longer prints a blank line for an
  empty command.

## [0.1.20] - 2026-10-17

### Fixed

- the test suite passes on a clean Windows `PATH`. Process fixtures no longer
  assume POSIX utilities (`sh`, `true`, `false`, `echo`) are resolvable; they
  use `cmd` on Windows, and the release preflight tests derive Git's `sh.exe`
  from `git --exec-path` so Git Bash never has to be on `PATH`. Catalog
  coverage now reads each row's declared `platforms`, so a capability narrowed
  to another platform is asserted as correctly blocked (exit 4) instead of
  assumed runnable. `default_home`'s test pins `HOME`, which Windows leaves
  unset.

## [0.1.19] - 2026-09-08

### Added

- `converse <turns> <a> <b> <topic...>` in the tui: a tab where two harnesses
  hold a one-shot conversation, one turn per frame, with a hard 12-turn cap.
  Experimental: first run shows a consent warning (feedback via Discord or
  GitHub issues); the banner stays on every transcript.
- Hermes Agent headless is real now (`hermes -z`), no longer a `--help` stub.
- Converse reads like a chat: rounded bubbles (first harness left in the
  theme accent, replies right in a second accent), scroll follows the
  newest turn, and every turn logs `⏳ responding` / `✓ replied in Ns · N
  words`.
- `show` leads with the harness identity in rich mode.
- installs and updates verify the binary actually landed on PATH and warn
  when a shell restart is needed.
- in-frame consent answers one keystroke (raw mode) and can no longer
  decline a pressed `y`; typed-ahead answer tails never leak into the
  prompt buffer, and a retired key reader can no longer freeze the tui.
- converse streams turns with scroll: stderr paints as classified rows
  while the child works, and j/k/arrows/PgUp/PgDn/g/G scroll mid-turn.
- streamed installs and updates settle with the human verdict card
  (`installed x · now active`) and adopt the harness.
- typed flags work in-frame: `install x --no-input --confirm=download:x`
  reaches the same guards headless does.
- `uninstall <harness>`: an explicit removal verb whose uninstaller
  derives from the download plan (npm/cargo); consent defaults to NO
  with its own `uninstall:<name>` confirm token.
- install and update consent defaults to yes (`[Y/n]`); uninstall keeps
  `[y/N]` -- removal is never an accidental Enter.
- gate screens speak the human-line language of show; `gate help` /
  `gate --help` prints the gate surface with the piping note.
- the chrome degrades by priority on small terminals: at <=40 columns
  the header keeps only the readiness verdict; at <=60 the modeline
  hint degrades to its primary clause.
- one word-boundary wrapper serves show, the gate screens, and the chat
  bubbles: no row ends mid-word, wide glyphs count two cells.

## [0.1.18] - 2026-09-04

- `show` redesigned: human lines (description, aligned binary/setup/support
  fields, one line per capability with its summary) instead of the
  capability-truth table -- cell-aware wrapping keeps every line inside the
  viewport, and the block joins the centered dimmed body treatment.
- First-boot primer: commands in natural-order (home, status, list,
  `<number|harness>`, plan, install, show, debug, exit) with install and
  show added; bare `debug` now resolves in the tui.
- Cursor parks exactly where the next keystroke lands (the borderless
  prompt row kept a one-column border calibration).
- Themes: the chrome palette is theme-driven -- the greyed layer and the
  accent follow the vibe; six themes ship.

## [0.1.17] - 2026-09-04

- Minimalist centered TUI: the frame is gone -- one merged header line
  (identity, active harness, readiness verdict, working directory, with
  priority-ordered truncation), a dim rule, and a centered dimmed body.
  Command output and the first-boot primer share the treatment; wide
  content degrades to flush-left.
- `/theme`: live palette switching (`default`, `midnight`, `ember`, `moss`,
  `solarized`, `mono`), case- and separator-insensitive; pinned at boot via
  `TERMINAL_JARVIS_THEME`.
- In-frame command capture: management commands (install, update, gate,
  package checks) run inside the frame -- their streams land in the body
  as console lines instead of painting over the alt-screen. Harness runs
  still own the real terminal.
- Surgical repaints: cursor-home overwrite without full-erase, and explicit
  carriage returns so raw-mode frames never stair-step.
- Full-viewport TUI: on terminals that can hold it (50+ cols, 10+ rows, ANSI),
  the switcher paints the command center and repaints in place after every
  command, so nothing scrolls. A terminal that shrinks below the floor
  falls back to chat mode.
- Viewport hardening: catalog strings are sanitized before they reach the
  frame (color survives; OSC/cursor/query sequences and control bytes do
  not), wide glyphs measure as two cells so borders never drift, signal
  interrupts no longer end the session silently, and idle Ctrl+C leaves the
  frame intact.
- `update --dry-run` (bare) prints the fleet update summary instead of a
  usage error.
- `security` usage errors name the valid forms:
  `usage: terminal-jarvis security [status|audit|<harness>]`.
- Unknown command/harness failures state their next action exactly once.
- Session WRITE failures map to `session_unwritable` (exit 3) advising the
  Terminal Jarvis home directory (`session_invalid` remains the code for
  unreadable/corrupt session files). A failed post-install adopt now warns
  instead of silently claiming success.

## Up next (roadmap, not yet started)
## [0.1.16] - 2026-09-02

- Windows: npm-style `.cmd` shims now resolve when spawning harnesses --
  `terminal-jarvis run <harness>` no longer fails with "not found on PATH"
  for npm-installed agents. The security preflight and the spawn path agree
  on the same binary, gate scans resolve `trivy` the same way, and the
  package check resolves `npm`/`trivy` through PATHEXT.
- The test suite compiles and passes on Windows; pty-driven TUI acceptance
  tests are Unix-only by design.

## [0.1.15] - 2026-08-14

- Headless gate scans are deadline-bounded: a stuck scanner is killed after
  the timeout (env-tunable, clamped to 24h) instead of hanging the command,
  and scan output is never truncated.
- `gate.toml` selection tolerates whitespace, inline comments, and malformed
  lines instead of silently disabling the gate.
- The jules harness reports its real version instead of stale data.
- Mutation CI threads are capped so the baseline no longer dies on the
  runner's thread limit.
- The Trivy walk skips Windows delete-pending files and directories (names
  starting with `~`), so the security gate no longer crashes mid-scan on
  NTFS.

## Up next: 0.1.16 (roadmap, not yet started)

- `status` will surface previously-blocked installs and why they were
  blocked, with a drillable view into the decision (finding details).
- A fast `uninstall|prune [harness]` verb to locate and remove a harness and
  its installed version on disk.

## [0.1.14] - 2026-08-12

- TUI clean frame: right-aligned one-row status (active harness, CWD,
  readiness) on the banner line; a `[>_]::[tj:0.1.14]::[harness:<name>]`
  context indicator that carries the version and agent (plus a `::[debug]`
  slot); home no longer dumps the tool list.
- Live install/update beats rewrite in place: `security scan (trivy)`/`
  package check` lines collapse to `: passed` / `: clean`, installs show a
  progress line, and every lifecycle ends in a green verdict card with
  timing -- including honest `binary not on PATH` warnings.
- A passed gate scan is memoized for the session, so `install` +
  immediately-after `run` performs exactly one scan (invalidated on
  `gate enable/disable`); the verdict also persists the binary-on-PATH
  check across processes.
- Unknown (curl-pipe) installers now install with an interactive intent
  prompt in the TUI instead of failing closed, with an explicit
  "cannot be pre-scanned" advisory; headless mode stays fail-closed.
- Session bracket: `── run <agent> ──` opens around a launch and exits with
  a recap (elapsed time, exit status) or the error, before the prompt
  redraws. Ctrl+C at idle redraws the prompt without a stray `^C`;
  a stuck gate scanner is hard-killed so the terminal always returns.
- `/debug on|off` toggles the narrated raw view, `help` documents the
  switcher in-terminal, and the prompt honors an empty response by staying
  put.
- Acceptance oracle: a pty harness with a tiny ANSI screen model now asserts
  six end-to-end scenarios -- badge layout, idle Ctrl+C, clean
  install+adopt, single-scan memoization, scanner interruption, and debug
  toggle -- while unit tests cover the remainder; 511 tests total.
- Demo pipeline: `scripts/demo/tui.tape` re-records `docs/demo-tui.gif`
  (animated, README primary) and `scripts/demo/capture_frame.sh` +
  `render_frame.go` produce the registry still `docs/demo-tui.png` with the
  stock Windows Terminal (Campbell) palette; both reflect the 0.1.14 frame.

## [0.1.13] - 2026-08-06

- Interactive switcher, instant boot, and live readiness: `terminal-jarvis
  tui` (or bare `tj` on a terminal) opens a chat-style harness switcher where
  names and numbers switch agents, `home`/`clear` reset the frame, `status`
  shows a two-line fleet dashboard, and Ctrl+C aimed at a running agent never
  kills the session. Full command tables and the demo are in `docs/`.

- Brings back the interactive TUI as a small, line-based harness switcher:
  `terminal-jarvis tui` (or bare `tj` on a terminal) opens a clean welcome --
  banner, active harness, readiness, no tool dump -- over a `[>_]` prompt
  whose dimmed `Waiting for input...` hint sits below the line and disappears
  the moment a command commits. Slash commands parse with the exact headless
  grammar (`/list`, `/status`, `/use`, `/plan`, `/install`, ...), bare text
  runs the active harness headless, and a bare number selects a tool after
  `/list` shows it. All commands share the headless intent, dangerous, and
  interactive guards, and the terminal-control sequences come from a new
  std-only `tui::term` layer instead of an external crate.
- Status and diagnostics report live installed harness versions from bounded
  read-only probes, and empty platform claims count as unrestricted in
  readiness the same way they do in the execution guard.
- Elevates the harness catalog out of the fail-closed checkpoint: determined
  documented commands become expected claims, the six locally installed
  harnesses carry verified version probes with disposable-real evidence,
  `--help` fallback probes stay stubs, curl-pipe installers stay unknown, and
  every yolo row is disabled. Freshness evidence is re-stamped to the catalog
  revision date.
- Treats an empty platform claim as unrestricted, so package-manager-driven
  capabilities stop being rejected on every platform while explicit claims
  are still enforced.
- Identifies source-tree builds as the `source` channel (including coverage
  target dirs), reports update.route as cargo, lists shadowing PATH binaries,
  and marks state.cache not-applicable outside the npm launcher.
- Renders tables legibly: proportional column floors, separator-aware
  wrapping for paths and keys, wrapped headers, and compact support summaries
  in `list`.

## [0.1.13] - 2026-08-06 (continued)

- Replaces broad harness claims with a generated 225-row support matrix whose
  support state, evidence, platform, freshness, and side effects come directly
  from the packaged catalog; no first-class harness is promoted without current
  disposable-real evidence.
- Makes `check` the sole diagnostic surface, adds canonical `self-update` intent
  and PTY confirmation behavior, and withholds executable update commands for
  guarded capability rows.
- Hardens the npm native cache with target, architecture, archive, binary,
  catalog, gate, checksum, and source identity plus atomic staged recovery.
- Adds exact-ref development/staged parity, all-descriptor pre-spawn guard,
  redaction, stream/signal, lifecycle, corruption, and recovery evidence.
- Adds a read-only, nonpublishing five-native-target candidate workflow and a
  deterministic offline simulated evaluation kit; publication remains a
  separate explicit operator decision.

## [0.1.12] - 2026-07-09

- Restores non-blocking global npm upgrades when an older Cargo or manual
  `terminal-jarvis` appears first on `PATH`. The install completes and emits
  actionable shadowing guidance instead of leaving the new package uninstalled.
- Adds direct native executable assets for every supported platform. Windows
  also receives a ZIP bundle, and the npm launcher uses it with PowerShell
  extraction and a Windows-native cache location.
- Adds an opt-in Trivy filesystem gate. Enable it with
  `terminal-jarvis gate enable trivy` to scan the current workspace for high
  and critical vulnerabilities, secrets, and misconfigurations before a
  harness command executes; it is disabled by default and never installs Trivy.
- Adds `terminal-jarvis --update --dry-run` for safe cross-platform verification
  of the package-manager update route.
- Adds a feature-gated, noninteractive dashboard preview behind
  `TERMINAL_JARVIS_EXPERIMENTAL_UI=1` while keeping the default CLI headless.
- Adds a release-time core-command matrix to exercise every public command
  surface on each host-native package build without launching coding agents.

## [0.1.11] - 2026-07-09

- Adds real multi-platform release packaging for Linux x64, Linux ARM64,
  macOS Intel, macOS ARM64, and Windows x64 GitHub Release assets.
- Adds native Windows npm launcher support through the `win32-x64` release
  asset and validates cached Windows PE binaries.
- Makes global npm install fail when an older `terminal-jarvis` earlier on
  `PATH` would keep `terminal-jarvis@latest` from being the command users run.
- Lowers the npm wrapper engine requirement to Node `>=18.17`, matching the
  runtime surface used by the wrapper.

## [0.1.10] - 2026-07-08

- Fixes `-v version` to delegate to the `version` subcommand instead of
  erroring, so `terminal-jarvis -v version` behaves consistently with
  `terminal-jarvis version -v`.
- Feature: `--version` now reports the distribution channel as a suffix,
  e.g. `terminal-jarvis 0.1.10 (npm)`, `(source)`, or `(homebrew)`. The
  channel is derived from `TERMINAL_JARVIS_DISTRIBUTION`,
  `TERMINAL_JARVIS_WRAPPER`, or the resolved binary path; when unset the
  plain `terminal-jarvis <version>` line is printed.
- Feature: `--update` performs a self-update based on the distribution.
  npm/wrapped installs re-run `npm install -g terminal-jarvis@latest`,
  Homebrew installs run `brew upgrade terminal-jarvis`, and source/env
  installs run `cargo install terminal-jarvis`. The update runs before the
  harness catalog loads so it works even with a missing/broken catalog.
- Formalizes the headless invocation contract: every harness defines
  `headless/index.toml` with a command and args; `run <harness> <prompt>`
  routes to headless mode when prompt words don't match a reserved
  capability. Three headless patterns are recognized (direct exec,
  `--help` stub, interactive-only). Guidelines documented in
  `docs/harness-capability-contract.md`.
- Fix: failing harness commands now report the harness name, capability, exit
  code, and stderr so operators can diagnose broken `run` invocations directly
  from the error output.

## [0.1.9] - 2026-07-07

- Fixes `hlp()` helper to scan all arguments after the subcommand so `plan yolo --help`,
  `security status --help`, `show opencode --help`, etc. route to help text. The `run`
  subcommand still only checks position 1 so `run codex --help` forwards `--help` to
  the harness as intended.
- Fixes global `-v`/`--version`/`--info` to reject an unexpected subcommand after the
  flag instead of silently discarding it: `terminal-jarvis -v version` and
  `terminal-jarvis --info show opencode` now produce a clear error.
- Fixes `npm postinstall` to exit 0 when a stale cargo binary shadows the npm shim on
  PATH, so `npm install -g terminal-jarvis` no longer fails. The shadow warning is
  still printed to stderr with actionable guidance.
- Updates tests for all three bugfixes.

## [0.1.8] - 2026-07-07

- Fixes `--help`/`-h` parsing on 12 of 14 subcommands so help text is reachable
  on every command that supports it.
- Fixes `version -v --verbose` and similar multi-flag combinations so both flags
  are accepted instead of rejecting valid combinations.
- Fixes `security <unrecognized>` so an unknown harness name produces a usage
  error instead of being silently treated as a harness.
- Fixes session loading so a garbage (non-empty unparseable) `session.toml` emits
  a warning instead of being silently swallowed.

## [0.1.7] - 2026-07-07

- Bumps the release-candidate version to 0.1.7 in `Cargo.toml` and the npm
  package so `version` and every `v{VERSION}` notice report the correct release
  line; previously the `release/0.1.7` candidate still identified as 0.1.6,
  which would publish the RC under the wrong version.
- Fixes `run` so a free-form prompt whose first word is a capability (for example
  `run update my database` or `run yolo clean tmp`) is sent to the harness as a
  headless prompt instead of silently executing the side-effecting or dangerous
  capability. Single-word `run <capability>` and `run <harness> <capability>`
  are unchanged, and `run headless <prompt>` still works as documented.
- Fixes `auth set <harness>` so it no longer implies a mutating action: it now
  states explicitly that terminal-jarvis does not persist credentials and that
  nothing was stored. `auth help <harness>` is unchanged.
- Makes `-v` consistent: top-level `terminal-jarvis -v` and
  `terminal-jarvis version -v` both print the plain version. Verbose provenance
  stays on `--verbose`/`--info` (and `version --verbose`), and these global
  flags are now documented in `help`.
- Improves `cache status` so it explains the cache is wrapper-managed and how to
  enable it when run outside the npm launcher, instead of a bare `unavailable`.
- Fixes the active-harness home to a global config location
  (`$XDG_CONFIG_HOME/terminal-jarvis`, else `~/.config/terminal-jarvis`) instead
  of a CWD-relative `.terminal-jarvis`. `use`/`current`/`plan` (no harness) now
  stay consistent across directories and terminals; `TERMINAL_JARVIS_HOME` still
  overrides for per-project isolation. `config show` now prints the absolute
  home path so state location is never ambiguous.
- Replaces hardcoded `v0.1.2` strings in `auth`/`config`/`update` messages with
  the package version, so compatibility notices never read stale again.
- Differentiates `check` from `security status`: `check` stays a terse per-harness
  binary/env table, while `security` and `security status` now append a `status:
  X/Y harnesses ready` summary. Previously `check`, `security`, and `security status`
  printed identical output, hiding that `security` reports overall readiness.

## [0.1.6] - 2026-06-30

- Hardens npm distribution as a launcher package with a real executable wrapper
  and shipped `bin/README.txt` guidance instead of relying on local behavior.
- Anchors crates.io package contents to the source, harness catalog, tests,
  user-facing docs, changelog, README, lockfile, and license.
- Keeps crates.io README rendering while excluding the large promo image from
  the crate payload.
- Aligns Homebrew tap generation and maintainer guidance with platform-specific
  GitHub Release archives and checksums.

## [0.1.5] - 2026-06-28

- Adds a release preflight gate for tag, Cargo, npm, and main-tip alignment.
- Makes CD release metadata failures explain the mismatch before packaging or
  publishing starts.
- Bumps the release candidate metadata to 0.1.5.
- Keeps the 0.1.5 UX polish release notes intact for the recovered release.

## [0.1.4] - 2026-06-27

- Adds missing CLI tests to kill surviving mutation-test mutants.
- Adds `mutants.toml` to exclude legacy compat wrappers from mutation scan.
- Restores README badges and promo image from v0.0.x header.
- Fixes CI mutation gate to pass --config mutants.toml.
- Fixes file-length and formatting issues found by verify.sh.
- Commits promo image under docs/ for stable relative-path reference.

## [0.1.3] - 2026-06-27

- Removes the embedded `terminal-jarvis-bin` payload from npm release staging.
- Makes the npm wrapper resolve prebuilt Terminal Jarvis binaries from GitHub
  Releases with checksum verification instead of shipping a native binary in
  the npm package.
- Adds distribution payload checks so npm staging fails if it includes the old
  embedded binary or known harness executables.
- Adds `--version`, `-v`, `--info`, and `version --verbose` provenance output.
- Replaces missing catalog `os error 2` output with catalog-path guidance.

## [0.1.2] - 2026-06-27

- Restores compatible tool-manager command forms on the v0.1 catalog CLI:
  direct harness invocation, `run <harness>`, free-form headless prompts,
  `install`, `update`, `info`, `auth`, `config`, `cache`, and `security`.
- Expands help and capability errors so users can discover the catalog model.
- Keeps npm `latest`, `stable`, and `beta` channels synchronized during tag CD.

## [0.1.1] - 2026-06-26

- Publishes the npm package with the repository root README.
- Keeps the tag-driven release workflow on patch increments for release and
  packaging repairs.
- Restores the npm release recovery workflow to the current package layout.

## [0.1.0] - 2026-06-26

- Starts the breaking minor revision around a data-driven harness catalog.
- Prunes the pre-rewrite implementation from the PR to keep review focused on
  the v0.1 root.
- Removes the Go ADK from the new root architecture.
- Adds explicit Rust contracts for harnesses, commands, and capabilities.
- Promotes the initial 25-tool catalog into the new harness descriptor shape.
- Adds harness-level auth environment modes for setup guidance.
- Adds a single verification script for formatting, linting, tests, catalog
  shape, CLI smoke checks, security checks, and optional coverage/mutation gates.
- Adds minimal npm and Homebrew source-build surfaces for the new CLI.
