#!/usr/bin/env python3
"""Capture the real native ambient sidebar styles on a private X server, never the desktop.

Requires a build with `--features "integration-test spaceport-keymap/test-support"`,
Xvfb and ImageMagick. Each frame runs in a fresh child in its own sandbox with a
synthetic fleet; no daemon, shell or browser is used. The six trimmed styles are
captured at every boundary count, and the fleet garden with agents changing
state. Run under a CPU/memory cap on shared workstations.
"""

import argparse
import os
from pathlib import Path
import select
import subprocess
import tempfile
import time

STYLES = ["Fenlight", "Pelagia", "Resonance", "Carillon", "Stillwater", "Caldera"]
COUNTS = [12, 16, 24, 25, 30, 40]
GARDEN_COUNTS = [12, 40]
SCREEN = "1800x1200x24"
READY = "AMBIENT native READY"
PASS = "AMBIENT native PASS"


def stop(process):
    """Only stop children created and retained by this invocation."""
    if process is None or process.poll() is not None:
        return
    process.terminate()
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait(timeout=5)


def place_window(env):
    """Moves this run's own window to the screen origin and returns its id.

    Without a window manager GPUI centres the window, and a window past the
    root's edge is clipped by any grab. Moving it to 0,0 keeps the whole frame
    inside the private screen.
    """
    ids = subprocess.run(
        ["xdotool", "search", "--onlyvisible", "--name", "Spaceport"],
        env=env, capture_output=True, text=True, check=True, timeout=10,
    ).stdout.split()
    if not ids:
        raise RuntimeError("the private X server lists no Spaceport window")
    window = ids[0]
    subprocess.run(["xdotool", "windowmove", window, "0", "0"], env=env, check=True, timeout=10)
    deadline = time.monotonic() + 5
    while True:
        geometry = dict(
            line.split("=", 1)
            for line in subprocess.run(
                ["xdotool", "getwindowgeometry", "--shell", window],
                env=env, capture_output=True, text=True, check=True, timeout=10,
            ).stdout.splitlines()
            if "=" in line
        )
        if geometry.get("X") == "0" and geometry.get("Y") == "0":
            return window
        if time.monotonic() >= deadline:
            raise RuntimeError(f"the window did not move to the origin: {geometry}")
        time.sleep(0.05)


def measure(output):
    """The PNG's pixel size, mean luminance and share of pixels above black."""
    size = subprocess.run(
        ["magick", str(output), "-format", "%w %h %[fx:mean]", "info:"],
        capture_output=True, text=True, check=True, timeout=15,
    ).stdout.split()
    width, height, mean = int(size[0]), int(size[1]), float(size[2])
    lit = subprocess.run(
        ["magick", str(output), "-colorspace", "Gray", "-threshold", "1%",
         "-format", "%[fx:mean]", "info:"],
        capture_output=True, text=True, check=True, timeout=15,
    ).stdout.strip()
    return width, height, mean, float(lit)


def capture(args, style, agents, churn, root):
    name = f"{style}-{agents}agents"
    output = root / f"{name}.png"
    with tempfile.TemporaryDirectory(prefix="herdr-ambient-trim-") as temporary:
        sandbox = Path(temporary)
        env = {k: v for k, v in os.environ.items() if not k.startswith("HERDR_")}
        env.pop("WAYLAND_DISPLAY", None)
        for key in list(env):
            if key.startswith("DBUS_"):
                del env[key]
        env.pop("SSH_AUTH_SOCK", None)
        env["HOME"] = str(sandbox)
        # GPUI's Linux opener tries these PATH commands before its portal; a
        # stray click must not launch a browser on the host.
        opener_bin = sandbox / "openers"
        opener_bin.mkdir()
        env["HERDR_TEST_OPEN_LOG"] = str(sandbox / "unexpected-open.log")
        for opener in ("xdg-open", "gio", "gnome-open", "kde-open", "sensible-browser"):
            stub = opener_bin / opener
            stub.write_text('#!/bin/sh\nprintf "%s\\n" "$0 $*" >> "$HERDR_TEST_OPEN_LOG"\nexit 0\n')
            stub.chmod(0o700)
        env["PATH"] = str(opener_bin) + os.pathsep + env.get("PATH", "")
        env["BROWSER"] = str(opener_bin / "xdg-open")
        for key in ["XDG_CONFIG_HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR"]:
            path = sandbox / key.lower()
            path.mkdir(mode=0o700)
            env[key] = str(path)
        env.update({
            "HERDR_TEST_AMBIENT_TRIM_SHOT": "1",
            "HERDR_TEST_AMBIENT_TRIM_STYLE": style,
            "HERDR_TEST_AMBIENT_TRIM_AGENTS": str(agents),
            "HERDR_CONFIG_PATH": str(sandbox / "daemon.toml"),
            "LP_NUM_THREADS": "2",
            "RAYON_NUM_THREADS": "2",
        })
        if churn:
            env["HERDR_TEST_AMBIENT_TRIM_CHURN"] = "1"
        reader, writer = os.pipe()
        server = app = None
        try:
            xvfb_log = sandbox / "xvfb.log"
            app_log = sandbox / "native.log"
            with xvfb_log.open("w") as server_output:
                server = subprocess.Popen([
                    str(args.xvfb), "-displayfd", str(writer), "-screen", "0", SCREEN,
                    "-nolisten", "tcp", "-ac", "-noreset",
                ], pass_fds=(writer,), stdout=server_output, stderr=subprocess.STDOUT)
                os.close(writer)
                writer = None
                if not select.select([reader], [], [], 10)[0]:
                    raise RuntimeError("private X server did not become ready")
                number = os.read(reader, 32).decode().strip()
                if not number.isdigit():
                    raise RuntimeError("private X server returned an invalid display")
                env["DISPLAY"] = f":{number}"
                with app_log.open("w") as output_log:
                    app = subprocess.Popen(
                        [str(args.binary.resolve()), "--sidebar-test"],
                        env=env, stdout=output_log, stderr=subprocess.STDOUT,
                    )
                    deadline = time.monotonic() + 55
                    while READY not in app_log.read_text(errors="replace"):
                        if app.poll() is not None:
                            raise RuntimeError(
                                f"fixture exited {app.returncode}: {app_log.read_text(errors='replace')[-4000:]}"
                            )
                        if time.monotonic() >= deadline:
                            raise TimeoutError(f"fixture did not settle: {app_log.read_text(errors='replace')[-4000:]}")
                        time.sleep(0.1)
                    log = app_log.read_text(errors="replace")
                    ready = next(line for line in log.splitlines() if line.startswith(READY))
                    for expected in (f"style={style}", f"agents={agents}"):
                        if expected not in ready:
                            raise RuntimeError(f"fixture reported {ready!r}, missing {expected}")
                    window = place_window(env)
                    subprocess.run(
                        ["magick", "import", "-display", env["DISPLAY"], "-window", window, str(output)],
                        env=env, check=True, timeout=15,
                    )
                    status = app.wait(timeout=15)
                    if status or PASS not in app_log.read_text(errors="replace"):
                        raise RuntimeError(f"fixture did not pass: {app_log.read_text(errors='replace')[-4000:]}")
                    if Path(env["HERDR_TEST_OPEN_LOG"]).exists():
                        raise AssertionError(f"Native fixture unexpectedly opened a link: {env['HERDR_TEST_OPEN_LOG']}")
            width, height, mean, lit = measure(output)
            if width <= 0 or height <= 0 or mean < 0.01 or lit < 0.5:
                raise RuntimeError(
                    f"capture {output} looks blank: {width}x{height} mean={mean:.4f} lit={lit:.3f}"
                )
            print(
                f"Captured {name}: {output} ({width}x{height} mean={mean:.4f} lit={lit:.3f})",
                flush=True,
            )
            return width, height, mean, lit
        finally:
            stop(app)
            stop(server)
            os.close(reader)
            if writer is not None:
                os.close(writer)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=Path("target/debug/spaceport"))
    parser.add_argument("--xvfb", type=Path, default=Path("/usr/bin/Xvfb"))
    parser.add_argument("--output", type=Path, default=Path("target/ambient-trim"))
    args = parser.parse_args()
    root = args.output.resolve()
    root.mkdir(parents=True, exist_ok=True)
    frames = [(style, agents, False) for style in STYLES for agents in COUNTS]
    frames += [("Garden", agents, True) for agents in GARDEN_COUNTS]
    measured = []
    for style, agents, churn in frames:
        measured.append((style, agents, *capture(args, style, agents, churn, root)))
    print(f"\n{len(measured)} ambient frames in {root}:", flush=True)
    for style, agents, width, height, mean, lit in measured:
        print(f"  {style}-{agents}agents.png  {width}x{height}  mean={mean:.4f}  lit={lit:.3f}")


if __name__ == "__main__":
    main()
