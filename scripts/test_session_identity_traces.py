#!/usr/bin/env python3
"""Tests for scripts/session-identity-traces.py.

    python3 scripts/test_session_identity_traces.py
    PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_session_identity_traces

Nothing here waits on a wall clock or starts a client: sampling is driven by a
fake clock, /proc reads are stubbed, and the daemon startup-timeout test uses a
fake `herdr` script that only sleeps.
"""

import importlib.util
import os
import signal
import subprocess
import sys
import tempfile
import time as real_time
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
        self.slept = []

    def monotonic(self):
        if len(self.values) == 1:
            return self.values[0]
        return self.values.pop(0)

    def sleep(self, seconds):
        self.slept.append(seconds)


class SampleIntervalTest(unittest.TestCase):
    def test_within_tolerance_is_accepted(self):
        self.assertFalse(traces.sample_interval_exceeded(1.0))
        self.assertFalse(traces.sample_interval_exceeded(0.9))
        self.assertFalse(traces.sample_interval_exceeded(1.25))

    def test_past_tolerance_is_rejected(self):
        self.assertTrue(traces.sample_interval_exceeded(1.2501))
        self.assertTrue(traces.sample_interval_exceeded(1.7))
        self.assertTrue(traces.sample_interval_exceeded(2.0, tolerance=0.1))

    def test_normal_samples_record_cpu_and_memory(self):
        clock = FakeTime([0.0, 0.0, 1.0, 1.0, 2.0])
        ticks = iter([(100, 4), (250, 5), (400, 6)])
        with mock.patch.object(traces, "time", clock), \
                mock.patch.object(traces, "read_ticks", lambda _pid: next(ticks)), \
                mock.patch.object(traces, "read_status", lambda _pid: (2048, 7)):
            samples = traces.sample_run(1234, 2)
        self.assertEqual([s["t"] for s in samples], [1, 2])
        self.assertEqual([s["interval_seconds"] for s in samples], [1.0, 1.0])
        self.assertEqual(samples[0]["rss_kb"], 2048)
        self.assertEqual(samples[0]["threads"], 7)
        expected_cpu_ms = (250 - 100) * 1000.0 / traces.CLK_TCK
        self.assertAlmostEqual(samples[0]["cpu_ms"], round(expected_cpu_ms, 3), places=3)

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
        traces._terminating = False

    def tearDown(self):
        traces._terminating = False

    def test_terminated_carries_the_signal_number(self):
        error = traces.Terminated(signal.SIGTERM)
        self.assertEqual(error.signum, signal.SIGTERM)
        self.assertIn("15", str(error))

    def test_installed_handler_raises_once_then_ignores(self):
        before = signal.getsignal(signal.SIGTERM)
        try:
            traces.install_signal_handlers()
            handler = signal.getsignal(signal.SIGTERM)
            with self.assertRaises(traces.Terminated) as caught:
                handler(signal.SIGTERM, None)
            self.assertEqual(caught.exception.signum, signal.SIGTERM)
            # A second signal during cleanup must not interrupt the finally blocks.
            self.assertIsNone(handler(signal.SIGTERM, None))
        finally:
            signal.signal(signal.SIGTERM, before)
            traces._terminating = False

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
            "    traces.terminate(child)\n"
            "    sys.exit(128 + error.signum)\n"
        )
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
        proc = subprocess.Popen(
            [sys.executable, "-c", script, str(Path(__file__).with_name("session-identity-traces.py"))],
            stdout=subprocess.PIPE, text=True, env=env,
        )
        try:
            child_pid = int(proc.stdout.readline().strip())
            os.kill(proc.pid, signal.SIGTERM)
            self.assertEqual(proc.wait(timeout=10), 143)
            with self.assertRaises(ProcessLookupError):
                os.kill(child_pid, 0)
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait(timeout=5)
            proc.stdout.close()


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
                    if self.calls > 5000 or pid_file.exists():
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


if __name__ == "__main__":
    unittest.main()
