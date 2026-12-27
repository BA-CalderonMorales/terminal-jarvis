#!/usr/bin/env bash
# Record the README demo on a real Omarchy desktop over a pty (drive.py).
# usage: record-omarchy.sh <monitor> [workspace-to-restore] [demo-workspace]
# Prints crop/trim for docs/demo.md; refuses window dispatchers unless focused.
set -uo pipefail

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
repo=$(CDPATH= cd -- "$here/../.." && pwd)
out=${TJ_DEMO_OUT:-$(mktemp -d)}
mon=${1:?monitor name, e.g. DP-13}; restore_ws=${2:-22}; demo_ws=${3:-25}
win_w=1320; win_h=760; win_x=300; win_y=145; margin=150
font="JetBrainsMono Nerd Font:size=14"
class=tj-demo; go=$out/go; done=$out/done; boot_ts=$out/boot_ts; size_out=$out/size.txt

die() { echo "record-omarchy: $*" >&2; exit 1; }
# never leave a recording running if a step fails mid-demo
trap 'omarchy screenrecord --stop-recording >/dev/null 2>&1 || true' EXIT
d() { [ "$(hyprctl dispatch "$1" 2>&1)" = ok ] || echo "  (dispatch failed: $1)"; }
active() { hyprctl activewindow -j | jq -r '.class // "none"'; }
demo() { hyprctl clients -j | jq -r ".[] | select(.class == \"$class\")"; }
guarded() {
  [ "$(active)" = "$class" ] || die "active window is $(active), not $class; refusing: $1"
  d "$1"
}

rm -f "$go" "$done" "$boot_ts" "$size_out"
export TJ_DEMO_GO="$go" TJ_DEMO_DONE="$done" TJ_DEMO_BOOT="$boot_ts" TJ_DEMO_SIZE="$size_out"

# no toast lands mid-recording
dnd_was=$(omarchy toggle enabled notification-silencing >/dev/null 2>&1 && echo on || echo off)
omarchy toggle notification silencing on >/dev/null 2>&1

# focus the demo monitor on an empty workspace
read -r user_mon mon_x mon_y <<<"$(hyprctl monitors -j |
  jq -r --arg m "$mon" '[.[] | select(.focused) | .name] + ([.[] | select(.name == $m) | .x, .y]) | @tsv')"
d "hl.dsp.focus({ monitor = \"$mon\" })"; d "hl.dsp.focus({ workspace = \"$demo_ws\" })"
sleep 1.2

# launch the window; the driver waits for the go file before starting the tui
setsid -f foot -a "$class" --font "$font" --window-size-pixels="${win_w}x${win_h}" -- \
  python3 "$here/drive.py" "$repo" "$repo/target/release/terminal-jarvis" >/dev/null 2>&1
for _ in $(seq 1 80); do [ -n "$(demo)" ] && break; sleep 0.1; done
[ -n "$(demo)" ] || die "demo window never appeared"
sleep 1.5

# place it; a stray click can fullscreen it, which refuses resize and move
guarded 'hl.dsp.window.fullscreen({ mode = "fullscreen", action = "unset" })'
guarded 'hl.dsp.window.fullscreen({ mode = "maximized", action = "unset" })'; sleep 0.3
guarded 'hl.dsp.window.float({ action = "on" })'; sleep 0.5
guarded "hl.dsp.window.resize({ x = $win_w, y = $win_h })"; sleep 0.5
# coordinates are GLOBAL: offset by the monitor origin, or the window lands on
# whichever monitor owns those pixels
guarded "hl.dsp.window.move({ x = $((mon_x + win_x)), y = $((mon_y + win_y)) })"
sleep 0.6
size=$(demo | jq -r '"\(.size[0])x\(.size[1])"')
[ "$size" = "${win_w}x${win_h}" ] || die "window is $size, expected ${win_w}x${win_h}"
# park mouse cursor in the far bottom-right corner of the monitor, outside crop
d "hl.dsp.cursor.move({ x = $((mon_x + 1915)), y = $((mon_y + 1075)) })"

# screenrecord captures the focused monitor, so re-focus it and check
d "hl.dsp.focus({ monitor = \"$mon\" })"; d "hl.dsp.focus({ workspace = \"$demo_ws\" })"
sleep 0.6
focused=$(hyprctl monitors -j | jq -r '.[] | select(.focused) | .name')
[ "$focused" = "$mon" ] || die "focused monitor is $focused, not $mon"
omarchy screenrecord --fullscreen
for _ in $(seq 1 30); do pgrep -f "^gpu-screen-recorder" >/dev/null && break; sleep 0.1; done
pgrep -f "^gpu-screen-recorder" >/dev/null || die "recording did not start"
t_start=$(date +%s.%N)
sleep 1.5

flow=$(python3 "$here/drive.py" --timing | awk '{print $2}')
touch "$go"
for _ in $(seq 1 240); do [ -f "$done" ] && break; sleep 0.5; done
[ -f "$done" ] || die "the driver never finished"
sleep 0.8
omarchy screenrecord --stop-recording | tee "$out/recording.txt"

t_boot=$(cat "$boot_ts")
python3 -c "import sys; s,b,f=(float(v) for v in sys.argv[1:4]); ss=max(0.0, b-s+0.02); print(f'SS {ss:.2f}\nT {f+0.4:.2f}')" \
  "$t_start" "$t_boot" "$flow" | tee "$out/trim.txt"
echo "crop: $((win_w + 2 * margin)):$((win_y + win_h + 125)):$((win_x - margin)):0"
[ -f "$size_out" ] && echo "grid: $(cat "$size_out")"
echo "out: $out"

# close the window and restore the desktop
kill "$(demo | jq -r '.pid' | head -1)" 2>/dev/null || true
sleep 0.8
d "hl.dsp.focus({ monitor = \"$mon\" })"; d "hl.dsp.focus({ workspace = \"$restore_ws\" })"
d "hl.dsp.focus({ monitor = \"$user_mon\" })"
[ "$dnd_was" = off ] && omarchy toggle notification silencing off >/dev/null 2>&1
echo "restored: ws $restore_ws on $mon, focus $user_mon"
