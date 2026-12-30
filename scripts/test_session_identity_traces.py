#!/usr/bin/env python3
"""Tests for scripts/session-identity-traces.py.

    python3 scripts/test_session_identity_traces.py
    PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_session_identity_traces

Sampling is driven by a fake clock and /proc reads are stubbed. The signal and
daemon-startup tests spawn a real process and wait on its start or exit (with a
timeout only to fail a stuck run); no test waits for a timer to elapse.
"""

import contextlib
import importlib.util
import io
import os
import select
import signal
import subprocess
import sys
import tempfile
import time as real_time
import types
import unittest
from pathlib import Path
from unittest import mock

# Loading the hyphenated script as a module would leave a __pycache__ beside it.
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
SPEC = importlib.util.spec_from_file_location(
    "session_identity_traces", Path(__file__).with_name("session-identity-traces.py")
)
assert SPEC and SPEC.loader
traces = importlib.util.module_from_spec(SPEC)
sys.modules["session_identity_traces"] = traces
SPEC.loader.exec_module(traces)


class FakeTime:
    """A clock that answers from a script and never sleeps."""

    def __init__(self, values):
        self.values = list(values)
        self.index = 0
        self.slept = []

    def monotonic(self):
        if self.index >= len(self.values):
            raise AssertionError("FakeTime ran out of values")
        value = self.values[self.index]
        self.index += 1
        return value

    def sleep(self, seconds):
        self.slept.append(round(seconds, 3))


class FakeProc:
    """A started child that was never really started."""

    def __init__(self, pid=999999):
        self.pid = pid
        self.returncode = 0

    def poll(self):
        return self.returncode


class FakeLog:
    def __init__(self):
        self.closed = False

    def close(self):
        self.closed = True


class SampleIntervalTest(unittest.TestCase):
    def test_within_tolerance_is_accepted(self):
        self.assertFalse(traces.sample_interval_exceeded(1.0))
        self.assertFalse(traces.sample_interval_exceeded(0.9))
        self.assertFalse(traces.sample_interval_exceeded(1.25))

    def test_past_tolerance_is_rejected(self):
        self.assertTrue(traces.sample_interval_exceeded(1.2501))
        self.assertTrue(traces.sample_interval_exceeded(1.7))
        self.assertTrue(traces.sample_interval_exceeded(2.0, tolerance=0.1))

    def _run(self, clock, ticks, seconds=2, status=(2048, 7)):
        ticks_iter = iter(ticks)
        with mock.patch.object(traces, "time", clock), \
                mock.patch.object(traces, "read_ticks", lambda _pid: next(ticks_iter)), \
                mock.patch.object(traces, "read_status", lambda _pid: status):
            return traces.sample_run(1234, seconds)

    def test_normal_samples_record_cpu_memory_and_sleeps(self):
        clock = FakeTime([0.0, 0.0, 1.0, 1.0, 2.0])
        samples = self._run(clock, [(100, 4), (250, 5), (400, 6)])
        self.assertEqual([s["t"] for s in samples], [1, 2])
        self.assertEqual([s["interval_seconds"] for s in samples], [1.0, 1.0])
        self.assertEqual(samples[0]["rss_kb"], 2048)
        self.assertEqual(samples[0]["threads"], 7)
        expected_cpu_ms = (250 - 100) * 1000.0 / traces.CLK_TCK
        self.assertAlmostEqual(samples[0]["cpu_ms"], round(expected_cpu_ms, 3), places=3)
        self.assertEqual(clock.slept, [1.0, 1.0])

    def test_late_wake_within_tolerance_catches_up(self):
        clock = FakeTime([0.0, 0.0, 1.2, 1.2, 2.0])
        samples = self._run(clock, [(100, 4), (250, 5), (400, 6)])
        self.assertEqual([s["interval_seconds"] for s in samples], [1.2, 0.8])
        self.assertEqual(clock.slept, [1.0, 0.8])
        expected = (250 - 100) * 1000.0 / traces.CLK_TCK / (1.2 * 1000.0) * 100.0
        self.assertAlmostEqual(samples[0]["cpu_percent_of_one_core"], round(expected, 3), places=3)

    def test_wake_already_past_target_does_not_sleep(self):
        clock = FakeTime([0.0, 1.1, 1.15])
        samples = self._run(clock, [(100, 4), (150, 4)], seconds=1)
        self.assertEqual(len(samples), 1)
        self.assertEqual(samples[0]["interval_seconds"], 1.15)
        self.assertEqual(clock.slept, [])

    def test_missed_interval_fails_the_run(self):
        clock = FakeTime([0.0, 0.0, 1.0, 1.0, 2.7])
        ticks = iter([(100, 4), (100, 4), (100, 4)])
        with mock.patch.object(traces, "time", clock), \
                mock.patch.object(traces, "read_ticks", lambda _pid: next(ticks)), \
                mock.patch.object(traces, "read_status", lambda _pid: (2048, 7)), \
                self.assertRaises(RuntimeError) as caught:
            traces.sample_run(1234, 2)
        self.assertIn("missed sampling interval", str(caught.exception))
        self.assertIn("t=2", str(caught.exception))


class SignalTest(unittest.TestCase):
    def setUp(self):
        traces._pending_signal = None
        traces._cleanup_depth = 0

    def tearDown(self):
        traces._pending_signal = None
        traces._cleanup_depth = 0

    def test_terminated_carries_the_signal_number(self):
        error = traces.Terminated(signal.SIGTERM)
        self.assertEqual(error.signum, signal.SIGTERM)
        self.assertIn("15", str(error))

    def test_handler_raises_at_the_top_level_and_defers_during_cleanup(self):
        before = (signal.getsignal(signal.SIGTERM), signal.getsignal(signal.SIGINT))
        try:
            traces.install_signal_handlers()
            handler = signal.getsignal(signal.SIGTERM)
            with self.assertRaises(traces.Terminated) as caught:
                handler(signal.SIGTERM, None)
            self.assertEqual(caught.exception.signum, signal.SIGTERM)
            self.assertEqual(traces.take_pending_signal(), signal.SIGTERM)
            self.assertIsNone(traces.take_pending_signal())
            with traces.cleanup():
                self.assertIsNone(handler(signal.SIGINT, None))
            self.assertEqual(traces._cleanup_depth, 0)
            self.assertEqual(traces.take_pending_signal(), signal.SIGINT)
            # Reinstalling clears a pending signal left by an earlier run.
            with traces.cleanup():
                handler(signal.SIGTERM, None)
            traces.install_signal_handlers()
            self.assertIsNone(traces.take_pending_signal())
        finally:
            signal.signal(signal.SIGTERM, before[0])
            signal.signal(signal.SIGINT, before[1])

    def test_sigterm_runs_cleanup_and_sets_the_exit_code(self):
        script = (
            "import importlib.util, subprocess, sys, time\n"
            "from pathlib import Path\n"
            "module_path = Path(sys.argv[1]).resolve()\n"
            "sys.path.insert(0, str(module_path.parent))\n"
            "spec = importlib.util.spec_from_file_location('traces', module_path)\n"
            "traces = importlib.util.module_from_spec(spec)\n"
            "spec.loader.exec_module(traces)\n"
            "traces.install_signal_handlers()\n"
            "child = subprocess.Popen(['sleep', '30'], start_new_session=True)\n"
            "print(child.pid, flush=True)\n"
            "try:\n"
            "    while True:\n"
            "        time.sleep(0.02)\n"
            "except traces.Terminated as error:\n"
            "    with traces.cleanup():\n"
            "        traces.terminate(child)\n"
            "    sys.exit(128 + error.signum)\n"
        )
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
        proc = subprocess.Popen(
            [sys.executable, "-c", script, str(Path(__file__).with_name("session-identity-traces.py"))],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env,
        )
        try:
            ready, _, _ = select.select([proc.stdout], [], [], 10)
            self.assertTrue(ready, "the child did not report its pid")
            line = proc.stdout.readline().strip()
            if not line:
                self.fail(f"child exited before reporting a pid: {proc.stderr.read()}")
            child_pid = int(line)
            os.kill(proc.pid, signal.SIGTERM)
            self.assertEqual(proc.wait(timeout=10), 143)
            with self.assertRaises(ProcessLookupError):
                os.kill(child_pid, 0)
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait(timeout=5)
            proc.stdout.close()
            proc.stderr.close()


class DaemonStartupTest(unittest.TestCase):
    def test_timeout_stops_the_daemon_it_started(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            pid_file = root / "pid"
            fake_herdr = root / "herdr"
            fake_herdr.write_text(
                "#!/bin/sh\necho $$ > \"$FAKE_PID_FILE\"\nexec sleep 30\n")
            fake_herdr.chmod(0o755)
            env = dict(os.environ, FAKE_PID_FILE=str(pid_file))

            class WaitsForChild:
                """Reports the deadline as passed once the fake daemon wrote its pid."""

                def __init__(self):
                    self.calls = 0

                def monotonic(self):
                    self.calls += 1
                    if self.calls == 1:
                        return 0.0  # start_daemon sets its deadline 20 s ahead
                    if self.calls > 500 or pid_file.exists():
                        return 25.0
                    return 0.0

                def sleep(self, _seconds):
                    real_time.sleep(0.002)  # lets the fake daemon start; bounded by the call cap

            with mock.patch.object(traces, "time", WaitsForChild()), \
                    self.assertRaises(TimeoutError):
                traces.start_daemon(fake_herdr, root, env, root / "server.log")
            pid = int(pid_file.read_text().strip())
            # terminate() waited the child it started, so nothing is left alive.
            with self.assertRaises(ProcessLookupError):
                os.kill(pid, 0)
            self.assertTrue((root / "server.log").exists())


class RunConditionTest(unittest.TestCase):
    def setUp(self):
        traces._pending_signal = None
        traces._cleanup_depth = 0

    def _run(self, tmp, *, focus=False, moving_error=None, pending_during_cleanup=None):
        out = tmp / "out"
        (out / "screenshots").mkdir(parents=True, exist_ok=True)
        args = types.SimpleNamespace(
            keep_roots=False, warmup=0, seconds=1, screen="1600x1000x24",
            ambient_style="garden",
        )
        seen = {}

        def fake_prepare_root(path):
            seen["root"] = path
            path.mkdir(parents=True, exist_ok=True)
            (path / "bin").mkdir(exist_ok=True)
            return path / "bin" / "pi"

        daemon_log = FakeLog()
        app_log_handle = {}

        def fake_popen(*_args, **_kwargs):
            app_log_handle["proc"] = FakeProc()
            return app_log_handle["proc"]

        def fake_moving(*_args, **_kwargs):
            if moving_error is not None:
                raise moving_error
            return True

        def fake_terminate(proc, timeout=5):
            if pending_during_cleanup is not None:
                traces._pending_signal = pending_during_cleanup
            return 0

        patches = [
            mock.patch.object(traces, "prepare_root", fake_prepare_root),
            mock.patch.object(traces, "write_app_config", lambda root, *_a: root / "config.local.toml"),
            mock.patch.object(traces, "herdr_env", lambda *_a, **_k: {}),
            mock.patch.object(traces, "start_daemon", lambda *_a, **_k: (FakeProc(), daemon_log)),
            mock.patch.object(traces, "herdr_snapshot", lambda *_a, **_k: {"focused_pane_id": "w1:p1"}),
            mock.patch.object(traces, "start_fake_agent",
                              lambda *_a, **_k: {"agent": "pi", "agent_status": "working", "name": "stub"}),
            mock.patch.object(traces, "lvp_icd", lambda: Path("/tmp/lvp.json")),
            mock.patch.object(traces.subprocess, "Popen", fake_popen),
            mock.patch.object(traces, "find_window", lambda *_a, **_k: "win-1"),
            mock.patch.object(traces, "focus_window", lambda *_a, **_k: focus),
            mock.patch.object(traces, "window_geometry",
                              lambda *_a, **_k: {"X": 0, "Y": 0, "WIDTH": 100, "HEIGHT": 100}),
            mock.patch.object(traces, "wait_for_moving_transcript", fake_moving),
            mock.patch.object(traces.time, "sleep", lambda _seconds: None),
            mock.patch.object(traces, "sample_run", lambda *_a, **_k: []),
            mock.patch.object(traces, "capture_evidence",
                              lambda *_a, **_k: {
                                  "corner": str(out / "screenshots" / "c.png"),
                                  "full": None,
                              }),
            mock.patch.object(traces, "terminate", fake_terminate),
            mock.patch.object(traces, "kill_pi_children", lambda pi: []),
        ]
        with contextlib.ExitStack() as stack:
            for patch in patches:
                stack.enter_context(patch)
            record = traces.run_condition(
                args, Path("/fake/herdr"), Path("/fake/binary"), 99, out,
                "off", "off", 1, 1,
            )
        return record, out, seen["root"], daemon_log

    def test_unfocused_window_fails_the_run_and_keeps_its_logs(self):
        with tempfile.TemporaryDirectory() as tmp:
            record, out, root, daemon_log = self._run(Path(tmp), focus=False)
            self.assertEqual(record["status"], "failed")
            self.assertIs(record["window_focused"], False)
            self.assertIn("never took focus", record["error"])
            self.assertTrue(daemon_log.closed)
            self.assertFalse(root.exists())
            self.assertTrue((out / "logs" / "off-off-r1-app.log").exists())

    def test_terminated_run_records_the_signal_and_still_cleans_up(self):
        with tempfile.TemporaryDirectory() as tmp:
            record, out, root, daemon_log = self._run(
                Path(tmp), focus=True, moving_error=traces.Terminated(signal.SIGTERM))
            self.assertEqual(record["status"], "failed")
            self.assertEqual(record["terminated_signal"], signal.SIGTERM)
            self.assertIn("Terminated", record["error"])
            self.assertTrue(daemon_log.closed)
            self.assertFalse(root.exists())
            self.assertTrue((out / "logs" / "off-off-r1-app.log").exists())

    def test_signal_deferred_during_cleanup_marks_the_run_failed(self):
        with tempfile.TemporaryDirectory() as tmp:
            record, out, root, daemon_log = self._run(
                Path(tmp), focus=True, pending_during_cleanup=signal.SIGTERM)
            self.assertEqual(record["status"], "failed")
            self.assertEqual(record["terminated_signal"], signal.SIGTERM)
            self.assertIn("terminated by signal 15", record["error"])
            self.assertTrue(daemon_log.closed)
            self.assertFalse(root.exists())
            self.assertTrue((out / "logs" / "off-off-r1-app.log").exists())


class MainTest(unittest.TestCase):
    def setUp(self):
        traces._pending_signal = None
        traces._cleanup_depth = 0

    def _main(self, tmp, *, start_xvfb, run_condition):
        fake_binary = Path(tmp) / "spaceport"
        fake_binary.write_text("")
        fake_herdr = Path(tmp) / "herdr"
        fake_herdr.write_text("")
        out = Path(tmp) / "out"
        out.mkdir(exist_ok=True)
        written = []
        patches = [
            mock.patch.object(traces, "install_signal_handlers", lambda: None),
            mock.patch.object(traces.shutil, "which", lambda tool: f"/usr/bin/{tool}"),
            mock.patch.object(traces, "git_value", lambda *_a: "stub"),
            mock.patch.object(traces, "file_sha256", lambda *_a: "00"),
            mock.patch.object(traces, "read_build_info", lambda *_a: "stub"),
            mock.patch.object(traces, "host_metadata", dict),
            mock.patch.object(traces, "lvp_icd", lambda: Path("/tmp/lvp.json")),
            mock.patch.object(traces, "start_xvfb", start_xvfb),
            mock.patch.object(traces, "run_condition", run_condition),
            mock.patch.object(traces, "terminate", lambda proc, timeout=5: 0),
            mock.patch.object(traces, "write_outputs", lambda path, meta: written.append(meta)),
        ]
        with contextlib.ExitStack() as stack:
            for patch in patches:
                stack.enter_context(patch)
            with contextlib.redirect_stdout(io.StringIO()):
                code = traces.main([
                    "--binary", str(fake_binary), "--herdr", str(fake_herdr),
                    "--out", str(out), "--conditions", "off", "--effects", "off",
                    "--repeats", "1", "--seconds", "1", "--warmup", "0",
                ])
        return code, written

    def test_terminated_record_exits_143_and_is_recorded(self):
        record = {
            "condition": "off", "effects": "off", "repeat": 1, "status": "failed",
            "error": "Terminated: terminated by signal 15", "terminated_signal": 15,
        }
        xvfb = (FakeProc(), FakeLog(), 99)
        with tempfile.TemporaryDirectory() as tmp:
            code, written = self._main(
                tmp, start_xvfb=lambda *_a: xvfb, run_condition=lambda *_a: dict(record))
        self.assertEqual(code, 143)
        self.assertTrue(written)
        self.assertEqual(written[-1]["runs"][-1]["terminated_signal"], 15)

    def test_signal_before_the_loop_writes_outputs_and_exits_143(self):
        def raising(*_a):
            raise traces.Terminated(signal.SIGTERM)

        code, written = self._main_raise(raising)
        self.assertEqual(code, 143)
        self.assertTrue(written)
        self.assertEqual(written[-1]["runs"], [])

    def test_ok_run_returns_0_and_writes_once(self):
        record = {
            "condition": "off", "effects": "off", "repeat": 1, "status": "ok",
            "summary": {"mean_cpu_percent": 1.0, "median_cpu_percent": 1.0,
                        "median_rss_kb": 1024.0, "median_threads": 2.0},
        }
        xvfb = (FakeProc(), FakeLog(), 99)
        with tempfile.TemporaryDirectory() as tmp:
            code, written = self._main(
                tmp, start_xvfb=lambda *_a: xvfb, run_condition=lambda *_a: dict(record))
        self.assertEqual(code, 0)
        self.assertEqual(len(written), 1)

    def test_signal_during_xvfb_cleanup_exits_143(self):
        class SignalLog(FakeLog):
            def close(self):
                super().close()
                traces._pending_signal = signal.SIGTERM

        record = {
            "condition": "off", "effects": "off", "repeat": 1, "status": "ok",
            "summary": {"mean_cpu_percent": 1.0, "median_cpu_percent": 1.0,
                        "median_rss_kb": 1024.0, "median_threads": 2.0},
        }
        xvfb = (FakeProc(), SignalLog(), 99)
        with tempfile.TemporaryDirectory() as tmp:
            code, written = self._main(
                tmp, start_xvfb=lambda *_a: xvfb, run_condition=lambda *_a: dict(record))
        self.assertEqual(code, 143)
        self.assertTrue(written)

    def _main_raise(self, start_xvfb):
        # start_xvfb raising leaves xvfb as None, so the finally needs no handle.
        def unused_run(*_args):
            return {}

        with tempfile.TemporaryDirectory() as tmp:
            return self._main(tmp, start_xvfb=start_xvfb, run_condition=unused_run)


if __name__ == "__main__":
    unittest.main()
