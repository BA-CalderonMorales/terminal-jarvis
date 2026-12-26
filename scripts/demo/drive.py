#!/usr/bin/env python3
"""Drive the tui on a pty, so a screen recording never depends on synthetic key
delivery or on which window holds focus: this process owns the child's input,
and the child's output is copied straight to the terminal foot gave us.

The sequence mirrors scripts/demo/tui.tape. The recorder places the window and
then touches TJ_DEMO_GO; only *then* is the tui started, because a tui that
boots while the window is still tiled measures the tiled geometry and composes
frames the placed window then clips. It records the exact pre-fork timestamp to
TJ_DEMO_BOOT so the recorder trims right before the prism-bloom intro animation,
and touches TJ_DEMO_DONE once the last step has settled.

`--timing` prints the flow duration the recorder needs to trim the capture.

usage: drive.py <repo> <tui-binary> | drive.py --timing
"""
import fcntl
import os
import pty
import select
import struct
import sys
import tempfile
import termios
import time

# (settle before the step, keystrokes). Mirrors scripts/demo/tui.tape beat for
# beat; keystrokes are typed at a natural pace so the command bar stays legible.
STEPS = [
    (2.3, "list\n"),                   # 1. prism-bloom boot -> Command Center -> Fleet Picker
    (1.2, "\x1b[B"),                   # 2. arrow down in Fleet Picker (Inspector updates live)
    (0.45, "\x1b[B"),
    (0.55, "codex"),                   #    fuzzy-filter live (matches code + codex)
    (0.6, "\x1b[B"),                   #    move selection to codex
    (0.8, "\r"),                       #    Enter selects codex -> active harness switches
    (1.8, "status\n"),                 # 3. Fleet Readiness dashboard (also registry still PNG)
    (2.6, "show codex\n"),             # 4. centered harness detail card
    (2.0, "plan codex headless\n"),    # 5. centered capability plan preview
    (2.0, "\x0f"),                     # 6. ^O Command Palette
    (1.1, "\x1b[B"),                   #    navigate grouped palette
    (0.45, "\x1b[B"),
    (0.55, "settings"),                #    fuzzy-filter palette to Settings & Labs
    (0.9, "\r"),                       #    Enter launches Settings & Labs directly
    (1.4, "\x1b[B"),                   # 7. browse feature & Labs flags
    (0.55, "t"),                       #    live theme switch (default -> ember)
    (1.2, "\x1b"),                     #    Esc closes Settings
    (0.5, "run codex -- --version\n"), # 8. safety spine refuses unopted dangerous run
    (2.2, "help\n"),                   # 9. 2-column command reference
    (1.6, "\x1b"),                     # 10. Esc -> NORMAL mode scroll
    (0.7, "j"),
    (0.45, "j"),
    (0.45, "k"),
    (0.45, "i"),                       #     i -> back to INSERT
    (0.5, "home\n"),                   # 11. settle cleanly on Command Center Home
    (2.6, None),
]
PER_CHAR = 0.055
CHILD_PID = None


def terminal_size():
    size = os.get_terminal_size(1)
    return (size.columns, size.lines)


def apply_size(fd, size):
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", size[1], size[0], 0, 0))


def tty_raw(fd):
    """foot's pty must not translate or echo: the tui emits \r\n itself."""
    try:
        attrs = termios.tcgetattr(fd)
    except termios.error:
        return
    attrs[0] &= ~(
        termios.BRKINT | termios.ICRNL | termios.INPCK | termios.ISTRIP | termios.IXON
    )
    attrs[1] &= ~termios.OPOST
    attrs[3] &= ~(termios.ECHO | termios.ICANON | termios.IEXTEN | termios.ISIG)
    termios.tcsetattr(fd, termios.TCSANOW, attrs)


def settle(want=2, pause=0.2, limit=6.0):
    """Wait until the floating terminal size holds still before booting the tui."""
    last = None
    same = 0
    waited = 0.0
    while waited < limit and same < want:
        current = terminal_size()
        same = same + 1 if current == last else 0
        last = current
        time.sleep(pause)
        waited += pause
    return last or terminal_size()


def schedule():
    """Absolute (time, bytes) events and total flow duration."""
    events = []
    t = 0.0
    for pause, keys in STEPS:
        t += pause
        if not keys:
            continue
        if keys.startswith("\x1b["):
            events.append((t, keys.encode()))
            t += PER_CHAR
        else:
            for char in keys:
                events.append((t, char.encode()))
                t += PER_CHAR
    return events, t


def wait_for(path, timeout):
    deadline = time.monotonic() + timeout
    while not os.path.exists(path):
        if time.monotonic() > deadline:
            return False
        time.sleep(0.05)
    return True


def pump(fd, events, total, done_path):
    events = list(events)
    start = time.monotonic()
    while True:
        now = time.monotonic() - start
        while events and events[0][0] <= now:
            _, data = events.pop(0)
            os.write(fd, data)
        if not events and now >= total and not os.path.exists(done_path):
            open(done_path, "w").close()
        ready, _, _ = select.select([fd], [], [], 0.005)
        if not ready:
            continue
        try:
            data = os.read(fd, 65536)
        except OSError:
            return
        if not data:
            return
        os.write(1, data)


def main():
    global CHILD_PID
    if len(sys.argv) > 1 and sys.argv[1] == "--timing":
        _, flow = schedule()
        print(f"FLOW {flow:.2f}")
        return 0
    repo, binary = sys.argv[1], sys.argv[2]
    go = os.environ.get("TJ_DEMO_GO", "/tmp/tj-demo-go")
    done = os.environ.get("TJ_DEMO_DONE", "/tmp/tj-demo-done")
    boot_ts = os.environ.get("TJ_DEMO_BOOT")
    size_out = os.environ.get("TJ_DEMO_SIZE")
    tty_raw(1)
    if not wait_for(go, 180):
        os.write(2, b"drive: the recorder never signalled go\n")
        return 1
    size = settle()
    if size_out:
        with open(size_out, "w") as f:
            f.write(f"{size[0]}x{size[1]}\n")
    if boot_ts:
        with open(boot_ts, "w") as f:
            f.write(f"{time.time():.6f}\n")
    pid, fd = pty.fork()
    if pid == 0:
        apply_size(0, size)
        os.chdir(repo)
        os.environ["TERMINAL_JARVIS_HOME"] = tempfile.mkdtemp(prefix="tj-demo-")
        os.execv(binary, [binary, "tui"])
    CHILD_PID = pid
    events, total = schedule()
    pump(fd, events, total, done)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
