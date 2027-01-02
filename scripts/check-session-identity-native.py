#!/usr/bin/env python3
"""Capture the Settings window's Session Identity page on a private X server, never the desktop.

Requires a build with `--features "integration-test spaceport-keymap/test-support"`,
Xvfb, xdotool and ImageMagick. The fixture installs a synthetic focused pane in
the main window and opens the real Settings window on the Session Identity
page, so nothing is dialled: no terminal, agent or daemon is contacted. The
sandbox's own `config.toml` names the treatment and the theme, which the page,
the picker and the preview plate read through the app's own load. Run under a
CPU/memory cap on shared workstations.

Each frame gets its own Xvfb, sandbox HOME/XDG directories and scale factor
(`GPUI_X11_SCALE_FACTOR`). The sandbox must sit under a directory only you or
root can write — `TMPDIR=/tmp` on a host whose `$HOME/.cache` is group-writable
— because the app refuses a config path other accounts may write. The Settings
window is captured by its own X11 window id, found by its size (the main window
is a different size), and the PNG's pixel size follows the scale factor; a
blank frame fails the run.
"""

import argparse
from dataclasses import dataclass
import os
from pathlib import Path
import select
import signal
import subprocess
import tempfile
import time

LOGICAL_WIDTH = 960
LOGICAL_HEIGHT = 780
HOLD_MS = 6000
READY_TIMEOUT = 60
READY_PREFIX = "SETTINGS IDENTITY native READY "

# The app themes the two sides load: the shipped default for the dark frame and
# the built-in light theme the badge capture names.
DARK_THEME = "Default"
LIGHT_THEME = "Catppuccin Latte"


@dataclass(frozen=True)
class Frame:
    treatment: str
    treatment_id: int
    theme: str
    theme_name: str
    scale: float

    @property
    def name(self):
        return f"{self.treatment}-{self.theme}-{self.scale:g}x"


# The matrix: every drawn treatment past Callsign (02–44 except 37, 41 and 45), each at both
# themes,
# at 1x. Every frame names its theme explicitly so the config file and the READY
# line carry the same value. The names are the shipped treatment list's
# (crates/spaceport-gpui/src/identity/tests/shipped.rs).
DEFAULT_MATRIX = tuple(
    Frame(treatment, treatment_id, theme, theme_name, 1.0)
    for treatment, treatment_id in (
        ("02-waybill", 2),
        ("03-orrery", 3),
        ("04-sprite", 4),
        ("05-silk", 5),
        ("06-pennant", 6),
        ("07-punchcard", 7),
        ("08-relief", 8),
        ("09-departures", 9),
        ("10-waterfall", 10),
        ("11-exlibris", 11),
        ("12-gridline", 12),
        ("13-truss", 13),
        ("14-rosewindow", 14),
        ("15-cassette", 15),
        ("16-primary", 16),
        ("17-international", 17),
        ("18-broadside", 18),
        ("19-confetti", 19),
        ("20-afterimage", 20),
        ("21-interchange", 21),
        ("22-flyback", 22),
        ("23-contactsheet", 23),
        ("24-patchbay", 24),
        ("25-phaseportrait", 25),
        ("26-herbarium", 26),
        ("27-breakwater", 27),
        ("28-bower", 28),
        ("29-goldseam", 29),
        ("30-fairisle", 30),
        ("31-float", 31),
        ("32-cutpaste", 32),
        ("33-palace", 33),
        ("34-twopass", 34),
        ("35-rasterrush", 35),
        ("36-windowshade", 36),
        ("38-workbench", 38),
        ("39-tracker", 39),
        ("40-pinstripe", 40),
        ("42-workplace", 42),
        ("43-photon", 43),
        ("44-inspector", 44),
    )
    for theme, theme_name in (("dark", DARK_THEME), ("light", LIGHT_THEME))
)


def config_text(frame):
    """The sandbox's own config.toml, which the page loads as the app does."""
    return (
        f'theme = "{frame.theme_name}"\n'
        "[session_identity]\n"
        "enabled = true\n"
        f"treatment = {frame.treatment_id}\n"
    )


def write_config(sandbox, frame):
    """Writes the sandbox's config; the app refuses a directory others may write."""
    directory = sandbox / "xdg_config_home" / "spaceport"
    directory.mkdir(parents=True, exist_ok=True)
    directory.chmod(0o700)
    (directory / "config.toml").write_text(config_text(frame))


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


def install_stop_handler():
    """Unwinds through the `finally` cleanup when this script alone gets SIGTERM."""

    def stop(*_):
        raise SystemExit(143)

    signal.signal(signal.SIGTERM, stop)


def wait_ready(app, log, deadline):
    """Reads the app's output into `log` until its READY line, and returns it."""
    while True:
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError(f"fixture did not print READY within {READY_TIMEOUT}s")
        readable, _, _ = select.select([app.stdout], [], [], remaining)
        if not readable:
            continue
        line = app.stdout.readline()
        if not line:
            raise RuntimeError(f"fixture exited {app.poll()} before READY")
        log.write(line)
        log.flush()
        if line.startswith(READY_PREFIX):
            return line.rstrip("\n")


def wait_exit(app, log, timeout):
    """Reads the app's remaining output into `log` until it exits, and returns its status."""
    deadline = time.monotonic() + timeout
    while True:
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError(f"fixture did not exit within {timeout:g}s")
        readable, _, _ = select.select([app.stdout], [], [], remaining)
        if not readable:
            continue
        line = app.stdout.readline()
        if line:
            log.write(line)
            log.flush()
            continue
        log.flush()
        return app.wait()


def log_tail(path, limit=4000):
    if not path.exists():
        return "(no log)"
    return path.read_text(errors="replace")[-limit:]


def sandbox_env(sandbox):
    """A cleared environment with private HOME/XDG paths and no real daemon."""
    env = {k: v for k, v in os.environ.items() if not k.startswith("HERDR_")}
    for key in ("WAYLAND_DISPLAY", "SSH_AUTH_SOCK"):
        env.pop(key, None)
    for key in list(env):
        if key.startswith("DBUS_"):
            del env[key]
    env["HOME"] = str(sandbox)
    for key in [
        "XDG_CONFIG_HOME",
        "XDG_STATE_HOME",
        "XDG_CACHE_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ]:
        path = sandbox / key.lower()
        path.mkdir(mode=0o700)
        env[key] = str(path)
    env["HERDR_CONFIG_PATH"] = str(sandbox / "daemon.toml")
    env["LP_NUM_THREADS"] = "2"
    env["RAYON_NUM_THREADS"] = "2"
    return env


def run_checked(command, env, what, timeout=20):
    result = subprocess.run(command, env=env, capture_output=True, text=True, timeout=timeout)
    if result.returncode != 0:
        raise RuntimeError(
            f"{what} failed ({result.returncode}): {result.stderr.strip() or result.stdout.strip()}"
        )
    return result.stdout


def parse_geometry(text):
    values = {}
    for line in text.splitlines():
        key, separator, value = line.partition("=")
        if separator:
            values[key.strip()] = value.strip()
    return values


def find_window(env, pid, expected_width, expected_height):
    """The Settings window: the sized top-level X11 window that is not the main one."""
    ids = []
    for only_visible in (True, False):
        command = ["xdotool", "search"]
        if only_visible:
            command.append("--onlyvisible")
        command.extend(["--pid", str(pid)])
        stdout = run_checked(command, env, "xdotool search", timeout=10)
        ids = [line.strip() for line in stdout.splitlines() if line.strip().isdigit()]
        if ids:
            break
    if not ids:
        raise RuntimeError(f"no X11 window belongs to pid {pid}")
    candidates = []
    for window_id in ids:
        stdout = run_checked(
            ["xdotool", "getwindowgeometry", "--shell", window_id],
            env,
            "xdotool getwindowgeometry",
            timeout=10,
        )
        values = parse_geometry(stdout)
        width = int(values.get("WIDTH", "0"))
        height = int(values.get("HEIGHT", "0"))
        if width > 0 and height > 0:
            candidates.append((window_id, width, height))
    for candidate in candidates:
        if abs(candidate[1] - expected_width) <= 2 and abs(candidate[2] - expected_height) <= 2:
            return candidate
    raise RuntimeError(
        f"no {expected_width}x{expected_height} X11 window for pid {pid}: {candidates}"
    )


def check_ready(line, frame):
    tokens = set(line.split())
    expected = {
        "treatment": str(frame.treatment_id),
        "theme": frame.theme,
        "size": f"{LOGICAL_WIDTH}x{LOGICAL_HEIGHT}",
    }
    for key, value in expected.items():
        if f"{key}={value}" not in tokens:
            raise RuntimeError(f"READY line does not name {key}={value}: {line}")


def inspect_png(path):
    stdout = run_checked(
        [
            "magick",
            "identify",
            "-format",
            "%w %h %k %[fx:mean] %[fx:standard_deviation]",
            str(path),
        ],
        None,
        "magick identify",
        timeout=30,
    )
    parts = stdout.split()
    if len(parts) != 5:
        raise RuntimeError(f"unexpected identify output for {path}: {stdout!r}")
    width, height, colors = int(parts[0]), int(parts[1]), int(parts[2])
    mean, deviation = float(parts[3]), float(parts[4])
    return width, height, colors, mean, deviation


def capture(args, frame, output_dir):
    """Captures one frame: its own sandbox, X server and window, then checks the PNG."""
    name = frame.name
    logs = output_dir / "logs"
    logs.mkdir(parents=True, exist_ok=True)
    app_log = logs / f"{name}.log"
    xvfb_log = logs / f"{name}.xvfb.log"
    output = output_dir / f"{name}.png"
    output.unlink(missing_ok=True)
    expected_width = round(LOGICAL_WIDTH * frame.scale)
    expected_height = round(LOGICAL_HEIGHT * frame.scale)
    try:
        with tempfile.TemporaryDirectory(prefix="herdr-session-identity-") as temporary:
            sandbox = Path(temporary)
            env = sandbox_env(sandbox)
            write_config(sandbox, frame)
            env.update(
                {
                    "GPUI_X11_SCALE_FACTOR": f"{frame.scale}",
                    "HERDR_TEST_SETTINGS_IDENTITY_SHOT": "1",
                    "HERDR_TEST_SETTINGS_IDENTITY_TREATMENT": str(frame.treatment_id),
                    "HERDR_TEST_SETTINGS_IDENTITY_THEME": frame.theme,
                    "HERDR_TEST_SETTINGS_IDENTITY_THEME_NAME": frame.theme_name,
                    "HERDR_TEST_SETTINGS_IDENTITY_HOLD_MS": str(HOLD_MS),
                }
            )
            # The window is grabbed before the sandbox goes away, and the
            # children that use the sandbox are stopped before the sandbox does.
            capture_window(
                args,
                frame,
                env,
                app_log,
                xvfb_log,
                output,
                expected_width,
                expected_height,
            )
        if not output.is_file() or output.stat().st_size == 0:
            raise RuntimeError(f"capture is empty: {output}")
        png_width, png_height, colors, mean, deviation = inspect_png(output)
        if abs(png_width - expected_width) > 1 or abs(png_height - expected_height) > 1:
            raise RuntimeError(
                f"PNG is {png_width}x{png_height}, expected {expected_width}x{expected_height}"
            )
        if colors < 16 or mean < 0.002 or deviation < 0.005:
            raise RuntimeError(
                f"capture looks blank: colors={colors} mean={mean:.4f} deviation={deviation:.4f}"
            )
        print(
            f"Captured {name}: {output} ({png_width}x{png_height}, "
            f"colors={colors} mean={mean:.4f} deviation={deviation:.4f})",
            flush=True,
        )
    except Exception as error:
        raise RuntimeError(
            f"{name} failed: {error}\n--- app log tail ---\n{log_tail(app_log)}"
            f"\n--- xvfb log tail ---\n{log_tail(xvfb_log, 1000)}"
        ) from error


def capture_window(
    args, frame, env, app_log, xvfb_log, output, expected_width, expected_height
):
    """Starts the private X server and the app, grabs the Settings window, stops both."""
    screen_width = max(1600, expected_width + 320)
    screen_height = max(1000, expected_height + 320)
    reader, writer = os.pipe()
    server = app = None
    log = app_log.open("w")
    try:
        server_env = {
            k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY")
        }
        with xvfb_log.open("w") as server_output:
            server = subprocess.Popen(
                [
                    str(args.xvfb),
                    "-displayfd",
                    str(writer),
                    "-screen",
                    "0",
                    f"{screen_width}x{screen_height}x24",
                    "-nolisten",
                    "tcp",
                    "-ac",
                    "-noreset",
                ],
                pass_fds=(writer,),
                stdout=server_output,
                stderr=subprocess.STDOUT,
                env=server_env,
            )
            os.close(writer)
            writer = None
            if not select.select([reader], [], [], 10)[0]:
                raise RuntimeError("private X server did not become ready")
            number = os.read(reader, 32).decode().strip()
            if not number.isdigit():
                raise RuntimeError("private X server returned an invalid display")
            env["DISPLAY"] = f":{number}"
            app = subprocess.Popen(
                [str(args.binary), "--sidebar-test"],
                env=env,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
                bufsize=1,
            )
            ready = wait_ready(app, log, time.monotonic() + READY_TIMEOUT)
            check_ready(ready, frame)
            window_id, width, height = find_window(env, app.pid, expected_width, expected_height)
            run_checked(
                ["xdotool", "windowmove", window_id, "0", "0"],
                env,
                "xdotool windowmove",
                timeout=10,
            )
            geometry = parse_geometry(
                run_checked(
                    ["xdotool", "getwindowgeometry", "--shell", window_id],
                    env,
                    "xdotool getwindowgeometry",
                    timeout=10,
                )
            )
            width = int(geometry.get("WIDTH", width))
            height = int(geometry.get("HEIGHT", height))
            if abs(width - expected_width) > 1 or abs(height - expected_height) > 1:
                raise RuntimeError(
                    f"window {window_id} is {width}x{height}, expected "
                    f"{expected_width}x{expected_height} at scale {frame.scale:g}"
                )
            run_checked(
                [
                    "magick",
                    "import",
                    "-display",
                    env["DISPLAY"],
                    "-window",
                    window_id,
                    str(output),
                ],
                env,
                "magick import",
                timeout=20,
            )
            status = wait_exit(app, log, HOLD_MS / 1000 + 30)
            log.flush()
            if status != 0 or "SETTINGS IDENTITY native PASS" not in app_log.read_text(
                errors="replace"
            ):
                raise RuntimeError(f"fixture did not pass (exit {status})")
    finally:
        stop(app)
        stop(server)
        log.close()
        os.close(reader)
        if writer is not None:
            os.close(writer)


def main():
    install_stop_handler()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=Path("target/debug/spaceport"))
    parser.add_argument("--output", type=Path, default=Path("target/session-identity-native"))
    parser.add_argument("--xvfb", type=Path, default=Path("/usr/bin/Xvfb"))
    parser.add_argument(
        "--frames",
        help="Comma-separated frame names (without .png) to capture instead of the matrix",
    )
    args = parser.parse_args()
    args.binary = args.binary.resolve()
    if not args.binary.is_file():
        parser.error(f"--binary does not name a file: {args.binary}")
    output_dir = args.output.resolve()
    output_dir.mkdir(parents=True, exist_ok=True)
    frames = list(DEFAULT_MATRIX)
    if args.frames:
        wanted = {name.strip() for name in args.frames.split(",") if name.strip()}
        known = {frame.name for frame in DEFAULT_MATRIX}
        unknown = wanted - known
        if unknown:
            parser.error(f"unknown --frames: {', '.join(sorted(unknown))}")
        frames = [frame for frame in DEFAULT_MATRIX if frame.name in wanted]
    if not frames:
        parser.error("no frames selected")
    for frame in frames:
        capture(args, frame, output_dir)
    print(f"Captured {len(frames)} frame(s) in {output_dir}", flush=True)


if __name__ == "__main__":
    main()
