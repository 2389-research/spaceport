#!/usr/bin/env python3
"""Run the session identity recognition pilot: schedule, sheet, analysis, runner.

The protocol is docs/spaceport/evidence/session-identity-pilot-protocol.md and
the gates are PRD §24's, carried there as gates and not as results. This module
is the instrument that document names:

    python3 scripts/session-identity-pilot.py plan --participants 8 --seed 1 --out /tmp/pilot-plan
    python3 scripts/session-identity-pilot.py sheet --plan /tmp/pilot-plan --out /tmp/pilot-plan/sheet.csv
    python3 scripts/session-identity-pilot.py analyse --responses simulated --out /tmp/pilot-report.md
    python3 scripts/session-identity-pilot.py render --plan /tmp/pilot-plan --out /tmp/pilot-plan/run.html

It uses the standard library only, reaches no network, starts no daemon and
reads no client. The trial runner's page is
`scripts/session-identity-pilot-runner.html`, which `render` fills in. A
response row carries the trial it belongs to, the design
columns the analysis joins on, and the four recorded fields PRD §24 allows:
condition, target code, response code and elapsed time, with the timeout and
error flags kept apart.

The schedule is one shared item pool per seed: 6 practice items and 48 scored
items in four groups of 12. Each group holds 4 trials of each look-alike subset
(same-name hosts, same-host tabs, identical split labels), 2 of each subset's
four monochrome, and three items with each of the four candidate positions
correct. A participant's four blocks rotate the condition order by latin square
(participant index mod 4), so a cohort that is a multiple of four puts each
condition in each ordinal position equally and gives each condition each item
group once.
"""

from __future__ import annotations

import argparse
import csv
import json
import os
import random
import re
import statistics
import sys
from pathlib import Path

# The four conditions in latin-square rotation order: the baseline first, and
# the one expressive challenger last, which every treatment PRD §27-§30 can fill.
CONDITIONS = ("sidebar", "expanded", "compact", "challenger")
BASELINE = "sidebar"
CANDIDATES = ("expanded", "compact", "challenger")
CONDITION_LABEL = {
    "sidebar": "Sidebar alone",
    "expanded": "Expanded Callsign",
    "compact": "Compact Callsign",
    "challenger": "Expressive challenger",
}
# The challenger the `challenger` condition draws until review swaps it; the
# plan records the name so a run says which treatment its fourth block showed.
CHALLENGER = "orrery"
# The treatment name the report prints when `analyse` is not told which one ran.
CHALLENGER_NAME = "Orrery"

# The three look-alike subsets the schedule balances, 4 of each per block.
SUBSETS = ("same-name-hosts", "same-host-tabs", "identical-splits")
DUPLICATE_HOST = "same-name-hosts"

PRACTICE_TRIALS = 6
BLOCKS = 4
BLOCK_TRIALS = 12
OPTIONS = 4
SUBSET_TRIALS = BLOCK_TRIALS // len(SUBSETS)
TIMEOUT_MS = 5000
# A click or key inside this window after the frame paints is ignored, so the
# second half of a double-click cannot answer the next trial; the time still
# counts from the paint instant, not from the end of the settle.
SETTLE_MS = 200

# ID-02's base-32 alphabet without the characters that read as each other.
CODE_ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"
HOST_ALIASES = ("tinyboi", "indigo", "chalk", "ember", "harbor", "lantern")
PROJECT_LABELS = ("agent-tubes", "pixel", "beacon", "ledger", "tidal", "mosaic")

PLAN_COLUMNS = (
    "participant",
    "block",
    "trial",
    "condition",
    "subset",
    "monochrome",
    "correct_option_index",
    "target_code",
    "option_1",
    "option_2",
    "option_3",
    "option_4",
)
# The recording sheet: the design columns prefilled, the response fields blank.
SHEET_COLUMNS = (
    "participant",
    "block",
    "trial",
    "condition",
    "subset",
    "monochrome",
    "target_code",
    "response_code",
    "elapsed_ms",
    "timeout",
    "error",
)
RESPONSE_COLUMNS = ("response_code", "elapsed_ms", "timeout", "error")

CAVEAT = (
    "This is a directional pilot. Publish counts and individual deltas. Do not "
    "infer statistical certainty from this sample. If results are mixed, keep "
    "the feature opt-in and rerun with the failure cases."
)
GATE_RULES = {
    "recognition": (
        "Expanded Callsign reduces median correct response time by at least 20% "
        "against sidebar alone. Aim for a median of one second or less. Report "
        "baseline as measured."
    ),
    "correctness": (
        "At least 98% correct overall for each candidate and no lower accuracy "
        "than baseline. Investigate every wrong-host or stale-label event before "
        "promotion."
    ),
    "compact": (
        "At least 95% correct on the duplicate-host subset in tab mode. If users "
        "need to expand repeatedly, increase the host\u2019s prominence."
    ),
    "reading": (
        "Add a separate copy task with a covered path. All participants must "
        "retrieve it without changing sessions. Any lost input, stale binding or "
        "broken selection blocks release."
    ),
}


def initials(label: str) -> str:
    """ID-01's compact name: one letter of two word segments, or two graphemes of one."""
    words = [word for word in re.split(r"[^0-9A-Za-z]+", label) if word]
    if len(words) > 1:
        return (words[0][0] + words[1][0]).upper()
    return label[:2].upper()


def draw_codes(rng: random.Random, count: int) -> list[str]:
    """`count` two-character base-32 codes, distinct within one trial."""
    codes: list[str] = []
    while len(codes) < count:
        code = "".join(rng.choice(CODE_ALPHABET) for _ in range(2))
        if code not in codes:
            codes.append(code)
    return codes


def collides(option: dict, options: list[dict]) -> bool:
    """True when another candidate shows the same label, host and tab (ID-02)."""
    visible = (option["label"], option["host"], option["tab"])
    twins = [other for other in options if (other["label"], other["host"], other["tab"]) == visible]
    return len(twins) > 1


def build_item(rng: random.Random, trial: str, subset: str, monochrome: bool, correct: int) -> dict:
    """One trial: four candidate rows, their shared look-alike shape, the answer key."""
    label = rng.choice(PROJECT_LABELS)
    if subset == "same-name-hosts":
        # Two hosts share one display alias; each holds tabs 1 and 2 under one label.
        alias = rng.choice(HOST_ALIASES)
        rows = [(alias, 1), (alias, 2), (alias, 1), (alias, 2)]
    elif subset == "same-host-tabs":
        host = rng.choice(HOST_ALIASES)
        rows = [(host, tab) for tab in (1, 2, 3, 4)]
    else:
        host = rng.choice(HOST_ALIASES)
        tab = rng.randint(1, 3)
        rows = [(host, tab)] * OPTIONS
    rng.shuffle(rows)
    options = [
        {"host": host, "tab": tab, "label": label, "initials": initials(label), "code": code}
        for (host, tab), code in zip(rows, draw_codes(rng, OPTIONS))
    ]
    for option in options:
        option["suffix"] = option["code"] if collides(option, options) else None
    return {
        "trial": trial,
        "subset": subset,
        "monochrome": monochrome,
        "options": options,
        "correct": correct,
    }


def item_pool(seed: int) -> dict:
    """The shared items every participant meets: 6 practice and four groups of 12."""
    rng = random.Random(f"{seed}:items")
    practice = []
    for index in range(PRACTICE_TRIALS):
        subset = SUBSETS[index % len(SUBSETS)]
        # The first of each subset's pair is monochrome, so each subset is half of each.
        practice.append(
            build_item(
                rng,
                f"PR{index + 1:02d}",
                subset,
                index < len(SUBSETS),
                rng.randrange(OPTIONS),
            )
        )
    groups = []
    for group in range(1, BLOCKS + 1):
        items = []
        number = 0
        for subset in SUBSETS:
            # Each candidate position is correct once in a subset's four trials,
            # so each is correct three times in a block of 12.
            positions = list(range(OPTIONS))
            rng.shuffle(positions)
            for slot, correct in enumerate(positions[:SUBSET_TRIALS], start=1):
                number += 1
                trial = f"S{(group - 1) * BLOCK_TRIALS + number:02d}"
                # Slots 1 and 3 in odd-numbered groups, 2 and 4 in even, so the
                # monochrome half moves between blocks while staying half of each.
                monochrome = slot % 2 == group % 2
                items.append(build_item(rng, trial, subset, monochrome, correct))
        groups.append(items)
    return {"practice": practice, "groups": groups}


def condition_order(index: int) -> list[str]:
    """The latin-square rotation for participant `index`: each shift of the four conditions."""
    shift = index % len(CONDITIONS)
    return list(CONDITIONS[shift:]) + list(CONDITIONS[:shift])


def scheduled(item: dict, condition: str, block: int) -> dict:
    """One trial as the runner and the sheets read it."""
    return {
        "trial": item["trial"],
        "block": block,
        "condition": condition,
        "subset": item["subset"],
        "monochrome": item["monochrome"],
        "options": item["options"],
        "correct": item["correct"],
        "target": dict(item["options"][item["correct"]]),
    }


def check_cohort(participants: int) -> None:
    """Refuse a cohort that cannot balance each condition in each ordinal position."""
    if participants <= 0 or participants % len(CONDITIONS):
        raise SystemExit(
            f"--participants must be a positive multiple of {len(CONDITIONS)} so each "
            "condition sits in each ordinal position equally; 8 and 12 are the "
            "protocol's cohort sizes"
        )


def plans(seed: int, participants: int, challenger: str = CHALLENGER) -> list[dict]:
    """One schedule per participant, all drawn from one seeded item pool."""
    check_cohort(participants)
    pool = item_pool(seed)
    schedules = []
    for index in range(participants):
        participant = f"P{index + 1:02d}"
        order = condition_order(index)
        rng = random.Random(f"{seed}:{participant}")
        practice_conditions = [order[at] for at in (0, 1, 2, 3, 0, 1)]
        trials = [
            scheduled(item, condition, 0)
            for item, condition in zip(pool["practice"], practice_conditions)
        ]
        for block, condition in enumerate(order, start=1):
            items = list(pool["groups"][block - 1])
            rng.shuffle(items)
            trials += [scheduled(item, condition, block) for item in items]
        schedules.append(
            {
                "participant": participant,
                "seed": seed,
                "challenger": challenger,
                "condition_order": order,
                "trials": trials,
            }
        )
    return schedules


def option_text(option: dict) -> str:
    """A plan CSV cell: host, tab, label and study code, pipe-separated."""
    return f"{option['host']} | #{option['tab']} | {option['label']} | {option['code']}"


def flag(value: bool) -> str:
    return "true" if value else "false"


def write_plan_csv(path: Path, plan: dict) -> None:
    with path.open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=PLAN_COLUMNS)
        writer.writeheader()
        for trial in plan["trials"]:
            row = {
                "participant": plan["participant"],
                "block": trial["block"],
                "trial": trial["trial"],
                "condition": trial["condition"],
                "subset": trial["subset"],
                "monochrome": flag(trial["monochrome"]),
                "correct_option_index": trial["correct"],
                "target_code": trial["target"]["code"],
            }
            for number, option in enumerate(trial["options"], start=1):
                row[f"option_{number}"] = option_text(option)
            writer.writerow(row)


def command_plan(args: argparse.Namespace) -> int:
    schedules = plans(args.seed, args.participants, args.challenger)
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    for plan in schedules:
        (out / f"{plan['participant']}.json").write_text(
            json.dumps(plan, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
        write_plan_csv(out / f"{plan['participant']}.csv", plan)
    print(f"wrote {len(schedules)} participant schedules to {out}")
    return 0


def read_plans(directory: Path) -> list[dict]:
    """Every participant plan in `directory`, in participant order."""
    paths = sorted(directory.glob("P*.json"))
    if not paths:
        raise SystemExit(f"no participant plans in {directory}")
    return [json.loads(path.read_text(encoding="utf-8")) for path in paths]


def command_sheet(args: argparse.Namespace) -> int:
    schedules = read_plans(Path(args.plan))
    wanted = {plan["participant"] for plan in schedules}
    if args.participant:
        wanted &= {args.participant}
        if not wanted:
            raise SystemExit(f"{args.participant} is not in {args.plan}")
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=SHEET_COLUMNS)
        writer.writeheader()
        for plan in schedules:
            if plan["participant"] not in wanted:
                continue
            for trial in plan["trials"]:
                writer.writerow(
                    {
                        "participant": plan["participant"],
                        "block": trial["block"],
                        "trial": trial["trial"],
                        "condition": trial["condition"],
                        "subset": trial["subset"],
                        "monochrome": flag(trial["monochrome"]),
                        "target_code": trial["target"]["code"],
                        **{column: "" for column in RESPONSE_COLUMNS},
                    }
                )
    print(f"wrote a recording sheet to {out}")
    return 0


def truthy(value: str) -> bool:
    return value.strip().lower() in ("true", "1", "yes", "y")


def parse_ms(value: str) -> int | None:
    text = value.strip()
    if not text:
        return None
    try:
        return round(float(text))
    except ValueError:
        raise SystemExit(f"elapsed_ms is not a number: {value!r}") from None


def scored(paths: list[Path]) -> list[dict]:
    """Every scored response row, with practice trials (block 0) dropped."""
    records = []
    seen: set[tuple[str, str]] = set()
    for path in paths:
        with path.open(newline="", encoding="utf-8") as handle:
            reader = csv.DictReader(handle)
            missing = [column for column in SHEET_COLUMNS if column not in (reader.fieldnames or [])]
            if missing:
                raise SystemExit(f"{path.name}: missing columns {missing}")
            for row in reader:
                if not any((value or "").strip() for value in row.values()):
                    continue
                if int(row["block"]) == 0:
                    continue
                record = {
                    "participant": row["participant"].strip(),
                    "block": int(row["block"]),
                    "trial": row["trial"].strip(),
                    "condition": row["condition"].strip(),
                    "subset": row["subset"].strip(),
                    "monochrome": truthy(row["monochrome"]),
                    "target_code": row["target_code"].strip(),
                    "response_code": (row["response_code"] or "").strip(),
                    "elapsed_ms": parse_ms(row["elapsed_ms"] or ""),
                    "timeout": truthy(row["timeout"] or ""),
                    "error": truthy(row["error"] or ""),
                }
                if record["condition"] not in CONDITIONS:
                    raise SystemExit(f"{path.name}: unknown condition {record['condition']!r}")
                if record["subset"] not in SUBSETS:
                    raise SystemExit(f"{path.name}: unknown subset {record['subset']!r}")
                # An unanswered row is a recording gap, not a wrong answer: the
                # sheet marks a timeout or an error explicitly, so a blank
                # response with no timeout is refused rather than counted.
                if not record["response_code"] and not record["timeout"] and not record["error"]:
                    raise SystemExit(
                        f"{path.name}: trial {record['trial']} has no response, timeout or "
                        "error; record the outcome before analysing"
                    )
                key = (record["participant"], record["trial"])
                if key in seen:
                    raise SystemExit(
                        f"{path.name}: duplicate response for participant "
                        f"{record['participant']} trial {record['trial']}"
                    )
                seen.add(key)
                records.append(record)
    return records


def outcome(record: dict) -> str:
    """PRD §24's split: a timeout, an error, or a correct first answer.

    A row the sheet marks `error` stays an error even when its codes agree, so
    a wrong-host event the study lead marked by hand is never counted correct.
    """
    if record["timeout"]:
        return "timeout"
    if record["error"]:
        return "error"
    if record["response_code"] and record["response_code"] == record["target_code"]:
        return "correct"
    return "error"


def median(values: list[float]) -> float | None:
    return statistics.median(values) if values else None


def tally(records: list[dict]) -> dict:
    """Participant -> condition -> the correct times and the counts beside them."""
    cells: dict = {}
    for record in records:
        cell = cells.setdefault(record["participant"], {}).setdefault(
            record["condition"], {"correct": [], "errors": 0, "timeouts": 0, "trials": 0}
        )
        cell["trials"] += 1
        result = outcome(record)
        if result == "timeout":
            cell["timeouts"] += 1
        elif result == "error":
            cell["errors"] += 1
        else:
            cell["correct"].append(record)
    return cells


def participant_medians(cells: dict) -> dict:
    """Participant -> condition -> median of their correct trials, or None."""
    out = {}
    for participant in sorted(cells):
        out[participant] = {}
        for condition in CONDITIONS:
            cell = cells[participant].get(condition)
            values = [
                record["elapsed_ms"]
                for record in (cell["correct"] if cell else [])
                if record["elapsed_ms"] is not None
            ]
            out[participant][condition] = median(values)
    return out


def condition_counts(cells: dict, condition: str) -> dict:
    """One condition aggregated across participants: counts, accuracy, median of medians."""
    trials = correct = errors = timeouts = 0
    medians = []
    for participant in sorted(cells):
        cell = cells[participant].get(condition)
        if not cell:
            continue
        trials += cell["trials"]
        correct += len(cell["correct"])
        errors += cell["errors"]
        timeouts += cell["timeouts"]
        values = [
            record["elapsed_ms"]
            for record in cell["correct"]
            if record["elapsed_ms"] is not None
        ]
        if median(values) is not None:
            medians.append(median(values))
    return {
        "participants": len(medians),
        "trials": trials,
        "correct": correct,
        "errors": errors,
        "timeouts": timeouts,
        "accuracy": correct / trials if trials else None,
        "median": median(medians),
    }


def subset_counts(records: list[dict], condition: str, subset: str) -> dict:
    """Correct first answers over the trials of one condition and one look-alike subset."""
    rows = [record for record in records if record["condition"] == condition and record["subset"] == subset]
    correct = sum(1 for record in rows if outcome(record) == "correct")
    return {
        "trials": len(rows),
        "correct": correct,
        "accuracy": correct / len(rows) if rows else None,
    }


def gate(verdict: str, measured: str) -> dict:
    return {"verdict": verdict, "measured": measured}


def percentage(value: float | None) -> str:
    return "—" if value is None else f"{value * 100:.1f}%"


def evaluate_gates(records: list[dict], cells: dict, counts: dict) -> dict:
    """The four gates PRD §24 proposes, each pass, fail or insufficient-data."""
    gates: dict[str, dict] = {}

    # Recognition: expanded against sidebar alone, baseline as measured.
    baseline_cell, expanded_cell = counts[BASELINE], counts["expanded"]
    baseline, expanded = baseline_cell["median"], expanded_cell["median"]
    if not baseline_cell["trials"] or not expanded_cell["trials"]:
        gates["recognition"] = gate(
            "insufficient-data",
            "no scored trials for sidebar alone or expanded Callsign",
        )
    elif baseline is None or expanded is None or baseline <= 0:
        gates["recognition"] = gate(
            "fail",
            "no median correct time to compare: sidebar alone "
            f"{baseline_cell['correct']}/{baseline_cell['trials']} correct, expanded "
            f"{expanded_cell['correct']}/{expanded_cell['trials']} correct",
        )
    else:
        reduction = (baseline - expanded) / baseline
        aim = "met" if expanded <= 1000 else "not met"
        gates["recognition"] = gate(
            "pass" if reduction >= 0.20 else "fail",
            f"sidebar alone {baseline:.0f} ms (n={counts[BASELINE]['participants']}), "
            f"expanded {expanded:.0f} ms (n={counts['expanded']['participants']}), "
            f"reduction {reduction * 100:.1f}% against the 20% gate; "
            f"aim ≤1000 ms {aim}",
        )

    # Correctness: every candidate at or above 98% and at or above baseline.
    baseline_accuracy = counts[BASELINE]["accuracy"]
    below, missing, measured = [], [], []
    for condition in CANDIDATES:
        accuracy = counts[condition]["accuracy"]
        if accuracy is None or baseline_accuracy is None:
            missing.append(CONDITION_LABEL[condition])
            continue
        measured.append(f"{CONDITION_LABEL[condition]} {accuracy * 100:.1f}%")
        if accuracy < 0.98 or accuracy < baseline_accuracy:
            below.append(CONDITION_LABEL[condition])
    if missing:
        gates["correctness"] = gate(
            "insufficient-data",
            f"no scored trials for {', '.join(missing)} or for sidebar alone",
        )
    else:
        rules = f"against baseline {baseline_accuracy * 100:.1f}%"
        if below:
            gates["correctness"] = gate(
                "fail",
                f"{', '.join(measured)} {rules}; below the 98% floor or the baseline: "
                f"{', '.join(below)}",
            )
        else:
            gates["correctness"] = gate(
                "pass",
                f"{', '.join(measured)} {rules}; every candidate at or above 98% and "
                "at or above baseline",
            )

    # Compact usefulness: the duplicate-host subset in tab mode.
    duplicate = subset_counts(records, "compact", DUPLICATE_HOST)
    if duplicate["accuracy"] is None:
        gates["compact"] = gate(
            "insufficient-data",
            "no compact trials on the duplicate-host subset",
        )
    else:
        gates["compact"] = gate(
            "pass" if duplicate["accuracy"] >= 0.95 else "fail",
            f"{duplicate['correct']} of {duplicate['trials']} duplicate-host trials "
            f"correct in compact ({duplicate['accuracy'] * 100:.1f}%) against the 95% gate",
        )

    # Reading cost: the separate covered-path copy task, not timed here.
    gates["reading"] = gate(
        "insufficient-data",
        "the separate covered-path copy task; this instrument does not time it, so "
        "the gate is not evaluated from these responses",
    )
    return gates


def slowest(records: list[dict], top: int) -> list[dict]:
    """The slowest correct trials, so one pathological trial cannot hide in a median."""
    correct = [
        record
        for record in records
        if outcome(record) == "correct" and record["elapsed_ms"] is not None
    ]
    ordered = sorted(correct, key=lambda record: (-record["elapsed_ms"], record["participant"], record["trial"]))
    return ordered[:top] if top > 0 else []


def confused_pairs(records: list[dict]) -> list[tuple[tuple, int]]:
    """Every wrong answer, grouped by condition, subset, target code and response code."""
    counts: dict[tuple, int] = {}
    for record in records:
        if outcome(record) != "error":
            continue
        key = (
            record["condition"],
            record["subset"],
            record["target_code"],
            record["response_code"] or "(blank)",
        )
        counts[key] = counts.get(key, 0) + 1
    return sorted(counts.items(), key=lambda item: (-item[1], item[0]))


def report(records: list[dict], top: int, challenger: str = CHALLENGER_NAME) -> str:
    cells = tally(records)
    counts = {condition: condition_counts(cells, condition) for condition in CONDITIONS}
    medians = participant_medians(cells)
    gates = evaluate_gates(records, cells, counts)
    lines = [
        "# Session identity C5 — recognition pilot report",
        "",
        "Generated by `scripts/session-identity-pilot.py analyse` from the response CSVs; the protocol is"
        + " [session-identity-pilot-protocol.md](session-identity-pilot-protocol.md). Gates are PRD §24's,"
        + " evaluated here; practice trials are dropped.",
        "",
        f"> {CAVEAT}",
        "",
        "## Cohort",
        "",
        f"- Participants with scored trials: **{len(cells)}**",
        f"- Scored trials: **{len(records)}**",
        f"- Expressive challenger condition ran **{challenger}**",
        "",
        "## Counts by condition",
        "",
        "| Condition | n (participants with a median) | Trials | Correct | Errors | Timeouts | Accuracy | Median of within-person medians (ms) |",
        "| --- | --- | --- | --- | --- | --- | --- | --- |",
    ]
    for condition in CONDITIONS:
        entry = counts[condition]
        measured = "—" if entry["median"] is None else f"{entry['median']:.0f}"
        lines.append(
            f"| {CONDITION_LABEL[condition]} | {entry['participants']} | {entry['trials']} | "
            f"{entry['correct']} | {entry['errors']} | {entry['timeouts']} | "
            f"{percentage(entry['accuracy'])} | {measured} |"
        )
    lines += [
        "",
        "## First-answer accuracy by condition and subset",
        "",
        "| Condition | same-name-hosts | same-host-tabs | identical-splits |",
        "| --- | --- | --- | --- |",
    ]
    for condition in CONDITIONS:
        row = []
        for subset in SUBSETS:
            entry = subset_counts(records, condition, subset)
            row.append(f"{entry['correct']}/{entry['trials']} ({percentage(entry['accuracy'])})")
        lines.append(f"| {CONDITION_LABEL[condition]} | " + " | ".join(row) + " |")
    duplicate = subset_counts(records, "compact", DUPLICATE_HOST)
    lines += [
        "",
        f"Duplicate-host subset in tab mode: **{duplicate['correct']}/{duplicate['trials']}"
        + f" ({percentage(duplicate['accuracy'])})** in compact.",
        "",
        "## Individual medians and deltas against sidebar alone",
        "",
        "| Participant | Sidebar alone (ms) | Expanded (ms) | Compact (ms) | Challenger (ms) |"
        + " Expanded vs sidebar | Compact vs sidebar | Challenger vs sidebar |",
        "| --- | --- | --- | --- | --- | --- | --- | --- |",
    ]
    for participant in sorted(medians):
        row = medians[participant]
        baseline = row[BASELINE]
        cells_text = [
            "—" if row[condition] is None else f"{row[condition]:.0f}" for condition in CONDITIONS
        ]
        deltas = []
        for condition in CANDIDATES:
            value = row[condition]
            if baseline is None or value is None or baseline <= 0:
                deltas.append("—")
            else:
                deltas.append(f"{(value - baseline) / baseline * 100:+.1f}%")
        lines.append(f"| {participant} | " + " | ".join(cells_text) + " | " + " | ".join(deltas) + " |")
    lines += [
        "",
        f"## Slowest correct trials (top {top})",
        "",
    ]
    slow = slowest(records, top)
    if slow:
        lines += [
            "| Participant | Block | Trial | Condition | Subset | Monochrome | Elapsed (ms) |",
            "| --- | --- | --- | --- | --- | --- | --- |",
        ]
        for record in slow:
            lines.append(
                f"| {record['participant']} | {record['block']} | {record['trial']} | "
                f"{CONDITION_LABEL[record['condition']]} | {record['subset']} | "
                f"{'yes' if record['monochrome'] else 'no'} | {record['elapsed_ms']} |"
            )
    else:
        lines.append("No correct trials with a recorded time.")
    lines += [
        "",
        "## Errors and repeatedly confused pairs",
        "",
    ]
    pairs = confused_pairs(records)
    if pairs:
        lines += [
            "| Condition | Subset | Target code | Response code | Count | Investigate |",
            "| --- | --- | --- | --- | --- | --- |",
        ]
        for (condition, subset, target, response), count in pairs:
            flag_text = "repeated — investigate" if count > 1 else "single event"
            lines.append(
                f"| {CONDITION_LABEL[condition]} | {subset} | {target} | {response} | {count} | "
                f"{flag_text} |"
            )
    else:
        lines.append("No wrong answers were recorded.")
    lines += [
        "",
        "## Gates",
        "",
        "| Gate | Decision rule | Measured | Verdict |",
        "| --- | --- | --- | --- |",
    ]
    for name in ("recognition", "correctness", "compact", "reading"):
        entry = gates[name]
        lines.append(
            f"| {name} | {GATE_RULES[name]} | {entry['measured']} | {entry['verdict']} |"
        )
    lines += [
        "",
        "## Caveat",
        "",
        f"> {CAVEAT}",
        "",
        "The counts and individual deltas above are the whole result. Nothing here claims more"
        + " than those counts, and a mixed result keeps the feature opt-in and names the failure"
        + " cases the next run has to cover.",
        "",
    ]
    return "\n".join(lines)


def command_analyse(args: argparse.Namespace) -> int:
    responses = Path(args.responses)
    paths = sorted(responses.glob("*.csv"))
    if not paths:
        raise SystemExit(f"no response CSVs in {responses}")
    records = scored(paths)
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(report(records, args.top, args.challenger), encoding="utf-8")
    print(f"wrote the pilot report to {out}")
    return 0


def read_frames(plan_dir: Path, out_dir: Path, trials: set[str] | None = None) -> dict[str, str]:
    """The frames the runner may draw, keyed `<condition>:<color|monochrome>[:<trial>]`.

    `frames/manifest.json` holds one backdrop image per condition and colour
    mode, and one optional image per condition, colour mode and trial that
    replaces the backdrop on that trial, so a capture can show the trial's own
    destination. Each value is a path relative to the manifest's own directory.
    A missing image is a warning and the runner falls back — to the condition's
    backdrop, else its placeholder frame — and so is a key naming a trial the
    plan does not have when `trials` is given.
    """
    manifest = plan_dir / "frames" / "manifest.json"
    if not manifest.is_file():
        return {}
    frames = json.loads(manifest.read_text(encoding="utf-8")).get("frames")
    if not isinstance(frames, dict):
        raise SystemExit(f"{manifest}: no \"frames\" object")
    resolved: dict[str, str] = {}
    for key, relative in sorted(frames.items()):
        parts = str(key).split(":")
        if (
            len(parts) not in (2, 3)
            or parts[0] not in CONDITIONS
            or parts[1] not in ("color", "monochrome")
        ):
            raise SystemExit(
                f"{manifest}: {key!r} is not <condition>:<color|monochrome>[:<trial>]"
            )
        if len(parts) == 3 and (not parts[2] or (trials is not None and parts[2] not in trials)):
            raise SystemExit(f"{manifest}: {key!r} names no trial in the plan")
        path = (manifest.parent / str(relative)).resolve()
        if not path.is_file():
            print(
                f"render: {key}: {relative} is missing; the runner falls back for it",
                file=sys.stderr,
            )
            continue
        resolved[key] = Path(os.path.relpath(path, out_dir.resolve())).as_posix()
    return resolved


# The runner's page, with /*PLAN*/null replaced by the schedule and the frame
# map. A trial shows its frame, then the four candidate rows as the response;
# the clock starts on the second animation frame after the frame is painted,
# clicks and the 1-4 keys are ignored for SETTLE_MS after that, and the clock
# stops at the first committed answer or after five seconds.
RUNNER_PAGE = Path(__file__).with_name("session-identity-pilot-runner.html")
RUNNER_MARKER = "/*PLAN*/null"


def read_runner_page() -> str:
    """The runner's HTML template, read when a page is rendered."""
    return RUNNER_PAGE.read_text(encoding="utf-8")


def runner_page(schedules: list[dict], frames: dict[str, str]) -> str:
    """The runner page: the schedule and frame map inlined, no network.

    The page itself refers to no network; the frames it names are paths beside
    it, so it is self-contained only in placeholder mode.
    """
    data = {
        "blocks": BLOCKS,
        "settle_ms": SETTLE_MS,
        "timeout_ms": TIMEOUT_MS,
        "frames": frames,
        "participants": {plan["participant"]: plan for plan in schedules},
    }
    # `</` inside a script's JSON would close the element early.
    encoded = json.dumps(data, ensure_ascii=False).replace("</", "<\\/")
    return read_runner_page().replace(RUNNER_MARKER, encoded)


def plan_trials(schedules: list[dict]) -> set[str]:
    """Every trial id the plans carry, for checking a capture's key names one."""
    return {trial["trial"] for plan in schedules for trial in plan["trials"]}


def command_render(args: argparse.Namespace) -> int:
    plan_dir = Path(args.plan)
    schedules = read_plans(plan_dir)
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    frames = read_frames(plan_dir, out.parent, plan_trials(schedules))
    out.write_text(runner_page(schedules, frames), encoding="utf-8")
    shown = (
        f"{len(frames)} captured frames"
        if frames
        else "placeholder frames only — not for participant runs"
    )
    print(f"wrote the trial runner to {out} ({shown})")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Session identity recognition pilot: schedule, sheet, analysis and trial runner."
    )
    commands = parser.add_subparsers(dest="command", required=True)

    plan = commands.add_parser("plan", help="write the deterministic per-participant schedule")
    plan.add_argument("--participants", type=int, required=True, help="cohort size, a multiple of 4")
    plan.add_argument("--seed", type=int, required=True, help="the seed the item pool is drawn from")
    plan.add_argument("--out", required=True, help="directory for the participant JSON and CSV files")
    plan.add_argument("--challenger", default=CHALLENGER, help="the treatment the challenger block draws")
    plan.set_defaults(run=command_plan)

    sheet = commands.add_parser("sheet", help="write the blank recording sheet")
    sheet.add_argument("--plan", required=True, help="the plan directory")
    sheet.add_argument("--out", required=True, help="the CSV file to write")
    sheet.add_argument("--participant", help="one participant code; every participant when omitted")
    sheet.set_defaults(run=command_sheet)

    analyse = commands.add_parser("analyse", help="measure the responses and evaluate the gates")
    analyse.add_argument("--responses", required=True, help="directory of filled response CSVs")
    analyse.add_argument("--out", required=True, help="the Markdown report to write")
    analyse.add_argument("--top", type=int, default=10, help="how many slowest correct trials to list")
    analyse.add_argument(
        "--challenger",
        default=CHALLENGER_NAME,
        help="the treatment the challenger block ran, printed in the report",
    )
    analyse.set_defaults(run=command_analyse)

    render = commands.add_parser("render", help="write the self-contained trial runner page")
    render.add_argument("--plan", required=True, help="the plan directory, with frames/ beside it")
    render.add_argument("--out", required=True, help="the HTML page to write")
    render.set_defaults(run=command_render)

    args = parser.parse_args(argv)
    return args.run(args)


if __name__ == "__main__":
    sys.exit(main())
