#!/usr/bin/env python3
"""Render the MT-02 session-identity trace report (issue #1384).

Split from scripts/session-identity-traces.py so each script stays under the
1,000-line source ceiling. Pure report formatting: it reads a traces.json
metadata dict and writes traces.json plus report.md; it starts no process and
touches no network.

    python3 scripts/session-identity-traces.py report \
      --traces traces.json --out report.md
"""

from __future__ import annotations

import json
import statistics
import time
from pathlib import Path


def utc_now():
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())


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
