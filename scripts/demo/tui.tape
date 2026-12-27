Output docs/demo-tui.gif
Set FontSize 14
Set Width 1180
Set Height 680
Set Padding 20
Set Shell bash

# Terminal Jarvis interactive demo -- full-width centered Command Center.
# Prerequisite: cargo build --release. From the repository root:
#   vhs scripts/demo/tui.tape
# Hermetic: a throwaway session home, so the story always starts from
# "no active harness" whatever the recording machine's own state is.
#
# Kept in step with scripts/demo/drive.py.

Hide
Type "export TERMINAL_JARVIS_HOME=$(mktemp -d)"
Enter
Sleep 0.3s
Type "./target/release/terminal-jarvis tui"
Enter
Show

# 1. prism-bloom boot animation -> Command Center Home
Sleep 2.3s

# 2. interactive Fleet Picker: arrow browse, live fuzzy filter, Enter switch
Type "list"
Enter
Sleep 1.2s
Down
Sleep 0.45s
Down
Sleep 0.55s
Type "codex"
Sleep 0.6s
Down
Sleep 0.8s
Enter
Sleep 1.8s

# 3. Fleet Readiness dashboard (also the static registry PNG frame)
Type "status"
Enter
Sleep 2.6s

# 4. centered harness detail card
Type "show codex"
Enter
Sleep 2.0s

# 5. centered capability plan preview
Type "plan codex headless"
Enter
Sleep 2.0s

# 6. Command Palette (^O): navigate, fuzzy filter, launch Settings & Labs
Ctrl+O
Sleep 1.1s
Down
Sleep 0.45s
Down
Sleep 0.55s
Type "settings"
Sleep 0.9s
Enter
Sleep 1.4s

# 7. Settings & Labs: browse flags, cycle live theme (default -> ember), close
Down
Sleep 0.55s
Type "t"
Sleep 1.2s
Escape
Sleep 0.5s

# 8. safety spine: unopted dangerous run is refused cleanly in-frame
Type "run codex -- --version"
Enter
Sleep 2.2s

# 9. 2-column command reference + vim NORMAL-mode scroll
Type "help"
Enter
Sleep 1.6s
Escape
Sleep 0.7s
Type "j"
Sleep 0.45s
Type "j"
Sleep 0.45s
Type "k"
Sleep 0.45s
Type "i"
Sleep 0.5s

# 10. settle cleanly on Command Center Home
Type "home"
Enter
Sleep 2.6s
