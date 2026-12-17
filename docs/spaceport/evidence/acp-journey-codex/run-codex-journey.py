#!/usr/bin/env python3
"""Drives one real `sheprd-acp codex` session in a private fixture and logs it.

Run for docs/spaceport/evidence/acp-journey-codex.md. The fixture is a
directory this script creates: it is the program's HOME, Codex's own config
directory (`CODEX_HOME`), TMPDIR and the working directory of the chat. Nothing
here reads a user's home, config or daemon, and the only programs it names are
the ones it is given paths to.

Each step waits for the screen to show the text it expects, with a deadline
that fails the step rather than sleeping past it. Every step keeps its raw
terminal bytes and the screen rendered from them by pyte, so a reader can check
the claim against the capture. A step that does not pass records what the
screen showed instead of the line it waited for, so a launch that never
reaches the agent cannot be filed as a ready chat.

Usage, from the repository root, with requirements.txt installed:

  python3 docs/spaceport/evidence/acp-journey-codex/run-codex-journey.py \\
    --sheprd-acp /abs/sheprd-acp --codex-dir /abs/dir/of/codex \\
    --sandbox /tmp/codex-journey/run1 \\
    --logs docs/spaceport/evidence/acp-journey-codex/logs/primary
"""

import argparse
import fcntl
import json
import os
import pty
import select
import struct
import sys
import termios
import time

import pyte

ROWS, COLUMNS = 40, 120
LAUNCH_DEADLINE = 60.0
STEP_DEADLINE = 30.0
SETTLE_DEADLINE = 3.0
PROMPT = "Answer with the single word READY."
SECOND = "A second prompt after the refusal."
RESTART = "Starting Codex again."
QUEUED = "\u21b3 queued:"


class Session:
    def __init__(self, argv, env, cwd, log_dir):
        self.log_dir = log_dir
        self.screen = pyte.Screen(COLUMNS, ROWS)
        self.stream = pyte.Stream(self.screen)
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            os.chdir(cwd)
            os.execvpe(argv[0], argv, env)
        fcntl.ioctl(
            self.fd,
            termios.TIOCSWINSZ,
            struct.pack("HHHH", ROWS, COLUMNS, 0, 0),
        )
        self.steps = []
        self.step = None
        self.log = None

    def text(self):
        """The screen as a person reads it."""
        return "\n".join(line.rstrip() for line in self.screen.display)

    def begin(self, name, expect):
        self.step = {"name": name, "expect": expect, "states": []}
        self.log = open(os.path.join(self.log_dir, f"{name}.raw"), "wb")

    def pump(self, deadline):
        """Reads until `deadline`; False once the program has gone."""
        while True:
            left = deadline - time.monotonic()
            if left <= 0:
                return True
            ready, _, _ = select.select([self.fd], [], [], min(left, 0.2))
            if not ready:
                continue
            try:
                data = os.read(self.fd, 65536)
            except OSError:
                return False
            if not data:
                return False
            self.log.write(data)
            self.log.flush()
            self.stream.feed(data.decode("utf-8", "replace"))
            self.step["states"] += [
                state
                for state in self.osc_states(data)
                if not self.step["states"] or self.step["states"][-1] != state
            ]

    @staticmethod
    def osc_states(data):
        """The chat's own activity reports, which Spaceport's status bar uses."""
        states, start = [], 0
        while True:
            start = data.find(b"\x1b]7501;state=", start)
            if start < 0:
                return states
            start += len(b"\x1b]7501;state=")
            end = start
            while end < len(data) and data[end : end + 1].isalpha():
                end += 1
            states.append(data[start:end].decode())

    def wait_for(self, marker, deadline):
        end = time.monotonic() + deadline
        while marker not in self.text():
            if not self.pump(min(end, time.monotonic() + 0.2)):
                return marker in self.text()
            if time.monotonic() >= end:
                return False
        return True

    def type(self, text):
        os.write(self.fd, text.encode())

    def missing(self):
        """What the screen showed instead of the line the step waited for."""
        lines = [line.strip() for line in self.text().splitlines() if line.strip()]
        return (
            f"no `{self.step['expect']}` line; the screen showed: "
            + " / ".join(lines[:3])
        )

    def finish(self, passed, observed):
        # A step that did not pass must not report the state it was written to
        # show: the screen it left is the record of what happened instead.
        if not passed:
            observed = self.missing()
        with open(
            os.path.join(self.log_dir, f"{self.step['name']}.screen.txt"),
            "w",
            encoding="utf-8",
        ) as handle:
            handle.write(self.text())
            handle.write("\n")
        self.step["result"] = "pass" if passed else "fail"
        self.step["observed"] = observed
        self.log.close()
        self.steps.append(self.step)
        self.step = None

    def close(self):
        try:
            os.close(self.fd)
        except OSError:
            pass
        _, status = os.waitpid(self.pid, 0)
        return os.waitstatus_to_exitcode(status)


def sandbox(root):
    for name in ("home", "codex-home", "tmp", "work"):
        os.makedirs(os.path.join(root, name), exist_ok=True)
    fixture = os.path.join(root, "work", "journey-note.txt")
    with open(fixture, "w", encoding="utf-8") as handle:
        handle.write("The fixture note for the Codex ACP journey.\n")
    return fixture


def environment(root, codex_dir):
    return {
        "HOME": os.path.join(root, "home"),
        "CODEX_HOME": os.path.join(root, "codex-home"),
        "TMPDIR": os.path.join(root, "tmp"),
        "PATH": f"{codex_dir}:/usr/bin:/bin:/usr/sbin:/sbin",
        "TERM": "xterm-256color",
        "SHELL": "/bin/sh",
        "USER": "journey",
        "LANG": "en_US.UTF-8",
    }


def record(logs, summary):
    """Writes the run's summary and reports the steps that did not pass."""
    summary["finished_utc"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    with open(os.path.join(logs, "summary.json"), "w", encoding="utf-8") as handle:
        json.dump(summary, handle, indent=2)
        handle.write("\n")
    failed = [step["name"] for step in summary["steps"] if step["result"] != "pass"]
    print(json.dumps({"exit_status": summary["exit_status"], "failed": failed}))
    return 1 if failed else 0


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--sheprd-acp", required=True)
    parser.add_argument("--sandbox", required=True)
    parser.add_argument("--logs", required=True)
    parser.add_argument("--codex-dir", required=True, help="directory holding codex")
    started = parser.add_mutually_exclusive_group()
    # The two ways a chat continues a session, so a refusal can be recorded.
    started.add_argument("--load", help="continue this agent session id")
    started.add_argument("--resume", help="continue it, or stop when it cannot")
    options = parser.parse_args()

    root = os.path.abspath(options.sandbox)
    logs = os.path.abspath(options.logs)
    os.makedirs(logs, exist_ok=True)
    fixture = sandbox(root)
    env = environment(root, options.codex_dir)
    argv = [os.path.abspath(options.sheprd_acp)]
    if options.load:
        argv += ["--load", options.load]
    if options.resume:
        argv += ["--resume", options.resume]
    argv.append("codex")
    session = Session(argv, env, os.path.join(root, "work"), logs)
    summary = {
        "started_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "argv": argv,
        "sandbox": root,
        "fixture": fixture,
        "fixture_bytes": os.path.getsize(fixture),
        "environment": {
            name: env[name] for name in ("HOME", "CODEX_HOME", "TMPDIR")
        },
        "steps": session.steps,
    }
    # The ready line is the chat's own report that the agent answers.
    session.begin("01-launch", "Codex ready")
    ready = session.wait_for("Codex ready", LAUNCH_DEADLINE)
    session.finish(ready, "the in-pane chat drew Codex's ready state")

    if options.load or options.resume:
        # A continuation attempt is its own record: what the program shows
        # instead of a ready line, and the program's own exit.
        session.begin("02-quit", "Ctrl+D")
        session.type("\x04")
        session.pump(time.monotonic() + SETTLE_DEADLINE)
        exited = session.close()
        session.finish(True, f"Ctrl+D ended the program with status {exited}")
        summary["exit_status"] = exited
        return record(logs, summary)

    # A send to an agent that is not running makes the program start it again;
    # that start fails the same way, and the prompt stays queued behind it.
    session.begin("02-send-with-attachment", RESTART)
    session.type(PROMPT)
    session.pump(time.monotonic() + 1.0)
    # A bracketed paste of one existing file becomes an attachment.
    session.type(f"\x1b[200~{fixture}\x1b[201~")
    attached = session.wait_for("journey-note.txt", SETTLE_DEADLINE)
    session.type("\r")
    restarted = session.wait_for(RESTART, STEP_DEADLINE)
    queued = session.wait_for(f"{QUEUED} {PROMPT}", STEP_DEADLINE)
    session.finish(
        attached and restarted and queued,
        "the prompt and one attachment were accepted and queued behind a start attempt",
    )

    session.begin("03-second-prompt", QUEUED)
    session.type(SECOND)
    session.pump(time.monotonic() + 1.0)
    session.type("\r")
    queued_twice = session.wait_for(f"{QUEUED} {SECOND}", STEP_DEADLINE)
    session.finish(queued_twice, "a second prompt was queued behind the first")

    # Esc is Cancel: with no turn running the queue is what it drops, and the
    # program stops drawing the queued lines.
    session.begin("04-escape", "Esc cancel")
    session.type("\x1b")
    session.pump(time.monotonic() + 2.0)
    dropped = QUEUED not in session.text()
    session.finish(
        dropped, "Esc cancelled the queued prompts: their lines are gone from the screen"
    )

    session.begin("05-quit", "Ctrl+D")
    session.type("\x04")
    session.pump(time.monotonic() + SETTLE_DEADLINE)
    exited = session.close()
    session.finish(True, f"Ctrl+D ended the program with status {exited}")
    summary["exit_status"] = exited
    return record(logs, summary)


if __name__ == "__main__":
    sys.exit(main())
