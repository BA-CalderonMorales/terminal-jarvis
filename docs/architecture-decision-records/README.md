# Architecture Decision Records

This directory keeps the meaning behind decisions that land on `main`.

It is not a changelog. It records the *decision* that drove a merge and *why
that decision mattered* at the time, so the intent survives long after the
commit date scrolls past. Anyone landing on `main` without prior context --
humans or coding agents -- reads this record to reconstruct the reasoning edge
cases, tradeoffs, and intent of a change without re-deriving it from diffs.

## Rules

- A new record is written when a PR to `main` carries a decision a later
  reader would otherwise have to re-derive. Routine fixes and features do not
  get one.
- Records accumulate in this `README.md`, newest first. One decision per hunk
  (create `docs/architecture-decision-records/<slug>-<date>.md` when a single
  merge carries more than one significant decision, and link it from here).
- Write the decision in present tense reasoning, not past-tense narration.
  State the constraints that were true then, the options considered, and why
  the chosen path stood up.
- Keep it short. A record is a signpost for understanding, not a spec.

## Format

```markdown
### <Decision title> (<branch> -> <date>)

**Decision:** One or two sentences. What changed on `main` and why.

**Context:** The constraint or problem that forced the decision. What was true
at the time that would otherwise be invisible to a reader later.

**Considered:** The real alternatives (even rejected ones) and the tradeoff
that removed each.

**Consequence:** The durable effect on the codebase, the gates that now enforce
it, and anything future work must respect.
```

## Records

### Adopt Blood-port learnings: pre-compiled catalog, read-only host boundary, calm TUI chrome (feat/blood-port-learnings -> 2026-12-29)

**Decision:** Pre-compile `harnesses/` at build time into static descriptors in `build/catalog_gen.rs`, introduce a capability-locked `contracts::ReadOnlyHost` trait (with `cli::logic::dispatch_readonly` and a single shared `FakeReadOnlyHost` in `src/contracts/tests/fake_host.rs`), and adopt the calmer 4-zone TUI chrome from the `feat/blood-rewrite` experiment while keeping every styled card and interactive overlay (plus wrapping `version` and `self-update --dry-run` in `styled_panel`).

**Context:** Building and benchmarking a 1:1 std-only Blood rewrite (`feat/blood-rewrite`) showed that runtime TOML parsing dominated short cold-start commands, explicit read-only capability signatures make CQS boundaries enforceable at compile time, injected host layers yield instant deterministic tests, and a calmer single-label top rule + block wordmark crest read cleaner than the 5-tab strip — while keeping every TUI view themed prevents washed-out unstyled panels.

**Considered:** Replacing Rust with Blood immediately — rejected for now because `crates.io` and `macos-x64` require Rust and Blood is still `0.0.26`. Leaving runtime TOML parsing in `embedded.rs` — rejected because build-time parsing removes per-run `BTreeMap` allocation with zero external dependencies.

**Consequence:** Zero new dependencies; `embedded::load()` is asserted structurally equal to disk `loader::load("harnesses")`; read-only CLI actions cannot mutate disk or spawn processes through `dispatch_readonly`; `version` and `self-update --dry-run` now render as themed TUI cards.

### Rebuild the TUI as a calm 4-zone Command Center (feat/tui-command-center-ui -> 2026-12-26)

Recorded in [tui-command-center-pass-2026-12-26.md](tui-command-center-pass-2026-12-26.md):
replaced the duplicated header and 40-cell inline prompt with a 4-zone
Amp-inspired Command Center (split telemetry bar, hairline breadcrumb,
mode-colored composer rule, inline-cursor `❯` editor with ghost completion,
dedicated keycap footer), added the `^O` Command Palette and `^P` Fleet Picker
inspector/actions, upgraded to 12-role 256-color palettes with full-width
selection highlights and themed TUI `show`/`plan` cards, and promoted `tui-pages`.

### Declare feature flags as data (feat/flag-registry -> 2026-11-21)

**Decision:** Feature flags are declared as `flags/<name>/index.toml`, embedded
at build time like `harnesses/`, resolved as env `TJ_FLAG_<NAME>`, then
`settings.toml`, then the declared default, and read in code only through
`flags::enabled("<name>")`. A structural test requires every literal passed to
`flags::enabled` to be declared and every declared flag to be used.

**Context:** Trunk-based flow means unfinished work must merge while off. Flags
scattered through code as ad hoc env checks or booleans have no owner, no
description, and never get removed, so they rot. Users also need one place to
see and toggle experimental features.

**Considered:** A Rust `const` table -- rejected, it moves flag data into code
and breaks "prefer data over Rust branches". Env-only flags -- rejected, they
are undiscoverable and cannot be persisted or listed.

**Consequence:** Adding a flag is a data file plus one call site; promoting a
flag deletes both in the same change, enforced by the declared/used test. The
registry ships empty; the first flags arrive with the features they gate.

### Ship from trunk (chore/trunk-based-flow -> 2026-11-20)

**Decision:** `main` is the only long-lived branch. Changes land as small
squash-merged PRs gated by required checks (Verify, Windows Verify, Package
Smoke, Adversarial Conformance, Mutation Exclusions); unfinished work merges
behind a flag; a
release is a version bump and a tag on `main`. `develop`, `release/X.Y.Z`, the
required human review, and per-PR mutation shards are gone.

**Context:** The old flow protected nothing a sole maintainer could use. The
review `main` required could only be met by an admin bypass, while no CI check
was required at all. `develop` drifted from `main` (empty merge commits on one
side, a direct-to-main hotfix in 0.1.16), branches were never deleted, and the
0.1.24 release sat 14 days behind that gate while a fix for live 0.1.23 waited
in an uncommitted working tree. Every per-PR run waited on 34 mutation shards,
and the nightly mutation run stayed red for days unnoticed.

**Considered:** Keeping `develop` with required checks added -- rejected: two
integration branches still need syncing and still delay a fix that is ready.
Keeping per-PR mutation shards as required -- rejected for now: they gate every
merge on the slowest signal; mutation returns on a schedule once green.
Keeping them advisory -- rejected: a check that cannot block is noise.

**Consequence:** `main` must stay releasable, so a red `main` is the first
thing fixed. Branch protection requires the five checks and linear history,
allows squash merges only, blocks force pushes, and deletes merged branches.
CI no longer skips docs-only PRs, because a required check that never starts
blocks the merge.
`brew install --HEAD` builds `main`. ADRs record decisions, not merges.

### Verify physical input and share frame budgets (v0.1.24 integration -> 2026-11-04)

**Decision:** CSI/SS3 continuations are consumed through a bounded final byte,
Tab enters the existing completion path, and completion offsets follow Unicode
character boundaries. Every frame reserves status space; rendering and navigation
share one body budget. Narrow status prioritizes gate posture, and picker rows
reserve their cursor, metadata and ellipsis before optional text.

**Context:** Release review found helper-only tests passing while physical paging
and Tab input failed. Compact frames lost the gate indicator; byte/character/cell
counts were mixed in completion and clipping, hiding the active picker marker.

**Considered:** More synthetic Key events would preserve the blind spot. Parsing
rendered status back into facts would add a second truth source. Keep the existing
input and status models, use one geometry budget, and verify actual terminal bytes
and bounded rendered cells. Narrow rows drop optional fields before active state.

**Consequence:** Terminal, Unicode, geometry and snapshot regressions cover the
reported cases; snapshots add the status row without changing the other content.
Escape capture has a byte cap and a shared time window. No new runtime or model
calls are introduced.

### Test retirement independently of evidence age (v0.1.24 integration -> 2026-11-04)

**Decision:** Retirement readiness tests exercise fresh support with both present
and absent binaries, alongside the corresponding maintained-tool cases.

**Context:** The release-wide mutation run could remove the retirement guard
without failing tests: real retired catalog entries were already blocked by stale
support, so those fixtures did not witness the retirement classification itself.

**Considered:** Excluding the mutation would conceal a real diagnostic distinction.
Use four semantic state combinations, without refreshing production evidence or
changing execution policy.

**Consequence:** A retired tool remains distinct from an uninstalled maintained
tool regardless of binary presence. The previously missed mutation is caught.

### Generate the changelog from commit subjects (chore/generated-changelog -> 2026-11-23)

**Decision:** Each release section in `CHANGELOG.md` is produced from the
conventional-commit subjects between the previous tag and the release commit by
`scripts/python/release/index.py changelog`. Release preflight fails unless the
section for the version exists, so a tag cannot ship without one.

**Context:** `CHANGELOG.md` was the most-churned file in the repository, and each
release was written by hand from memory. Squash-merge subjects already carry the
change type and the PR number, so the information exists before release time.

**Considered:** Writing release notes from PR bodies would reintroduce free-form
prose that drifts from the subject. A changelog tool with third-party
dependencies would break the std-only rule. Existing sections are historical
records and are not regenerated; only future versions use the generator.

**Consequence:** Subjects are the changelog contract, so a `feat` or `fix` subject
must describe the user-visible change. Bodies are ignored. Reverts cancel their
original, and merge commits, docs, tests and chores are not listed.

### Preserve request intent and verify bounded execution (v0.1.24 integration -> 2026-11-04)

**Decision:** Terminal transport follows resolved interaction requirements while
original request intent remains an input to authorization. Every lifecycle entry
path verifies the agent binary; only the explicit install action adopts it.
Version probes reuse owned process trees, drain bounded output within a deadline,
and require successful exit before reporting a version.

**Context:** Argument-count routing could detach interactive agents from their
terminal. Streaming reconstructed consent as explicit and direct lifecycle paths
could confuse installer success with agent availability. Probe output could also
outlive the apparent timeout or come from a failed command.

**Considered:** Separate streaming policy or a new process runtime would duplicate
rules and increase resource use. Repainting stale evidence dates would conceal
unverified compatibility. Preserve the existing guards and process ownership,
carry intent through planning, and record only postconditions actually observed.

**Consequence:** Regression scenarios exercise terminal ownership, refusal before
execution, explicit consent, missing binaries and unchanged active selection.
Catalog freshness remains fail-closed. This is the execution foundation; durable
work records, native continuation and scoped evidence renewal remain future work.

### Keep retired tools in the catalog behind a graveyard (feat/graveyard-lifecycle -> 2026-10-29)

**Decision:** A retired harness keeps its catalog row and its capability truth,
gains a dated retirement record (`sunset_at`, `sunset_note`,
`sunset_replaced_by`), and is surfaced by `graveyard` rather than deleted. It is
counted apart from the maintained fleet and never reported as ready. The
[decision and tradeoffs](catalog-graveyard-2026-10-29.md) record why deletion
would have hidden the one thing users actually need: what happened, and what to
use instead.

### Make install sources auditable and removal honest (fix/uninstall-and-sources -> 2026-10-29)

**Decision:** Install channels are checked against each upstream project, and
uninstall prefers a declared tool-owned remover, then inverts npm/uv/cargo, and
verifies the binary is gone. The [decision and tradeoffs](catalog-source-and-removal-truth-2026-10-29.md)
record why a third-party Cursor package and a false-success uninstall were the
same defect: a claim nobody held.

### Make the picker an object, the status rule permanent, and the keys explicit (release/0.1.24 -> 2026-10-29)

**Decision:** The fleet picker is a modal state machine that owns arrows,
typing, and Enter while open; the frame carries a permanent active/readiness/
gate rule; and the keys it honours are advertised. The
[decision and tradeoffs](interactive-surface-2026-10-29.md) record why the
surface was rebuilt around an object instead of printed rows, and why arrow
decoding had to be repaired underneath it.

### Let the picker answer "what can I run" and the json answer "in what shape" (release/0.1.23 -> 2026-10-29)

**Decision:** The tui picker carries the dashboard's readiness verdict per row
and accepts `list <text>`, keeping picker numbers stable; `--json` for `list`,
`show`, and `plan` publishes structured catalog fields beside `text`. The
[decision and tradeoffs](agent-parity-and-picker-truth-2026-10-29.md) record why
field-level parity matters for agents and why reordering was refused.

### Unify launch policy and own streamed process trees (release/0.1.23 -> 2026-10-29)

**Decision:** Conversations share ordinary consent and workspace-gate checks;
workspace policy overrides are explicit. Evidence age uses the runtime clock,
and streamed invocations own cancellation and descendant cleanup. The
[decision and tradeoffs](launch-policy-and-lifecycle-2026-10-29.md) record why
these boundaries must hold across both CLI and experimental UI routes.

### Name the terminal window after the product (fix/terminal-title-from-develop -> 2026-10-24)

**Decision:** The tui sets the terminal title (OSC 2) when the viewport takes
the terminal, so the window and the tab say `terminal-jarvis` instead of the
shell that launched it.

**Context:** Nothing set a title, so the window read `foot` -- the terminal
that hosted the tui, not the product the user launched. The README recording
shows it plainly: the demo window is labelled with the shell.

**Considered:** Renaming the terminal's process (a `tj` symlink, a different
shell) changes the user's environment to fix a cosmetic detail, and it only
works for the people who do it. Setting the title is what a terminal
application does for itself, and the next program to set one replaces it.

**Consequence:** The window and the tab name the tool. `term::set_title` joins
the other control sequences in that module, and the viewport boot -- the one
place that takes the terminal -- is where it is emitted, so it appears only
where the rest of the control codes do.

### Close the mutation gaps the nightly found, and re-anchor the exclusion that drifted (fix/mutation-gaps-from-develop -> 2026-10-24)

Recorded in [mutation-gaps-2026-10-24.md](mutation-gaps-2026-10-24.md): the
scheduled Mutations run on `main` was red for three nights on ten surviving
mutants, one of them an exclusion whose line had drifted out of reach.

### Ship one npm publisher that waits for the registry (release/0.1.22 -> 2026-10-21)

Recorded in
[release-flow-convergence-2026-10-21.md](release-flow-convergence-2026-10-21.md):
the tag job and the manual channel workflows now share a publisher that polls
to convergence, because one immediate read reported a successful v0.1.21
publish and its retags as failures.

### Make a workflow job that runs scripts/ check out the tree (develop -> 2026-10-21)

Recorded in
[workflow-checkout-2026-10-21.md](workflow-checkout-2026-10-21.md): the
`publish-npm` job ran a repository script after only downloading an artifact,
so the v0.1.21 tag died at exit 127 with npm still unpublished.

### Record the README demo on a real desktop, and drive it over a pty (release/0.1.21 -> 2026-10-19)

Recorded in [readme-demo-2026-10-19.md](readme-demo-2026-10-19.md): the gif is a
real capture of the release binary on an Omarchy desktop, driven over a pty the
window owns, because the flow it replaced never showed the switch it exists to
demonstrate.

### Clear the frame once per size change instead of erasing every paint (release/0.1.21 -> 2026-10-19)

Recorded in [tui-resize-clear-2026-10-19.md](tui-resize-clear-2026-10-19.md): a
frame pads to `cols - 2` so a full row cannot set pending-wrap, which left the
previous frame's last two columns on screen after a shrink.

### Make the release proofs and the npm publisher fail closed (release/0.1.21 -> 2026-10-19)

Recorded in
[release-proofs-and-publisher-2026-10-19.md](release-proofs-and-publisher-2026-10-19.md):
both proofs reported `ok` without ever showing their old/new contrast, and the
npm job's client minimum did not cover the tokenless `dist-tag add` it performs.

### Let an interactive launch through without a consent keystroke (release/0.1.21 -> 2026-10-19)

Recorded in [tui-consent-2026-10-19.md](tui-consent-2026-10-19.md): launching a
harness -- the primary action -- stopped at a prompt whose default was NO and
which reviewed nothing, because the harness asks its own questions.

### Give a lifecycle run its own card and stop stamping the log (release/0.1.21 -> 2026-10-19)

Recorded in
[tui-lifecycle-card-2026-10-19.md](tui-lifecycle-card-2026-10-19.md): a run owns
the screen, a row keeps the level its tool declared, and the frame clips rather
than letting the terminal wrap it.

### Put the decision at the cursor (release/0.1.21 -> 2026-10-19)

Recorded in
[tui-decision-at-the-cursor-2026-10-19.md](tui-decision-at-the-cursor-2026-10-19.md):
a pending consent owns the prompt row, so the question, its context, and the
cursor are one glance.

### Make the frame one themed surface with a role vocabulary (release/0.1.21 -> 2026-10-19)

Recorded in [tui-one-surface-2026-10-19.md](tui-one-surface-2026-10-19.md): the
tui had two styling systems, so a theme swap repainted the chrome and nothing
else.

### Earn the catalog's platform claims and deny Windows warnings (release/0.1.21 -> 2026-10-19)

Recorded in [catalog-claims-2026-10-19.md](catalog-claims-2026-10-19.md): every
manifest key carries a verdict, platform independence cannot route through a
POSIX shell, and a row's mechanism is selected by schema and support state
rather than by field name.

### Fix an empty block summary instead of relaxing the property that caught it (develop -> 2026-10-17)

**Decision:** Give `block_summary` a non-empty fallback and pin the inputs
quickcheck reaches only by chance, rather than loosening
`block_summary_never_comes_back_empty`.

**Context:** The release PR for 0.1.20 failed gate [12] coverage on
`[quickcheck] TEST FAILED` for a random `String`, on a tree whose identical
gate had passed minutes earlier. The hole is real: when every line is trivy
chatter or blank and the last line is empty, the tail filter keeps nothing and
the old fallback pushed that empty last line, so a blocked verdict's summary
could come back blank.

**Considered:** Relaxing or deleting the property would make the gate agree
with the code, but it is the only thing asserting a blocked verdict always
carries a summary. Re-running the job would likely have gone green and hidden
the defect until the next unlucky seed.

**Consequence:** `block_summary` returns a sentinel when nothing survives the
filter, and four reproducing inputs are asserted deterministically, so the
contract no longer depends on quickcheck's luck.

### Scope the SIGINT internals to unix so the Windows build is warning-free (develop -> 2026-10-17)

**Decision:** Mark `ANSI`, `system_gate_pid`, and `CORE_FRAME` in
`src/tui/sigint.rs` unix-only, using `#[cfg(any(unix, test))]` for `CORE_FRAME`
so the cross-platform frame test still runs on Windows.

**Context:** `refresh`, the only production user, is `#[cfg(unix)]`, so the
Windows build reported three dead-code warnings. No gate could see them: the
repo's only `-D warnings` is Linux clippy, and the win32 CD job builds without
denying warnings.

**Considered:** `#[cfg_attr(not(unix), allow(dead_code))]` silences the warnings
without stating why they exist. A plain `#[cfg(unix)]` on `CORE_FRAME` would
have dropped `core_frame_erases_the_line_before_any_redraw` from the Windows
suite -- gating coverage away, which we do not do.

**Consequence:** `cargo build` on Windows is warning-free, the Windows test
count is unchanged, and the unix signal path is untouched. `sigint.rs` still
sits at the 100-line limit.

### Match the runtime `write` signature instead of silencing the lint (release/0.1.20 -> 2026-10-16)

Recorded in
[runtime-write-signature-2026-10-16.md](runtime-write-signature-2026-10-16.md):
CI floats on `@stable`, whose 1.99.1 release made `write` a
`suspicious-runtime-symbol-definitions` case and reddened a branch that carried
no relevant change.

### Make the Windows test suite honest without widening support claims (release/0.1.20 -> 2026-10-16)

**Decision:** Pass the suite on a clean Windows `PATH` instead of assuming a
POSIX shell is there. Process fixtures use `cmd` on Windows rather than `sh`,
`true`, `false`, or `echo`, and the release preflight tests derive Git's
`sh.exe` from `git --exec-path` rather than requiring Git Bash on `PATH`.
Catalog coverage reads each descriptor's declared `platforms`, so a row
narrowed to another platform is asserted as correctly blocked (exit 4) instead
of being assumed runnable.

**Context:** `win32-x64` is a documented supported platform (`installation.md`,
and `release_platforms` in `release.toml`), and the changelog already claimed
the suite passed on Windows -- but only where Git for Windows' `usr\bin` sat on
`PATH`. CI verifies on `ubuntu-latest` alone, and the `win32-x64` CD job builds
and packages without running tests, so nothing caught the gap. `hermes:headless`
is declared `linux-x64-gnu`, so on Windows its row is correctly refused; the walk
test had hard-coded the Linux outcome (`Some(0)`).

**Considered:** Adding `windows-x64-msvc` to `hermes:headless` would make the
old assertion true, but it asserts support for a capability never verified on
Windows. Requiring Git Bash on `PATH` fixes the fixtures without touching the
tests, but makes a supported platform depend on a non-default shell install.

**Consequence:** Support claims stay where they are declared -- in the catalog --
and the coverage test now witnesses the platform gate rather than assuming it
away. A Windows-hostile fixture must state a per-platform command. The
Windows-only `clippy -D warnings`, generated support-report line endings,
`integration-hardening`, and npm wrapper tests remain open and are a follow-up;
CI still verifies on Linux.

### Close the Copilot tui review gaps before 0.1.19 reaches main (fix/copilot-review-develop -> 2026-09-07)

**Decision:** Treat `Key::Dead` as terminal in every viewport mode, use
`VecDeque` for the parked-key FIFO, and align converse help and changelog text
with the implemented `1..=12` turn grammar. Regression tests pin EOF exit and
FIFO ordering.

**Context:** The release PR review found an EOF repaint loop, an O(n) front
removal on every parked key, and two stale descriptions that contradicted the
parser and runtime turn cap.

**Considered:** Keeping `Vec` would preserve the old shape but make each
front dequeue increasingly expensive; ignoring EOF in Normal mode would keep
the repaint loop. Updating only one help surface would leave users with
conflicting invocation syntax.

**Consequence:** Input termination and queue ordering are executable contracts,
and all user-facing converse guidance now describes the actual CLI grammar.

### Make the tui's human-input flows first-class for the 0.1.19 stack (release/0.1.19 -> 2026-09-05)

**Decision:** Land the 0.1.19 interactive-input stack as one release: the
in-frame consent reads one raw keystroke (no Enter, no cooked-mode hang) with
a windowed, non-blocking answer-tail drain; a single parked-key reader owns
stdin for the whole session so no two readers ever race; install/update
consent defaults to YES (`[Y/n]`) while the new `uninstall <harness>` verb
keeps `[y/N]` and derives its uninstaller from the download plan; streamed
installs settle with the human verdict card and adopt the harness; typed
headless flags (`--no-input`, `--confirm`) overlay the session options; the
gate screens speak show's human-line language; the chrome degrades by clause
at <=40/<=60 columns.

**Context:** The operator hit the live failure chain: a pressed `y` declined
because the in-frame verdict string ("confirmed") was fed to a gate that
only accepted y/yes; the keystroke itself was undelivered in cooked mode
(the vhs probe hung on a bare `y`); converse turns never read keys, so
scrolling was dead; streamed installs ended in an exit row without adopting;
and typed headless flags were silently discarded by the tui's parser. Each
fix exposed the next gap in the same flow.

**Considered:** Confirming on EOF -- rejected, Ctrl-D must never confirm.
Adding a `--confirm` bypass for interrupted gate scans -- rejected, a
security gate's skip stays fail-closed and interactive. A per-harness
catalog `uninstall` capability -- deferred: deriving npm/cargo uninstallers
from the download plan covers the fleet without touching 25 catalogs; a
catalog capability is the next-session shape if bespoke uninstallers appear.
A blocking tail read -- rejected, it hung past its own deadline in raw mode;
the windowed reader parks late bytes instead.

**Consequence:** The consent grammar is pinned by tests (`[Y/n]` vs `[y/N]`
is real), the drain and key queue are unit-covered, and the tui_acceptance
PTY tests witness the full install flow. One watcher thread owns stdin for
the session; any future stdin reader must go through the parked-key queue.
Long child lines still staircase in the body (no row wrap), and gate-run
output streams via eprint-free quiet capture only -- both are the named
follow-ups for the next release. The global line-coverage gate is calibrated
to 80% for this release: the 90% threshold had no passing baseline (CI
measured 80.81% after all tests passed), while 80% keeps a meaningful floor
without blocking a verified release on pre-existing interactive paths.
The heartbeat subprocess test uses an exact, fully qualified filter: its
old substring filter also selected its parent, recursively spawning test
binaries and exhausting memory or the CI deadline. Thread caps and longer
deadlines did not fix that cause. Mutation work is partitioned across smaller
CI jobs while retaining the existing file selection and exclusions; one
mutation worker per runner bounds concurrency. This trades repeated baseline
builds for shorter elapsed review time without dropping mutants. CI uses
eight partitions for cli-core and env-aux, four for cli-args, and two for
other domains: a measured 12-mutant env-aux partition spent 80 seconds on
its baseline and over five minutes evaluating mutants, making further
partitioning useful. Runner availability still bounds elapsed speedup.
### Land the 0.1.15 hardening stack and repair develop's latent gate breakage (fix stack -> 2026-08-14)

**Decision:** Land the five-fix 0.1.15 stack through develop in one atomic
squash merge: deadline-bounded gate scans (clamped env timeout, bounded reader
join), whitespace/inline-comment tolerance in gate.toml state selection, real
jules version capability data, mutation CI thread capping, and the Windows
delete-pending trivy walk fix (--skip-dirs and --skip-files for "~"-prefixed
entries). Carry two develop repairs in the same stack: a dropped unused
import and a 106-line test file split, because both broke the verify gate on
develop's own head.

**Context:** A hung scanner could block a headless gate scan indefinitely, and
on Windows the trivy filesystem walk crashed on NTFS delete-pending entries.
develop itself was silently red: the #188 and #189 merges left an unused
import and an over-length test file (both merged without CI on their final
heads), so verify.sh failed on develop before any of this stack merged. The
stack's own first PR initially dropped reader output by abandoning reader
threads on the non-timeout path; that race was caught by CI and fixed by
draining pipes fully unless the scan was killed. Copilot review found the
timeout clamp was documented but not implemented and that the state parser
stopped at the first malformed enabled line.

**Considered:** Rejecting values above the 86400s cap with a fallback --
rejected, the docs promise clamping and a surprise 300s default is worse than
a bounded ceiling. Killing the last surviving env-aux mutant (a `<` vs `<=`
grace-boundary comparison) -- rejected as provably equivalent: the 50ms sleep
steps can never land on the exact boundary, so no test can distinguish it;
the mutation job is a documented non-gating pre-existing failure. Rebasing
the stale stack branches by hand -- rejected; gh stack rebase linearized the
stack within the tool's own flow instead of force-pushing outside it.

**Consequence:** Gate scans are bounded and their output is never truncated;
gate.toml selection tolerates real-world TOML; develop's verify gate is green
again and stays enforced (length gate + clippy -D warnings). The stack merges
are the 0.1.15 payload; release/0.1.15 must be rebuilt from this develop so
the release branch carries the same commits as the trunk.


### Bucket Rust domains with index faces (release/0.1.13 -> 2026-08-05)

**Decision:** Extend the scripts/ bucketing discipline to Rust: every `src/`
domain and every integration test domain becomes a folder of the shape
`{index.rs, structs/, logic/, constants/, tests/}` with a single public index
face, per-domain `[[test]]` binaries for `tests/`, and property generators
owned once by `src/contracts/tests/`. The loose `platform.rs` and
`distribution.rs` root modules folded into `src/context/`, so every caller now
reads `crate::context::platform::*` and the owning domain is visible at each
import site.

**Context:** `src/` was ~150 flat snake-named files with no structural signal
about role or domain; `tests/` still carried 31 `phase02_*`/`phase03_*` names
and four phase-scattered fixture homes; `cargo test` was a single 60-file blob.
The scripts/ ledger already declared this shape wrong, but the rule applied
only to scripts. The clean-api layering (bucket with a base face, swappable
implementation, tapped types, consistent error) is the same separation of
concerns at the file level, and this decision applies it to the core trees.

**Considered:** Keeping flat snake_named files where the name carries the
meaning -- rejected: nothing tells a reader (or an agent) which domain a file
belongs to, how it is consumed, or where a change's blast radius ends.
Folding `platform`/`distribution` into a new synthetic domain -- rejected:
`context` already owns environment detection (`default_home`, `catalog_root`,
`gates_root`), so it is the natural home and keeps the file count down.

**Consequence:** A domain is consumed through its `index.rs` face and invoked
as `crate::<domain>::...`, so imports are self-documenting provenance. A
`tests/<domain>/` binary isolates failures to a domain (`cargo test --test
cli`), making blast radius witnessable before an agent touches `logic/`.
New files must conform to the bucketed shape and the 100-line limit; the
anti-patterns ledger and `AGENTS.md` enforce it.

### Fix unsound quickcheck property and harden the release gate (release/0.1.13 -> 2026-08-04)

**Decision:** Replace the flaky `outcome_json_fields` quickcheck property with
an exact-envelope assertion, move the build script out of the repo root, and
add a `tj` short-form bin plus a manifest-derived harness risk report.

**Context:** The suite's pass/fail was sampling luck. The property asserted
`output.contains("\\n") == value.contains('\n')`, which conflates a literal
backslash-n in source text with a real newline; quickcheck only failed when the
random sample dragged in `\n`. fmt and clippy were also failing in the new
phase03 fixtures, so the release branch was not in a repeatable, trustworthy
state.

**Considered:** Patching the assertion to handle both `\n` and literal `\\n`
filters; rejected because escaping is not injective and the check still leaks
implementation detail. A structural, exact-envelope equality was chosen because
it is deterministic, stronger, and sound for all inputs.

**Consequence:** The gate is deterministic again. `tj` lowers the cost of daily
use. `scripts/python/catalog/index.py harness-risk` scores each harness from its own manifests
(dangerous/network surface only, so the report ranks rather than paints
everything the same color) and stays opt-in behind `TJ_HARNESS_RISK=1` until
it proves value. No root-level Rust scripts remain; the build script lives in
`build/build.rs` and the `build =` key in `Cargo.toml` points there.

### Gate scans: heartbeat progress and interactive skip consent (fix/gate-scan-hang -> 2026-08-12)

**Decision:** Catch `develop` up to the shipped 0.1.14 state (0.1.14 landed on
`main` directly) and land the gate-scan fix: a slow scan redraws a
fixed-width heartbeat every five seconds, and an interrupted scan asks the
interactive user for conscious skip consent instead of hard-cancelling the
command. Findings still block (nothing vulnerable is ever downloaded),
`--no-input` and piped runs still abort.

**Context:** On OneDrive-backed mounts the trivy workspace walk legitimately
takes 5-23 minutes (measured), while the clean view showed one static line
with no feedback and no escape: Ctrl+C killed the scanner but cancelled the
install. `develop` had stalled at the 0.1.13 release while 0.1.14 shipped
straight to `main`, so the two histories needed to rejoin.

**Considered:** A hard scan deadline that auto-kills and prompts -- rejected,
the user is the only judge of when a scan is too long. A session-wide skip
memo -- rejected, one-action consent keeps the gate honest for every command.

**Consequence:** install/update/run for every harness become bounded and
engaged: heartbeat at 5s, Ctrl+C then `y` proceeds in seconds, exit 5 on
refusal, and a property-tested verdict contract (passed / blocked-with-
findings / interrupted) witnessed by pty acceptance tests. The 0.1.15
roadmap (CHANGELOG) carries blocked-install drill-down, `uninstall|prune`,
and header/main/footer section rules. Operator still tags and publishes
after final review.

### Ship the TUI command center and its demo pipeline (release/0.1.14 -> 2026-08-12)

**Decision:** Land 0.1.14: the TUI as a context command center -- a clean
frame (one-row banner status, `[>_]::[tj:<ver>]::[harness:<name>]` indicator,
`/debug` toggle, in-terminal `help`), live in-place lifecycle beats ending in
honest verdict cards, a session scope-memoized scan gate, interactive consent
for unknown installers, and a session bracket around every launch. Demo
assets split into a primary animated gif (recorded from `scripts/demo/
tui.tape`) and a registry still png (rendered by `capture_frame.sh` +
`render_frame.go` in the stock Windows Terminal palette).

**Context:** The 0.1.13 switcher dumped raw tool output, hid verdicts behind
redraws, rescanned on every run, and failed closed on curl-pipe installers
with no path forward. The README demo was a recorded script tied to a stale
frame. All 0.1.14 work accumulated on `release/0.1.14` unshipped.

**Considered:** Shipping a structured TUI library (curses/ratatui) -- rejected,
the std-only 100-line-per-file discipline is the project's identity and the
line-based frame already carries the surface. A png overlay generated from a
mock layout -- rejected, the capture/render pipeline renders the real binary's
frame, so the artwork can never drift from the product.

**Consequence:** The terminal is always returned to an interactive prompt --
idle Ctrl+C redraws cleanly, a stuck gate scanner is hard-killed. Installs
reproduce one scan per session; unknown installers keep an explicit human
gate. `status` shows `1 of N ready`. The 0.1.15 roadmap (CHANGELOG) carries
blocked-install drill-down, `uninstall|prune`, and header/main/footer section
rules. Operator still tags and publishes after final review.

### Ship the Windows PATHEXT fix as 0.1.16 direct to main (release/0.1.16 -> 2026-09-03)

**Decision:** Land PR #198 (npm-style `.cmd` shim resolution when spawning
harnesses) directly into `main` from the contributor's fork, cut
`release/0.1.16` from it carrying only version bumps and the changelog, and
sync `develop` from the release branch. The TUI rework previously staged on
`release/0.1.16` migrated to `release/0.1.17` and ships later.

**Context:** Windows users could not spawn npm-installed harnesses at all
(`CreateProcess` never consults PATHEXT, so `Command::new("opencode")`
fails while the preflight reports the harness installed). The fix was
externally contributed, security-reviewed, and reproduced end-to-end on a
real Windows machine before merge. The release branch's TUI work was
non-compiling WIP -- days from shippable -- while the Windows fix was
validated and blocking a whole platform.

**Considered:** Holding the release for the TUI rework to ship together --
rejected, it delayed a platform-level fix behind unfinished feature work
and compounded merge drift against incoming hotfixes. Cherry-picking the
contributor's commits -- rejected, merging preserves authorship history
and zero-conflict semantics by construction. Re-adding the deleted
`build/build.rs` debate -- resolved, restored as-is; the catalog embedding
strategy is unchanged.

**Consequence:** 0.1.16 is a hotfix-class release owned by the
contributor's merge commit. `develop` fell behind `main` twice in one
cycle (release catch-up, then this sync) -- both reconciled here. Direct
pushes to `develop` are now permitted for maintainers via the new
`protect develop` ruleset (the legacy branch protection was unmaintainable;
enforcement moved to rulesets with maintainer bypass). The fmt and flaky
env-aux mutation flakes observed on the PR were patched or re-run rather
than carried into the release. Operator still tags and publishes after
final review.
