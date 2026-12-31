#!/usr/bin/env python3
"""Run the MT-02 session-identity process-cost trace on Linux (issue #1384).

The repository's native `--performance-test` harness refuses Linux
(`crates/spaceport-gpui/src/cli.rs`) and `Window::render_to_image()` is
unimplemented on Linux, so this records what a Linux box can honestly measure:
whole-process CPU time (utime+stime from `/proc/<pid>/stat`), VmRSS and thread
count at 1 Hz for the `spaceport` GUI process alone. Each run starts a fresh
disposable Herdr daemon with one detected Working `pi` agent printing a busy
transcript, launches the GUI against it under its own Xvfb display, warms up,
samples, captures screenshots, and stops the exact children it started.

It measures process cost, not the PRD's per-frame budget: no frame painting,
GPU work, input-to-present latency, vsync or governor `Level` telemetry is
observable here. `report.md` states those limits beside the table.

    python3 scripts/session-identity-traces.py \
      --out docs/spaceport/evidence/session-identity-pilot/traces-20261230 \
      --features "integration-test spaceport-keymap/test-support"

    # regenerate report.md from an existing traces.json (no matrix run)
    python3 scripts/session-identity-traces.py report \
      --traces traces.json --out report.md

Re-runnable flags: --conditions, --effects, --repeats, --seconds, --warmup,
--out, --features, plus --binary, --herdr, --ambient-style, --screen,
--keep-roots. With no --herdr, `herdr` is taken from PATH.

Sampling is 1 Hz; an interval later than 1 s + 0.25 s fails the run instead of
recording a catch-up sample. SIGTERM/SIGINT stop the run at the next safe point:
cleanup blocks finish stopping the children this script started before the
signal ends the run, and the exit code is 128 + the signal number.
"""

from __future__ import annotations

import argparse
import glob
import hashlib
import json
import os
import platform
import shutil
import signal
import statistics
import subprocess
import sys
import time
from pathlib import Path

# The report renderer lives in a sibling module so each script stays under the
# 1,000-line source ceiling; running this file directly already puts scripts/
# on sys.path.
sys.path.insert(0, str(Path(__file__).resolve().parent))

from session_identity_report import regenerate_report, write_outputs

CLK_TCK = os.sysconf("SC_CLK_TCK")
REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_BINARY = REPO_ROOT / "target-1384" / "release" / "spaceport"
DEFAULT_OUT = REPO_ROOT / "docs/spaceport/evidence/session-identity-pilot/traces-20261230"
LVP_ICD_CANDIDATES = (
    Path("/usr/share/vulkan/icd.d/lvp_icd.x86_64.json"),
    Path("/usr/share/vulkan/icd.d/lvp_icd.json"),
)

# Sampling is 1 Hz. A sample that arrives later than the target plus this
# tolerance means the loop was starved; the run fails instead of recording a
# catch-up sample that would misstate CPU per second.
SAMPLE_INTERVAL_SECONDS = 1.0
SAMPLE_TOLERANCE_SECONDS = 0.25

class Terminated(Exception):
    """A termination signal arrived; raising lets every finally block clean up."""

    def __init__(self, signum):
        super().__init__(f"terminated by signal {signum}")
        self.signum = signum

_pending_signal = None
_cleanup_depth = 0

class cleanup:
    """Marks a cleanup block that a termination signal must not interrupt.

    While the depth is above zero the signal handler records the signal and
    returns; the caller checks take_pending_signal() after the last step has
    run, so a signal cannot skip stopping the remaining children.
    """

    def __enter__(self):
        global _cleanup_depth
        _cleanup_depth += 1
        return self

    def __exit__(self, _exc_type, _exc, _tb):
        global _cleanup_depth
        _cleanup_depth -= 1
        return False

def take_pending_signal():
    """Returns and clears the signal recorded since the last call."""
    global _pending_signal
    signum = _pending_signal
    _pending_signal = None
    return signum

def install_signal_handlers():
    """Route SIGTERM and SIGINT through the cleanup blocks."""
    global _pending_signal
    _pending_signal = None

    def handler(signum, _frame):
        global _pending_signal
        if _pending_signal is None:
            _pending_signal = signum
        if _cleanup_depth == 0:
            raise Terminated(_pending_signal)

    for sig in (signal.SIGTERM, signal.SIGINT):
        signal.signal(sig, handler)

def sample_interval_exceeded(dt, tolerance=SAMPLE_TOLERANCE_SECONDS):
    """True when a sampling interval ran past 1 s plus the allowed tolerance."""
    return dt > SAMPLE_INTERVAL_SECONDS + tolerance

# Condition -> (session_identity.enabled, treatment id). Treatment 1 Callsign,
# 3 Orrery, 4 Sprite (04), chosen as the fourth condition — Silk (05) is also
# implemented and was not traced in this run.
CONDITIONS = {
    "off": (False, 1),
    "callsign": (True, 1),
    "orrery": (True, 3),
    "sprite": (True, 4),
}

# The sidebar ambient effect paired with each --effects value.
EFFECTS_OFF_AMBIENT = "off"

FAKE_PI = """#!/bin/sh
# Busy transcript + the Working... marker Herdr's pi manifest detects.
i=0
printf '⏺ Bash(cargo test --locked -p spaceport-gpui)\\n'
while :; do
  i=$((i+1))
  printf '  └ Working...\\n'
  printf 'test %s: cargo test --locked -p spaceport-gpui -- identity::tests\\n' "$i"
  printf '    ok. 1 passed; 0 failed; 0 ignored; %s ms\\n' "$(( (i * 37) % 900 ))"
  sleep 0.2
done
"""

HERDR_CONFIG = """onboarding = false
[ui]
prompt_new_tab_name = false
[terminal]
default_shell = "/bin/sh"
shell_mode = "non_login"
"""

def run(args, *, env=None, cwd=None, timeout=30, check=True):
    result = subprocess.run(
        [str(a) for a in args], check=False, env=env, cwd=None if cwd is None else str(cwd),
        capture_output=True, text=True, timeout=timeout,
    )
    if check and result.returncode != 0:
        raise RuntimeError(
            f"command failed ({result.returncode}): {' '.join(str(a) for a in args)}\n"
            f"stdout: {result.stdout.strip()}\nstderr: {result.stderr.strip()}"
        )
    return result

def lvp_icd():
    for candidate in LVP_ICD_CANDIDATES:
        if candidate.is_file():
            return candidate
    found = sorted(glob.glob("/usr/share/vulkan/icd.d/lvp_icd*.json"))
    if found:
        return Path(found[0])
    raise RuntimeError("no lavapipe Vulkan ICD found under /usr/share/vulkan/icd.d")

def git_value(*args):
    result = subprocess.run(
        ["git", "-C", str(REPO_ROOT), *args], check=False, capture_output=True, text=True
    )
    return result.stdout.strip() if result.returncode == 0 else None

def read_build_info(binary):
    result = subprocess.run([str(binary), "--build-info"], check=False, capture_output=True, text=True, timeout=30)
    if result.returncode != 0:
        raise RuntimeError(f"{binary} --build-info failed: {result.stderr.strip() or result.stdout.strip()}")
    return result.stdout.strip()

def file_sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()

def utc_now():
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())

def binary_path_for_metadata(binary):
    resolved = binary.resolve()
    try:
        return str(resolved.relative_to(REPO_ROOT))
    except ValueError:
        return str(resolved)

def first_line(path, prefix):
    try:
        return next((line for line in Path(path).read_text().splitlines() if line.startswith(prefix)), None)
    except OSError:
        return None

def host_metadata():
    cpu_line = first_line("/proc/cpuinfo", "model name")
    mem_line = first_line("/proc/meminfo", "MemTotal:")
    os_line = first_line("/etc/os-release", "PRETTY_NAME=")
    gpu = None
    if lspci := shutil.which("lspci"):
        result = subprocess.run([lspci, "-nn"], check=False, capture_output=True, text=True)
        tags = ("vga", "3d controller", "display controller")
        if result.returncode == 0:
            matches = [line.strip() for line in result.stdout.splitlines()
                       if any(tag in line.lower() for tag in tags)]
            gpu = "; ".join(matches) or None
    mono = None
    if fc_match := shutil.which("fc-match"):
        result = subprocess.run([fc_match, "monospace"], check=False, capture_output=True, text=True)
        mono = result.stdout.strip() or None if result.returncode == 0 else None
    desktop = None
    niri = shutil.which("niri")
    candidates = [os.environ.get("NIRI_SOCKET")] if os.environ.get("NIRI_SOCKET") else []
    candidates += sorted(glob.glob(f"/run/user/{os.getuid()}/niri.wayland-*.sock"))
    if niri:
        for socket in candidates:
            if not Path(socket).exists():
                continue
            result = subprocess.run(
                [niri, "msg", "outputs"], check=False, capture_output=True, text=True,
                env={"PATH": "/usr/bin:/bin", "NIRI_SOCKET": socket},
            )
            if result.returncode == 0:
                desktop = {"socket": socket, "outputs": result.stdout.strip()}
                break
    return {
        "cpu_model": cpu_line.split(":", 1)[1].strip() if cpu_line else None,
        "cpu_threads": os.cpu_count(),
        "memory_total_kb": int(mem_line.split()[1]) if mem_line else None,
        "kernel": platform.release(),
        "os": os_line.split("=", 1)[1].strip().strip('"') if os_line else None,
        "gpu": gpu, "monospace_font": mono, "host_desktop_display": desktop,
        "loadavg_at_start": Path("/proc/loadavg").read_text().strip(),
    }

def herdr_env(root, herdr_path, display=None):
    env = {
        "HOME": str(root / "home"), "XDG_CONFIG_HOME": str(root / "config"),
        "XDG_STATE_HOME": str(root / "state"), "XDG_DATA_HOME": str(root / "data"),
        "XDG_CACHE_HOME": str(root / "cache"), "XDG_RUNTIME_DIR": str(root / "run"),
        "TMPDIR": str(root / "tmp"), "HERDR_CONFIG_PATH": str(root / "config.toml"),
        "HERDR_SOCKET_PATH": str(root / "a.sock"),
        "HERDR_CLIENT_SOCKET_PATH": str(root / "a-client.sock"),
        "HERDR_STARTUP_CWD": str(root / "work"), "SHELL": "/bin/sh",
        "TERM": "xterm-256color", "PS1": "TRACE> ", "LANG": "C.UTF-8",
        "LC_ALL": "C.UTF-8", "PATH": f"{root / 'bin'}:/usr/bin:/bin:/usr/sbin:/sbin",
    }
    if display is not None:
        env["DISPLAY"] = f":{display}"
    return env

def prepare_root(root):
    for name in ("home", "config", "state", "data", "cache", "run", "tmp", "server", "bin", "work"):
        (root / name).mkdir(parents=True, exist_ok=True)
    os.chmod(root / "run", 0o700)
    os.chmod(root / "tmp", 0o700)
    (root / "config.toml").write_text(HERDR_CONFIG)
    pi = root / "bin" / "pi"
    pi.write_text(FAKE_PI)
    pi.chmod(0o755)
    (root / "config" / "spaceport").mkdir(parents=True, exist_ok=True)
    (root / "server" / "state").mkdir(parents=True, exist_ok=True)
    return pi

def write_app_config(root, condition, ambient):
    enabled, treatment = CONDITIONS[condition]
    path = root / "config" / "spaceport" / "config.local.toml"
    path.write_text(
        "[session_identity]\n"
        f"enabled = {'true' if enabled else 'false'}\n"
        f"treatment = {treatment}\n"
        'motion = "system"\n'
        "\n"
        "[sidebar]\n"
        f'ambient = "{ambient}"\n'
    )
    return path

def herdr_cli(herdr, env, *args, timeout=20):
    result = subprocess.run(
        [str(herdr), *args], check=False, env=env, capture_output=True, text=True, timeout=timeout
    )
    if result.returncode != 0:
        raise RuntimeError(
            f"herdr {' '.join(args)} failed ({result.returncode}): "
            f"{result.stderr.strip() or result.stdout.strip()}"
        )
    return result.stdout

def herdr_snapshot(herdr, env):
    return json.loads(herdr_cli(herdr, env, "api", "snapshot"))["result"]["snapshot"]

def start_daemon(herdr, root, env, log_path):
    log = open(log_path, "wb")  # noqa: SIM115 — handed to Popen and closed with the daemon
    proc = None
    daemon_env = dict(env)
    daemon_env["XDG_CONFIG_HOME"] = str(root / "server")
    daemon_env["XDG_STATE_HOME"] = str(root / "server" / "state")
    try:
        proc = subprocess.Popen(
            [str(herdr), "server"], env=daemon_env, cwd=root, stdin=subprocess.DEVNULL,
            stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        deadline = time.monotonic() + 20
        socket = root / "a-client.sock"
        while not socket.exists():
            if proc.poll() is not None:
                raise RuntimeError(f"herdr server exited early ({proc.returncode})")
            if time.monotonic() >= deadline:
                raise TimeoutError("herdr server did not create its client socket")
            time.sleep(0.05)
    except BaseException:
        with cleanup():
            terminate(proc)
            log.close()
        raise
    return proc, log

def start_fake_agent(herdr, env, pane_id, pi):
    deadline = time.monotonic() + 10
    while True:
        try:
            herdr_cli(herdr, env, "pane", "run", pane_id, str(pi))
            break
        except RuntimeError:
            if time.monotonic() >= deadline:
                raise
            time.sleep(0.25)
    deadline = time.monotonic() + 25
    last = None
    while True:
        snapshot = herdr_snapshot(herdr, env)
        agents = [a for a in snapshot.get("agents", []) if a.get("pane_id") == pane_id]
        last = agents[0] if agents else None
        if last and last.get("agent") == "pi" and last.get("agent_status") == "working":
            return last
        if time.monotonic() >= deadline:
            explain = herdr_cli(
                herdr, env, "agent", "explain", pane_id, "--format", "json", timeout=20
            )
            raise RuntimeError(
                f"agent in {pane_id} never reached working: {last}\n{explain[:2000]}"
            )
        time.sleep(0.25)

def app_log_tail(path, limit=2000):
    try:
        text = Path(path).read_text(errors="replace")
    except OSError:
        return ""
    return text[-limit:]

def start_xvfb(screen, log_path):
    xvfb = shutil.which("Xvfb")
    if not xvfb:
        raise RuntimeError("Xvfb is not installed")
    log = open(log_path, "wb")  # noqa: SIM115 — handed to Popen and closed with Xvfb
    proc = None
    try:
        proc = subprocess.Popen(
            [xvfb, "-displayfd", "1", "-screen", "0", screen, "-dpi", "96",
             "-nolisten", "tcp", "-noreset", "-ac"],
            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=log, start_new_session=True)
        import select

        ready, _, _ = select.select([proc.stdout], [], [], 15)
        if not ready:
            raise TimeoutError("Xvfb did not report a display number")
        line = proc.stdout.readline().decode().strip()
        if not line:
            raise RuntimeError("Xvfb exited before reporting a display number")
        display = int(line)
    except BaseException:
        with cleanup():
            terminate(proc)
            log.close()
        raise
    return proc, log, display

def display_env(display):
    return {"PATH": "/usr/bin:/bin", "DISPLAY": f":{display}"}

def xdotool(env, *args, timeout=10):
    result = subprocess.run(
        [shutil.which("xdotool") or "xdotool", *args], check=False, env=env,
        capture_output=True, text=True, timeout=timeout,
    )
    return result

def find_window(display, pid, proc, log_path, timeout=45):
    deadline = time.monotonic() + timeout
    env = display_env(display)
    while True:
        if proc.poll() is not None:
            raise RuntimeError(
                f"spaceport exited before opening a window ({proc.returncode}): "
                f"{app_log_tail(log_path)}"
            )
        queries = [
            ["search", "--onlyvisible", "--pid", str(pid)],
            ["search", "--onlyvisible", "--class", "spaceport"],
            ["search", "--onlyvisible", "--name", "Spaceport"],
            ["search", "--onlyvisible", "--name", "spaceport"],
        ]
        for query in queries:
            result = xdotool(env, *query)
            if result.returncode == 0:
                ids = [line.strip() for line in result.stdout.splitlines() if line.strip()]
                if ids:
                    return ids[-1]
        if time.monotonic() >= deadline:
            tree = xdotool(env, "search", "--onlyvisible", "--name", "")
            raise TimeoutError(
                f"no visible spaceport window after {timeout}s; xdotool ids: "
                f"{tree.stdout.strip()!r}; log: {app_log_tail(log_path)}"
            )
        time.sleep(0.25)

def window_geometry(display, window):
    result = xdotool(display_env(display), "getwindowgeometry", "--shell", window)
    if result.returncode != 0:
        raise RuntimeError(f"xdotool getwindowgeometry failed: {result.stderr.strip()}")
    geometry = {}
    for line in result.stdout.splitlines():
        if "=" in line:
            key, value = line.split("=", 1)
            geometry[key] = int(value) if key in ("X", "Y", "WIDTH", "HEIGHT") else value
    return geometry

def focus_window(display, window):
    env = display_env(display)
    xdotool(env, "windowfocus", window)
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        result = xdotool(env, "getwindowfocus")
        if result.returncode == 0 and result.stdout.strip() == window:
            return True
        time.sleep(0.1)
    return False

def magick(*args, timeout=20):
    tool = shutil.which("magick")
    if not tool:
        raise RuntimeError("ImageMagick magick is not installed")
    return run([tool, *args], timeout=timeout)

def capture_root(display, path):
    return run(
        [shutil.which("magick") or "magick", "import", "-window", "root", str(path)],
        env=display_env(display))

def image_signature(path):
    result = magick("identify", "-format", "%#", str(path))
    return result.stdout.strip()

def wait_for_moving_transcript(display, tmp, log_path, timeout=15):
    """Verifies the window is painted and the focused pane is updating."""
    a = tmp / "ready-a.png"
    b = tmp / "ready-b.png"
    deadline = time.monotonic() + timeout
    while True:
        capture_root(display, a)
        time.sleep(0.5)
        capture_root(display, b)
        if image_signature(a) != image_signature(b):
            a.unlink(missing_ok=True)
            b.unlink(missing_ok=True)
            return True
        if time.monotonic() >= deadline:
            raise RuntimeError(f"the window never showed a changing frame; log: {app_log_tail(log_path)}")
        time.sleep(0.3)

def capture_evidence(display, geometry, corner_path, full_path, root_size):
    tmp = corner_path.parent / (corner_path.stem + "-root.png")
    capture_root(display, tmp)
    root_w, root_h = root_size
    x = max(0, geometry["X"])
    y = max(0, geometry["Y"])
    width = min(geometry["WIDTH"], root_w - x)
    height = min(geometry["HEIGHT"], root_h - y)
    corner_w = min(420, width)
    corner_h = min(140, height)
    corner_x = x + max(0, width - corner_w)
    # The badge sits 12 px inside the pane corner, below the menu bar and tab
    # strip; start 60 px below the window top so a 118 px Orrery plate fits.
    corner_y = min(y + 60, max(y, y + height - corner_h))
    magick(str(tmp), "-crop", f"{corner_w}x{corner_h}+{corner_x}+{corner_y}",
           "+repage", "-strip", "-define", "png:compression-level=9", str(corner_path))
    if full_path is not None:
        magick(str(tmp), "-crop", f"{width}x{height}+{x}+{y}", "+repage",
               "-resize", "800x", "-strip", "-define", "png:compression-level=9", str(full_path))
    tmp.unlink(missing_ok=True)
    return {"corner": str(corner_path), "full": None if full_path is None else str(full_path)}

def read_ticks(pid):
    stat = Path(f"/proc/{pid}/stat").read_text()
    after = stat.rsplit(")", 1)[1].split()
    utime = int(after[11])
    stime = int(after[12])
    threads = int(after[17])
    return utime + stime, threads

def read_status(pid):
    rss_kb = None
    threads = None
    for line in Path(f"/proc/{pid}/status").read_text().splitlines():
        if line.startswith("VmRSS:"):
            rss_kb = int(line.split()[1])
        elif line.startswith("Threads:"):
            threads = int(line.split()[1])
    return rss_kb, threads

def terminate(proc, timeout=5):
    if proc is None:
        return None
    if proc.poll() is None:
        try:
            os.kill(proc.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            proc.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            try:
                os.kill(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            proc.wait(timeout=3)
    return proc.returncode

def _argv_has_marker(pid, marker):
    """True when one argv element of `pid` is exactly the stub pi path."""
    try:
        raw = Path(f"/proc/{pid}/cmdline").read_bytes()
    except OSError:
        return False
    return any(part.decode(errors="replace") == marker for part in raw.split(b"\0") if part)

def kill_pi_children(pi_path):
    """Stops only the stub pi this run started, matched by its exact path."""
    marker = str(pi_path)
    killed = []
    for entry in Path("/proc").iterdir():
        if not entry.name.isdigit() or int(entry.name) == os.getpid():
            continue
        if not _argv_has_marker(entry.name, marker):
            continue
        try:
            os.kill(int(entry.name), signal.SIGTERM)
            killed.append(int(entry.name))
        except ProcessLookupError:
            pass
    if killed:
        time.sleep(0.3)
        for pid in killed:
            if not _argv_has_marker(pid, marker):
                continue
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
    return killed

def sample_run(pid, seconds):
    samples = []
    prev_wall = time.monotonic()
    prev_ticks, _ = read_ticks(pid)
    start = prev_wall
    for index in range(1, seconds + 1):
        target = start + index
        now = time.monotonic()
        if target > now:
            time.sleep(target - now)
        now = time.monotonic()
        dt = now - prev_wall
        if sample_interval_exceeded(dt):
            raise RuntimeError(
                f"missed sampling interval at t={index}: {dt:.3f} s exceeded "
                f"{SAMPLE_INTERVAL_SECONDS:.1f} s + {SAMPLE_TOLERANCE_SECONDS:.2f} s"
            )
        ticks, stat_threads = read_ticks(pid)
        rss_kb, status_threads = read_status(pid)
        cpu_ms = (ticks - prev_ticks) * 1000.0 / CLK_TCK
        cpu_percent = cpu_ms / (dt * 1000.0) * 100.0
        samples.append({
            "t": index, "interval_seconds": round(dt, 6), "cpu_ms": round(cpu_ms, 3),
            "cpu_percent_of_one_core": round(cpu_percent, 3), "rss_kb": rss_kb,
            "threads": status_threads if status_threads is not None else stat_threads,
        })
        prev_wall = now
        prev_ticks = ticks
    return samples

def summarize_samples(samples):
    if not samples:
        return {}
    cpu = [s["cpu_percent_of_one_core"] for s in samples]
    ms = [s["cpu_ms"] for s in samples]
    rss = [s["rss_kb"] for s in samples if s["rss_kb"] is not None]
    threads = [s["threads"] for s in samples if s["threads"] is not None]
    return {
        "samples": len(samples), "mean_cpu_percent": round(statistics.mean(cpu), 3),
        "median_cpu_percent": round(statistics.median(cpu), 3),
        "mean_cpu_ms_per_s": round(statistics.mean(ms), 3),
        "median_cpu_ms_per_s": round(statistics.median(ms), 3),
        "median_rss_kb": round(statistics.median(rss), 1) if rss else None,
        "max_rss_kb": max(rss) if rss else None,
        "median_threads": round(statistics.median(threads), 1) if threads else None,
        "max_threads": max(threads) if threads else None,
    }

def run_condition(args, herdr, binary, display, out, condition, effects, repeat, index):
    enabled, treatment = CONDITIONS[condition]
    ambient = EFFECTS_OFF_AMBIENT if effects == "off" else args.ambient_style
    replay = f"{condition}-{effects}-r{repeat}"
    root = Path(f"/tmp/1384-trace-{os.getpid()}-{index:02d}")
    shutil.rmtree(root, ignore_errors=True)
    started = time.time()
    record = {
        "condition": condition, "enabled": enabled, "treatment": treatment,
        "effects": effects, "ambient_style": ambient, "motion": "system",
        "repeat": repeat, "warmup_seconds": args.warmup, "sample_seconds": args.seconds,
        "started_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(started)),
        "loadavg_at_start": Path("/proc/loadavg").read_text().strip(), "status": "running",
    }
    daemon = daemon_log = app = app_log = log_handle = pi = None
    try:
        pi = prepare_root(root)
        config_path = write_app_config(root, condition, ambient)
        record["config_file"] = str(config_path)
        denv = herdr_env(root, herdr)
        record["daemon_log"] = str(root / "server.log")
        daemon, daemon_log = start_daemon(herdr, root, denv, root / "server.log")
        snapshot = herdr_snapshot(herdr, denv)
        pane = snapshot["focused_pane_id"]
        agent = start_fake_agent(herdr, denv, pane, pi)
        record["pane_id"] = pane
        record["agent"] = {
            "kind": agent.get("agent"), "status_at_start": agent.get("agent_status"),
            "name": agent.get("name"), "transcript": "stub pi printing Working... and test lines every 0.2 s",
        }
        aenv = herdr_env(root, None, display)
        aenv["VK_DRIVER_FILES"] = str(lvp_icd())
        aenv["PATH"] = "/usr/bin:/bin:/usr/sbin:/sbin"
        app_log = root / "app.log"
        log_handle = open(app_log, "wb")  # noqa: SIM115 — closed after the app exits
        app = subprocess.Popen(
            [str(binary), "--socket", str(root / "a-client.sock")], env=aenv, cwd=root,
            stdin=subprocess.DEVNULL, stdout=log_handle, stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        record["pid"] = app.pid
        window = find_window(display, app.pid, app, app_log)
        record["window_id"] = window
        focused = focus_window(display, window)
        record["window_focused"] = focused
        if not focused:
            raise RuntimeError(
                f"the spaceport window never took focus; log: {app_log_tail(app_log)}")
        time.sleep(1.0)
        geometry = window_geometry(display, window)
        record["window_geometry"] = geometry
        wait_for_moving_transcript(display, root, app_log)
        record["moving_transcript_verified"] = True
        if args.warmup > 0:
            time.sleep(args.warmup)
        record["warmup_done_at"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
        record["samples"] = sample_run(app.pid, args.seconds)
        record["summary"] = summarize_samples(record["samples"])
        end_snapshot = herdr_snapshot(herdr, denv)
        end_agents = [a for a in end_snapshot.get("agents", []) if a.get("pane_id") == pane]
        record["agent"]["status_at_end"] = end_agents[0].get("agent_status") if end_agents else None

        shots = out / "screenshots"
        shots.mkdir(parents=True, exist_ok=True)
        corner_path = shots / f"{replay}-corner.png"
        full_path = shots / f"{condition}-{effects}-full.png" if repeat == 1 else None
        screen_w, screen_h = [int(v) for v in args.screen.split("x")[:2]]
        shots_record = capture_evidence(display, geometry, corner_path, full_path, (screen_w, screen_h))
        record["screenshots"] = {
            "corner": os.path.relpath(shots_record["corner"], out),
            "full": None if shots_record["full"] is None else os.path.relpath(shots_record["full"], out),
        }
        record["status"] = "ok"
        stop_code = terminate(app)
        record["app_exit_code"] = stop_code
        app = None
        log_handle.close()
        record["ended_at"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
        record["loadavg_at_end"] = Path("/proc/loadavg").read_text().strip()
    except Terminated as error:
        take_pending_signal()
        record["status"] = "failed"
        record["error"] = f"Terminated: {error}"
        record["terminated_signal"] = error.signum
    except Exception as error:  # noqa: BLE001 - recorded per run, raised at the end
        record["status"] = "failed"
        record["error"] = f"{type(error).__name__}: {error}"
    finally:
        with cleanup():
            if app is not None:
                record["app_exit_code"] = terminate(app)
                if record.get("app_exit_code") is not None:
                    record.setdefault("app_stopped_with", record["app_exit_code"])
            if daemon is not None:
                terminate(daemon)
            if pi is not None:
                kill_pi_children(pi)
            if daemon_log is not None:
                daemon_log.close()
            if log_handle is not None:
                log_handle.close()
            # A signal deferred during this cleanup still marks the run failed
            # below, so keep its logs too.
            if record["status"] != "ok" or _pending_signal is not None:
                try:
                    logs = out / "logs"
                    logs.mkdir(parents=True, exist_ok=True)
                    for name, path in (("app", root / "app.log"), ("herdr", root / "server.log")):
                        if path.is_file():
                            shutil.copyfile(path, logs / f"{replay}-{name}.log")
                except OSError:
                    pass
            if not args.keep_roots:
                shutil.rmtree(root, ignore_errors=True)
            else:
                record["root"] = str(root)
        pending = take_pending_signal()
        if pending is not None:
            record["status"] = "failed"
            record["error"] = f"Terminated: terminated by signal {pending}"
            record["terminated_signal"] = pending
    return record

def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n", 1)[0])
    parser.add_argument("command", nargs="?", default="run", choices=("run", "report"))
    parser.add_argument("--traces", help="existing traces.json for the report subcommand")
    parser.add_argument("--conditions", default="off,callsign,orrery,sprite")
    parser.add_argument("--effects", default="off,on", help="comma list of off,on")
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--seconds", type=int, default=60)
    parser.add_argument("--warmup", type=int, default=10)
    parser.add_argument("--out", help="output directory (run) or report.md path (report)")
    parser.add_argument("--binary", default=str(DEFAULT_BINARY))
    parser.add_argument("--herdr", help="herdr executable (default: herdr on PATH)")
    parser.add_argument("--features", default="", help="cargo features the binary was built with")
    parser.add_argument("--ambient-style", default="garden")
    parser.add_argument("--screen", default="1600x1000x24")
    parser.add_argument("--build-profile", default="release")
    parser.add_argument("--keep-roots", action="store_true")
    args = parser.parse_args(argv)
    if args.command == "report":
        if not args.traces:
            parser.error("report requires --traces TRACES_JSON")
        out_path = args.out or str(Path(args.traces).with_name("report.md"))
        stamp = regenerate_report(args.traces, out_path)
        print(f"wrote {out_path} (generated {stamp})", flush=True)
        return 0
    conditions = [value.strip() for value in args.conditions.split(",") if value.strip()]
    effects = [value.strip() for value in args.effects.split(",") if value.strip()]
    if not conditions or any(value not in CONDITIONS for value in conditions):
        parser.error(f"--conditions needs values from {sorted(CONDITIONS)}")
    if not effects or any(value not in ("off", "on") for value in effects):
        parser.error("--effects needs values from off,on")
    if args.repeats < 1 or args.seconds < 1 or args.warmup < 0:
        parser.error("--repeats and --seconds must be positive; --warmup non-negative")
    if args.screen.count("x") != 2 or not all(
        part.isdigit() for part in args.screen.split("x")
    ):
        parser.error("--screen must look like WIDTHxHEIGHTxDEPTH")
    for tool in ("xdotool", "magick"):
        if shutil.which(tool) is None:
            parser.error(f"{tool} is required")
    binary = Path(args.binary).resolve()
    if not binary.is_file():
        parser.error(f"binary not found: {binary}")
    if args.herdr:
        herdr = Path(args.herdr).resolve()
        if not herdr.is_file():
            parser.error(f"herdr not found: {herdr}")
    elif found := shutil.which("herdr"):
        herdr = Path(found).resolve()
    else:
        parser.error("herdr not found on PATH; pass --herdr PATH")
    out = Path(args.out or DEFAULT_OUT).resolve()
    (out / "screenshots").mkdir(parents=True, exist_ok=True)
    started = utc_now()
    meta = {
        "schema": "session-identity-traces/1", "started_at": started, "generated_at": started,
        "commit": git_value("rev-parse", "HEAD"),
        "branch": git_value("rev-parse", "--abbrev-ref", "HEAD"),
        "binary": {"path": binary_path_for_metadata(binary), "sha256": file_sha256(binary),
                   "build_info": read_build_info(binary)},
        "build_profile": args.build_profile, "cargo_features": " ".join(args.features.split()),
        "host": host_metadata(),
        "trace_display": {
            "server": "Xvfb", "screen": args.screen, "scale": 1.0, "refresh_hz": None,
            "vk_driver_files": str(lvp_icd()), "note": "lavapipe software Vulkan; no compositor, no vsync",
        },
        "method": {
            "measurement": "whole-process CPU time (utime+stime), VmRSS, threads at 1 Hz",
            "not_measured": ["frame paint cost", "GPU cost", "input-to-present latency", "vsync/presentation", "governor Level telemetry"],
        },
        "matrix": {
            "conditions": conditions, "effects": effects, "ambient_style_for_on": args.ambient_style,
            "repeats": args.repeats, "warmup_seconds": args.warmup, "sample_seconds": args.seconds,
        },
        "runs": [],
    }
    install_signal_handlers()
    xvfb = None
    xvfb_log = None
    exit_code = 0
    written_runs = 0
    try:
        xvfb, xvfb_log, display = start_xvfb(args.screen, out / "xvfb.log")
        print(f"trace display: Xvfb :{display} {args.screen}", flush=True)
        matrix = [(effect, condition, repeat)
                  for effect in effects
                  for condition in conditions
                  for repeat in range(1, args.repeats + 1)]
        for index, (effect, condition, repeat) in enumerate(matrix, 1):
            replay = f"{condition}-{effect}-r{repeat}"
            print(
                f"[{index}] {replay}: warmup {args.warmup}s, sample {args.seconds}s ...",
                flush=True,
            )
            record = run_condition(
                args, herdr, binary, display, out, condition, effect, repeat, index
            )
            meta["runs"].append(record)
            if record["status"] == "failed":
                print(f"[{index}] FAILED: {record.get('error')}", flush=True)
                signal_number = record.get("terminated_signal")
                exit_code = 128 + signal_number if signal_number else 1
                break
            summary = record["summary"]
            print(
                f"[{index}] {replay}: mean {summary['mean_cpu_percent']:.2f}% "
                f"median {summary['median_cpu_percent']:.2f}% RSS "
                f"{summary['median_rss_kb'] / 1024:.1f} MiB threads "
                f"{summary['median_threads']:.0f}",
                flush=True,
            )
            write_outputs(out, meta)
            written_runs = len(meta["runs"])
    except Terminated as error:
        take_pending_signal()
        print(f"terminated by signal {error.signum}", flush=True)
        if exit_code == 0:
            exit_code = 128 + error.signum
    finally:
        with cleanup():
            if xvfb is not None:
                terminate(xvfb)
            if xvfb_log is not None:
                xvfb_log.close()
        pending = take_pending_signal()
        if pending is not None and exit_code == 0:
            exit_code = 128 + pending
        if exit_code != 0 or written_runs != len(meta["runs"]):
            try:
                write_outputs(out, meta)
            except Terminated as error:
                if exit_code == 0:
                    exit_code = 128 + error.signum
    if exit_code == 0:
        print(f"wrote {out / 'traces.json'} and {out / 'report.md'}", flush=True)
    return exit_code


if __name__ == "__main__":
    sys.exit(main())
