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

CLK_TCK = os.sysconf("SC_CLK_TCK")
REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_BINARY = REPO_ROOT / "target-1384" / "release" / "spaceport"
DEFAULT_OUT = REPO_ROOT / "docs/spaceport/evidence/session-identity-pilot/traces-20261230"
LVP_ICD_CANDIDATES = (
    Path("/usr/share/vulkan/icd.d/lvp_icd.x86_64.json"),
    Path("/usr/share/vulkan/icd.d/lvp_icd.json"),
)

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
    daemon_env = dict(env)
    daemon_env["XDG_CONFIG_HOME"] = str(root / "server")
    daemon_env["XDG_STATE_HOME"] = str(root / "server" / "state")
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
    proc = subprocess.Popen(
        [xvfb, "-displayfd", "1", "-screen", "0", screen, "-dpi", "96",
         "-nolisten", "tcp", "-noreset", "-ac"],
        stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=log, start_new_session=True)
    import select

    ready, _, _ = select.select([proc.stdout], [], [], 15)
    if not ready:
        terminate(proc)
        raise TimeoutError("Xvfb did not report a display number")
    line = proc.stdout.readline().decode().strip()
    if not line:
        terminate(proc)
        raise RuntimeError("Xvfb exited before reporting a display number")
    return proc, log, int(line)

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

def kill_pi_children(pi_path):
    """Stops only the stub pi this run started, matched by its exact path."""
    marker = str(pi_path)
    killed = []
    for entry in Path("/proc").iterdir():
        if not entry.name.isdigit() or int(entry.name) == os.getpid():
            continue
        try:
            cmdline = (entry / "cmdline").read_bytes().replace(b"\0", b" ").decode(errors="replace")
        except OSError:
            continue
        if marker in cmdline:
            try:
                os.kill(int(entry.name), signal.SIGTERM)
                killed.append(int(entry.name))
            except ProcessLookupError:
                pass
    if killed:
        time.sleep(0.3)
        for pid in killed:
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
        ticks, stat_threads = read_ticks(pid)
        rss_kb, status_threads = read_status(pid)
        dt = now - prev_wall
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
        record["window_focused"] = focus_window(display, window)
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
    except Exception as error:  # noqa: BLE001 - recorded per run, raised at the end
        record["status"] = "failed"
        record["error"] = f"{type(error).__name__}: {error}"
        try:
            logs = out / "logs"
            logs.mkdir(parents=True, exist_ok=True)
            for name, path in (("app", root / "app.log"), ("herdr", root / "server.log")):
                if path.is_file():
                    shutil.copyfile(path, logs / f"{replay}-{name}.log")
        except OSError:
            pass
    finally:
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
        if not args.keep_roots:
            shutil.rmtree(root, ignore_errors=True)
        else:
            record["root"] = str(root)
    return record

def aggregate(runs, effects, condition):
    group = [r for r in runs if r["effects"] == effects and r["condition"] == condition and r["status"] == "ok"]
    samples = [s for run in group for s in run.get("samples", [])]
    if not samples:
        return None
    cpu = [s["cpu_percent_of_one_core"] for s in samples]
    ms = [s["cpu_ms"] for s in samples]
    rss = [s["rss_kb"] for s in samples if s["rss_kb"] is not None]
    threads = [s["threads"] for s in samples if s["threads"] is not None]
    return {
        "runs": len(group), "samples": len(samples),
        "mean_cpu_percent": statistics.mean(cpu), "median_cpu_percent": statistics.median(cpu),
        "mean_cpu_ms_per_s": statistics.mean(ms), "median_cpu_ms_per_s": statistics.median(ms),
        "median_rss_kb": statistics.median(rss) if rss else None,
        "median_threads": statistics.median(threads) if threads else None,
    }

def fmt(value, digits=2, suffix=""):
    if value is None:
        return "—"
    return f"{value:.{digits}f}{suffix}"

def build_report(meta):
    runs, host, trace, matrix = meta["runs"], meta["host"], meta["trace_display"], meta["matrix"]
    desktop = host.get("host_desktop_display")
    desktop_text = " | ".join(
        line.strip() for line in desktop["outputs"].splitlines()[:8]
    ) if desktop else "not queried"
    ok_runs = sum(1 for r in runs if r["status"] == "ok")
    focused = sum(1 for r in runs if r.get("window_focused"))
    moving = sum(1 for r in runs if r.get("moving_transcript_verified"))
    working_end = sum(
        1 for r in runs if (r.get("agent") or {}).get("status_at_end") == "working"
    )
    memory = f"{host['memory_total_kb'] / 1024 / 1024:.1f} GiB" if host.get("memory_total_kb") else "—"
    features = meta.get("cargo_features") or ""
    feature_line = f"- Features: `{features}`" if features else "- Features: —"
    drift_means = [
        f"{run['summary']['mean_cpu_percent']:.2f}"
        for run in runs
        if run["condition"] == "orrery" and run["effects"] == "off" and run.get("summary")
    ]
    drift_text = " → ".join(drift_means) if drift_means else "not recorded"
    lines = [
        "# Session identity MT-02 — Linux process-cost trace",
        "",
        f"Generated {meta['generated_at']} by `scripts/session-identity-traces.py`.",
        "",
        "**What this is:** a Linux whole-process cost trace for issue #1384. The repository's native",
        "`--performance-test` harness refuses Linux and `Window::render_to_image()` is unimplemented",
        "there, so this measures the `spaceport` GUI process's CPU time (`utime+stime` from",
        "`/proc/<pid>/stat`), VmRSS and thread count at 1 Hz. It is **not** a per-frame, GPU, or",
        "input-latency measurement and it does not observe the MT-02 governor's `Level`.",
        "",
        "## Metadata",
        "",
        f"- Commit: `{meta['commit']}` (branch `{meta['branch']}`), built at {meta['build_profile']}",
        f"- Started: `{meta.get('started_at') or '—'}`; report generated: `{meta['generated_at']}`",
        f"- Binary: `{meta['binary']['path']}` (sha256 `{meta['binary']['sha256']}`)",
        f"- Build info: `{meta['binary']['build_info'].replace(chr(10), '; ')}`",
        feature_line,
        f"- CPU: {host['cpu_model']} ({host['cpu_threads']} logical threads); memory {memory}",
        f"- Kernel/OS: {host['kernel']}; {host['os']}",
        f"- GPU: {host['gpu'] or '—'}; monospace font: {host['monospace_font'] or '—'}",
        f"- Load average at trace start: {host.get('loadavg_at_start') or '—'}",
        f"- Host desktop (niri, not the trace display): {desktop_text}",
        (
            f"- Trace display: {trace['server']} {trace['screen']} 24-bit, "
            f"scale {trace['scale']}, "
            f"refresh {trace['refresh_hz'] or 'none (Xvfb virtual, no vsync)'}"
        ),
        f"- Vulkan driver: `{trace['vk_driver_files']}` (lavapipe, software)",
        (
            f"- Matrix: conditions {matrix['conditions']}; effects {matrix['effects']} "
            f"(on style `{matrix['ambient_style_for_on']}`); repeats {matrix['repeats']}; "
            f"warm-up {matrix['warmup_seconds']} s; sample {matrix['sample_seconds']} s"
        ),
        (
            "- Condition choice: Sprite (04), chosen as the fourth condition — Silk (05) is "
            "also implemented and was not traced in this run"
        ),
        f"- Runs recorded: {len(runs)}; ok: {ok_runs}",
        (
            f"- Verification: window focused {focused}/{len(runs)}; moving transcript "
            f"{moving}/{len(runs)}; agent Working at sample end {working_end}/{len(runs)}"
        ),
        "",
        "## Method",
        "",
        "Each run used a fresh throwaway root under `/tmp/1384-trace-*` for `HOME`, `XDG_*`, the",
        "disposable Herdr config/socket, and a stub `pi` executable.",
        "",
        "```sh",
        "# 1. Disposable Herdr daemon",
        "HOME=$ROOT/home XDG_CONFIG_HOME=$ROOT/config HERDR_CONFIG_PATH=$ROOT/config.toml \\",
        "  HERDR_SOCKET_PATH=$ROOT/a.sock HERDR_CLIENT_SOCKET_PATH=$ROOT/a-client.sock \\",
        "  PATH=$ROOT/bin:/usr/bin:/bin herdr server",
        "herdr pane run w1:p1 $ROOT/bin/pi   # prints Working... + test lines every 0.2 s",
        "",
        "# 2. Xvfb + Spaceport GUI",
        "Xvfb -displayfd 1 -screen 0 " + trace["screen"] + " -dpi 96 -nolisten tcp -noreset -ac",
        "DISPLAY=:N VK_DRIVER_FILES=" + trace["vk_driver_files"] + " \\",
        "  HOME=$ROOT/home XDG_CONFIG_HOME=$ROOT/config ... \\",
        "  target-1384/release/spaceport --socket $ROOT/a-client.sock",
        "```",
        "",
        "`config.local.toml` under the throwaway root set `[session_identity]`",
        "`enabled`/`treatment`/`motion = \"system\"` and `[sidebar] ambient`.",
        "After the window appeared and was focused with `xdotool windowfocus`, two root screenshots",
        "0.5 s apart had to differ (moving busy transcript) before warm-up. Each run then recorded",
        "`/proc/<pid>/stat` and `/proc/<pid>/status` once a second, captured a 420x140 corner crop",
        "and (first repeat) an 800 px full-window frame, and terminated only its own children.",
        "",
        "## Results",
        "",
        "CPU is percent of one core (100% = 1000 ms/s; the GUI is multi-threaded, so it can exceed",
        "100%). Each row aggregates the 1 Hz samples of every completed repeat in that group.",
        "",
    ]
    for effect in matrix["effects"]:
        lines += [
            f"### Sidebar ambient effects: {effect}",
            "",
            (
                "| Condition | Runs | Samples | Mean CPU % | Median CPU % | Δ mean vs off (pp) | "
                "Δ median vs off (pp) | Mean CPU ms/s | RSS median MiB | Threads median |"
            ),
            "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
        ]
        baseline = aggregate(runs, effect, "off")
        for condition in matrix["conditions"]:
            agg = aggregate(runs, effect, condition)
            if agg is None:
                continue
            delta_mean = delta_median = None
            if baseline is not None and condition != "off":
                delta_mean = agg["mean_cpu_percent"] - baseline["mean_cpu_percent"]
                delta_median = agg["median_cpu_percent"] - baseline["median_cpu_percent"]
            rss_mib = fmt(agg["median_rss_kb"] / 1024) if agg["median_rss_kb"] else "—"
            lines.append(
                f"| {condition} | {agg['runs']} | {agg['samples']} | "
                f"{fmt(agg['mean_cpu_percent'])} | {fmt(agg['median_cpu_percent'])} | "
                f"{fmt(delta_mean)} | {fmt(delta_median)} | {fmt(agg['mean_cpu_ms_per_s'])} | "
                f"{rss_mib} | {fmt(agg['median_threads'], 1)} |"
            )
        lines.append("")
    lines += [
        "### Per-run summary",
        "",
        "| Condition | Effects | Repeat | Status | Mean CPU % | Median CPU % | RSS median MiB | Threads median |",
        "| --- | --- | ---: | --- | ---: | ---: | ---: | ---: |",
    ]
    for run in runs:
        summary = run.get("summary") or {}
        rss_mib = fmt(summary["median_rss_kb"] / 1024) if summary.get("median_rss_kb") else "—"
        lines.append(
            f"| {run['condition']} | {run['effects']} | {run['repeat']} | {run['status']} | "
            f"{fmt(summary.get('mean_cpu_percent'))} | {fmt(summary.get('median_cpu_percent'))} | "
            f"{rss_mib} | {fmt(summary.get('median_threads'), 1)} |"
        )
    lines += [
        "",
        "## Evidence images",
        "",
        "Every run's 420x140 corner crop is `screenshots/<condition>-<effects>-r<repeat>-corner.png`;",
        "the first repeat of each condition/effects pair also has an 800 px full-window frame named",
        "`screenshots/<condition>-<effects>-full.png`. Paths are in `traces.json`.",
        "`verification/animation-check.md`, when present, records a one-off focused Working",
        "check that Orrery and Sprite art moved between two crops 0.5 s apart while Callsign did not.",
        "",
        "## What was NOT measured, and why",
        "",
        "- **Frame paint p50/p95, per-frame budgets, GPU cost and input-to-present latency:** the native",
        "  `--performance-test` driver refuses Linux (`UnsupportedPerformancePlatform` in",
        "  `crates/spaceport-gpui/src/cli.rs`), `tests/performance_gui.rs` is macOS/Windows-only, and",
        "  `Window::render_to_image()` is unimplemented on Linux. `magick import` captures pixels but",
        "  gives no frame timing. Process CPU is not a per-frame budget and must not be read as one.",
        "- **Governor `Level` telemetry:** the MT-02 rungs (`Full`, `NoTrail`, `SlowCadence`, `Frozen`,",
        "  `Opaque`) are not emitted by the live binary. `identity_level()` is `#[cfg(test)]` only and",
        "  `Governor::observe` writes no log/counter. Unit and window governor tests are the only Level",
        "  evidence; this trace cannot say which rung was active.",
        "- **Hardware GPU / real display:** this trace ran under Xvfb at scale 1.0 with lavapipe",
        "  software Vulkan and no compositor vsync, not on the host's Intel Iris Xe / niri",
        "  2160x1350@59.744 Hz logical 1440x900 scale 1.5 desktop. The host desktop was queried for",
        "  metadata only and not used for the runs.",
        "- **Real agent session:** the Working focused agent is a stub `pi` script in a disposable",
        "  daemon printing `Working...` plus synthetic test lines every 0.2 s. It makes the focused",
        "  pane animate and keeps the transcript busy, but it is not a real coding-agent session or",
        "  its tool workload.",
        "- **Attribution inside the process:** whole-process CPU includes terminal painting, sidebar",
        "  rows, ambient effects, identity art, daemon-event handling and diagnostics. Deltas against",
        "  the same-effects `off` row are whole-process deltas, not the badge's isolated cost.",
        "- **Statistical strength and shared-machine noise:** three 60 s repeats per cell on one",
        "  busy developer machine is a rough comparison, not a confidence interval or a cross-machine",
        "  guarantee. The host carried other desktop and agent workloads (load average at start is",
        "  recorded above), and repeat-to-repeat spread reached tens of percentage points of one",
        f"  core (Orrery/off run means: {drift_text}%). The run order was fixed (effects → conditions →",
        "  repeats), not interleaved or randomised, so per-cell drift is possible. A single negative delta",
        "  (Callsign with effects on) is noise, not a saving; trust only large, repeatable differences.",
        "- **Screenshots as evidence:** the corner and full frames show the window, badge and moving",
        "  transcript existed per condition; they are not automated pixel diffs or a treatment",
        "  recognition test.",
        "",
        "## What a native macOS/Windows or GPU runner still needs",
        "",
        "For the PRD §24 MT-02 rows this trace cannot produce:",
        "",
        "- A native perf fixture that drives the real identity treatments and sidebar ambient effects",
        "  through the existing AppKit/Win32 event adapters and reports CPU paint p50/p95 per frame",
        "  next to GPU/present cost.",
        "- A Linux-capable frame-timing or `render_to_image()` path (or a macOS/Windows runner with",
        "  the real GPU and display) for frame, GPU and input-to-present latency rows.",
        "- Live governor `Level` observability (a debug-only log or counter around `Governor::observe`)",
        "  so the degradation order can be observed under real load, not only in unit/window tests.",
        "- A real display/scale/refresh and hardware GPU run (on tinyboi's niri session or another",
        "  desk) so scale 1.5, 59.744 Hz and the Intel GPU are represented in the evidence.",
        "",
    ]
    return "\n".join(lines) + "\n"

def write_outputs(out, meta):
    meta["generated_at"] = utc_now()
    (out / "traces.json").write_text(json.dumps(meta, indent=2) + "\n")
    (out / "report.md").write_text(build_report(meta))

def regenerate_report(traces_path, out_path):
    meta = json.loads(Path(traces_path).read_text())
    meta["generated_at"] = utc_now()
    out = Path(out_path)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(build_report(meta))
    return meta["generated_at"]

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
    xvfb = None
    xvfb_log = None
    try:
        xvfb, xvfb_log, display = start_xvfb(args.screen, out / "xvfb.log")
        print(f"trace display: Xvfb :{display} {args.screen}", flush=True)
        index = 0
        for effect in effects:
            for condition in conditions:
                for repeat in range(1, args.repeats + 1):
                    index += 1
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
                        write_outputs(out, meta)
                        return 1
                    summary = record["summary"]
                    print(
                        f"[{index}] {replay}: mean {summary['mean_cpu_percent']:.2f}% "
                        f"median {summary['median_cpu_percent']:.2f}% RSS "
                        f"{summary['median_rss_kb'] / 1024:.1f} MiB threads "
                        f"{summary['median_threads']:.0f}",
                        flush=True,
                    )
                    write_outputs(out, meta)
    finally:
        if xvfb is not None:
            terminate(xvfb)
        if xvfb_log is not None:
            xvfb_log.close()
    write_outputs(out, meta)
    print(f"wrote {out / 'traces.json'} and {out / 'report.md'}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
