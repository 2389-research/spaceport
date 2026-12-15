"""Render the 2389 Vibes component and design-role inventory offline.

The inventory is a table in `crates/spaceport-widgets/README.md`, beside the
design roles and mobile rows in `docs/vibes.md`. This script reads those
tables and the Git tree they name, and writes one HTML page. Nothing here
reaches the network.

Every Rust source file under `crates/spaceport-widgets/src` that Git tracks,
apart from test modules, has a row here, or its path under "Modules without a
row" in the README with the reason the catalog skips it. That section is the
only way to leave a file out, so a new module fails the check until somebody
describes it, and a renamed or deleted file fails until the row follows.

Below the inventory is the agent-status pilot: one cell per fixture case per
platform, each saying only what was read or run. The cells come from
`docs/vibes-fixtures/evidence.json`, which `scripts/vibes_evidence.py` checks
before a single one is drawn, so a missing case, a result from another revision,
or a claimed run with no capture fails the same check as a drifted row.

    python3 scripts/widget-catalog.py > spaceport-widgets.html
    python3 scripts/widget-catalog.py --check
"""

import argparse
import importlib.util
import json
import re
import subprocess
import sys
from dataclasses import dataclass
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INDEX = ROOT / "crates/spaceport-widgets/README.md"
CHARTER = ROOT / "docs/vibes.md"
# The agent-status pilot: the fixtures name the cases, the evidence document
# records what each platform did with them, and the checker owns the words.
FIXTURES = ROOT / "docs/vibes-fixtures/agent-status.json"
EVIDENCE = ROOT / "docs/vibes-fixtures/evidence.json"
CHECKER = Path(__file__).with_name("vibes_evidence.py")
# The catalog includes these reports about an earlier source revision.
EVIDENCE_SOURCES = (
    "docs/vibes-fixtures/android.md",
    "docs/vibes-fixtures/apple.md",
    "docs/vibes-fixtures/desktop.md",
)
# Reader-facing words for the checker's vocabulary, in the order the page draws
# them. `not-run` is the one word that does not read as it is written.
OUTCOME_LABEL = {
    "verified": "verified",
    "failed": "failed",
    "source-only": "source-only",
    "blocked": "blocked",
    "not-run": "not run",
}
# iPhone before iPad: the two share a source, never an observation.
PLATFORM_LABEL = {
    "iphone": "iPhone",
    "ipad": "iPad",
    "android": "Android",
    "desktop-macos": "macOS",
    "desktop-linux": "Linux",
    "desktop-windows": "Windows",
}
# Rows carry a source path relative to `crates/spaceport-<owner>/src/`, so an
# exclusion names its file the same way.
TOOLKIT = Path("crates/spaceport-widgets/src")
EXCLUSIONS = "## Modules without a row"
MOBILE = {
    "Apple": ("mobile/apple/Sources", ".swift", "iPhone + iPad"),
    "Android": (
        "mobile/android/app/src/main/java/ai/spaceport/mobile",
        ".kt",
        "Android",
    ),
}


def tracked(pattern):
    """The files Git holds under `pattern`, including new untracked ones."""
    output = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "--", pattern],
        check=True,
        capture_output=True,
        text=True,
        cwd=ROOT,
    ).stdout
    return [Path(line) for line in output.splitlines() if line]


def is_test(path):
    """Test modules, by the repository's layout: `tests.rs`, or a `tests/`."""
    return any(part in {"tests", "tests.rs"} for part in path.parts)


def sources():
    """The toolkit's own source files: one entry per module file Git tracks."""
    found = {
        path
        for path in tracked(TOOLKIT.as_posix())
        if path.suffix == ".rs" and not is_test(path)
    }
    if not found:
        raise ValueError(f"Git tracks no source under {TOOLKIT}")
    return found


def exclusions(text):
    """Excluded source path -> the reason it has no row."""
    if EXCLUSIONS not in text:
        raise ValueError(f"{INDEX.name}: missing the '{EXCLUSIONS}' section")
    table = [
        line for line in text.split(EXCLUSIONS, 1)[1].splitlines() if line.startswith("|")
    ]
    if len(table) < 2:
        raise ValueError(
            f"{INDEX.name}: the '{EXCLUSIONS}' table needs a header row and a row per file"
        )
    found = {}
    for line in table[2:]:
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if len(cells) != 2 or not cells[0]:
            raise ValueError(f"Expected '| Module | Reason |', without a stray '|': {line}")
        if not cells[1]:
            raise ValueError(f"{cells[0]}: an exclusion needs a reason")
        path = TOOLKIT / cells[0]
        if path.is_absolute() or ".." in path.parts or path in found:
            raise ValueError(f"Duplicate or invalid exclusion: {line}")
        found[path] = cells[1]
    return found


def inventory(text):
    """The control table: the README up to the exclusion table."""
    return text.split(EXCLUSIONS, 1)[0]


def coverage(rows, excluded, found):
    """Where a toolkit source has no row, a row no source, or both a row and
    an exclusion."""
    covered = {path for _, _, _, path, _, _, _ in rows if TOOLKIT in path.parents}
    problems = []
    for path in sorted(found - covered - excluded.keys()):
        problems.append(
            f"{path}: no row: add one to {INDEX.name}, or list it under '{EXCLUSIONS}' with the reason it has none"
        )
    for path in sorted(covered & excluded.keys()):
        problems.append(f"{path}: has a row and an exclusion: keep one")
    for path in sorted(excluded.keys() - found):
        problems.append(
            f"{path}: excluded, but it is not one of the toolkit's source files Git tracks"
        )
    return problems


def entries(text, *, mobile=False):
    seen = set()
    for line in text.splitlines():
        if not line.startswith("|") or line.startswith(("| Control |", "|---")):
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if len(cells) != 6:
            raise ValueError(
                f"Expected | Control | Scope | Owner | Source | Symbol | Use and verification |: {line}"
            )
        name, scope, owner, path, symbol, note = cells
        if scope not in {"Shared", "Specialized", "Local"} or not name or not note:
            raise ValueError(
                f"Scope must be Shared, Specialized or Local, with a name and a note: {line}"
            )
        if mobile:
            if owner not in MOBILE:
                raise ValueError(f"Owner must be one of {sorted(MOBILE)}: {line}")
            folder, extension, _ = MOBILE[owner]
        else:
            if not re.fullmatch(r"[a-z][a-z-]*", owner):
                raise ValueError(f"Owner must be a crate suffix such as widgets: {line}")
            folder, extension = f"crates/spaceport-{owner}/src", ".rs"
        source = Path(folder) / path
        if source.is_absolute() or ".." in source.parts:
            raise ValueError(f"Source must stay inside {folder}, without '..': {line}")
        if source.suffix != extension:
            raise ValueError(f"Source must be a {extension} file under {folder}: {line}")
        if not symbol.isidentifier():
            raise ValueError(f"Symbol must be one identifier: {line}")
        if (source, symbol) in seen:
            raise ValueError(f"{source}: two rows name {symbol}: give each control one row")
        seen.add((source, symbol))
        try:
            lines = (ROOT / source).read_text(encoding="utf-8").splitlines()
        except FileNotFoundError as error:
            raise ValueError(
                f"{source}: no such file: the row for {symbol} is stale"
            ) from error
        pattern = rf"^\s*(?:pub(?:\([^)]*\))? )?(?:fn|enum|trait|struct) {symbol}\b"
        if mobile:
            pattern = rf"^(?:(?:internal|final|data|enum) )*(?:class|struct|enum|fun|object) {symbol}\b"
        matches = [i for i, value in enumerate(lines) if re.match(pattern, value)]
        if len(matches) != 1:
            raise ValueError(
                f"{source}: expected one declaration of {symbol}, found {len(matches)}: update or drop the row"
            )
        i = matches[0]
        signature = []
        for part in lines[i : i + 20]:
            signature.append(part.partition("{")[0].strip())
            if "{" in part or part.endswith(";"):
                break
        else:
            raise ValueError(f"Unterminated declaration: {symbol} in {source}")
        yield name, scope, owner, source, i + 1, " ".join(signature), note
    if not seen:
        raise ValueError(f"{INDEX.name}: missing control inventory")


# The evidence rules are loaded once, by path, so this file runs from anywhere.
_RULES = None


def checker():
    """The evidence rules, from the file beside this one."""
    global _RULES
    if _RULES is None:
        # Loading by path would otherwise leave a __pycache__ beside the script.
        sys.dont_write_bytecode = True
        spec = importlib.util.spec_from_file_location("vibes_evidence", CHECKER)
        module = importlib.util.module_from_spec(spec)
        # The checker's dataclasses look their module up by name.
        sys.modules[spec.name] = module
        spec.loader.exec_module(module)
        _RULES = module
    return _RULES


def case_ids(path=FIXTURES):
    """The fixture set's case ids, in the order it names them."""
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
        return tuple(case["id"] for case in document["cases"])
    except (OSError, KeyError, TypeError, ValueError) as error:
        raise ValueError(f"{path.name}: no case ids to draw the pilot from") from error


@dataclass(frozen=True)
class Pilot:
    """One checked evidence document: its cases, their cells and their counts."""

    cases: tuple[str, ...]
    cells: dict[tuple[str, str], dict]
    counts: dict[str, int]
    revision: str

    @classmethod
    def read(cls, cases=FIXTURES, document=EVIDENCE):
        """The pilot a document records, once the evidence rules accept it.

        A refused record becomes a ValueError carrying the checker's own code,
        so `--check` prints one line instead of a traceback.
        """
        rules = checker()
        for noun, drawn, known in (
            ("outcome", OUTCOME_LABEL, rules.OUTCOMES),
            ("platform", PLATFORM_LABEL, rules.PLATFORMS),
        ):
            if set(drawn) != set(known):
                raise ValueError(
                    f"The evidence checker names {noun}s this page cannot draw: "
                    + ", ".join(sorted(set(known) ^ set(drawn)))
                )
        order = case_ids(cases)
        try:
            written = rules.load(document)
            rows = rules.validate(written, order)
        except (OSError, rules.EvidenceError) as error:
            raise ValueError(f"evidence: {error}") from error
        cells = {
            (record["case"], record["platform"]): record
            for record in written["records"]
        }
        return cls(
            cases=order,
            cells=cells,
            counts=rules.summary(rows),
            revision=written["revision"],
        )


def counted(pilot):
    """How many cells say each word, in the order the page draws them."""
    return ", ".join(
        f"{pilot.counts[outcome]} {label}"
        for outcome, label in OUTCOME_LABEL.items()
    )


def evidence_picker():
    """A checkbox per platform, in the order the columns are drawn."""
    return "".join(
        f'<label class="platform"><input type="checkbox" data-platform="{platform}" checked> {escape(label)}</label>'
        for platform, label in PLATFORM_LABEL.items()
    )


def evidence_table(pilot):
    """One row per case, one cell per platform, each saying what was recorded."""
    columns = "".join(
        f'<th scope="col" data-platform="{platform}">{escape(label)}</th>'
        for platform, label in PLATFORM_LABEL.items()
    )
    rows = []
    for case in pilot.cases:
        cells = []
        for platform in PLATFORM_LABEL:
            record = pilot.cells[(case, platform)]
            outcome = record["outcome"]
            note = record.get("note")
            said = f'<span class="note">{escape(note)}</span>' if note else ""
            cells.append(
                f'<td data-platform="{platform}" data-outcome="{outcome}">'
                f'<span class="outcome">{escape(OUTCOME_LABEL[outcome])}</span>'
                f"{said}</td>"
            )
        rows.append(f'<tr><th scope="row">{escape(case)}</th>{"".join(cells)}</tr>')
    return columns, "".join(rows)


def evidence_record(pilot, revision):
    """What the cells add up to, and where that reading came from."""
    links = " · ".join(
        f'<a href="https://github.com/2389-research/spaceport/blob/{revision}/{path}" target="_blank" rel="noopener">{escape(Path(path).name)} ↗</a>'
        for path in EVIDENCE_SOURCES
    )
    return (
        f"<p><b>{len(pilot.cases) * len(PLATFORM_LABEL)} cells</b>: {escape(counted(pilot))}.</p>"
        f"<p>Source examined: <span>{escape(pilot.revision[:10])}</span>. Reports in this catalog: {links}.</p>"
    )


def native_content(charter):
    roles = charter.split("## Design roles\n", 1)[1].split("## First pilot:", 1)[0]
    rows = []
    for line in roles.splitlines():
        if line.startswith("|") and not line.startswith("|---"):
            cells = line[1:-1].split("|")
            if len(cells) != 5 or not all(c.strip() for c in cells):
                raise ValueError(line)
            tag = "td" if rows else "th"
            rows.append(
                "<tr>"
                + "".join(f"<{tag}>{escape(c.strip())}</{tag}>" for c in cells)
                + "</tr>"
            )
    if len(rows) < 2:
        raise ValueError("Missing design roles")
    return "".join(rows), charter.split("## Native inventory\n", 1)[1]


def render(text, revision, charter=None, pilot=None):
    if not re.fullmatch(r"[0-9a-f]{40}|main", revision):
        raise ValueError("Expected main or a full Git SHA")
    if pilot is None:
        pilot = Pilot.read()
    excluded = exclusions(text)
    cards = []
    inventory_rows = list(entries(inventory(text)))
    roles = ""
    if charter is not None:
        roles, native = native_content(charter)
        inventory_rows.extend(entries(native, mobile=True))
    problems = coverage(inventory_rows, excluded, sources())
    if problems:
        raise ValueError("\n".join(problems))
    for name, scope, owner, path, line, signature, note in inventory_rows:
        platform = MOBILE[owner][2] if owner in MOBILE else "Desktop"
        label = platform if owner in MOBILE else f"Desktop · spaceport-{owner}"
        url = (
            f"https://github.com/2389-research/spaceport/blob/{revision}/{path}#L{line}"
        )
        cards.append(f'''<article data-scope="{scope}" data-platform="{platform}">
<span>{scope}</span><small>{escape(label)}</small>
<h2>{escape(name)}</h2><p>{escape(note)}</p>
<details><summary>Source declaration</summary><code>{escape(signature)}</code></details>
<a href="{escape(url)}" target="_blank" rel="noopener">{escape(path.name)}:{line} ↗</a>
</article>''')
    columns, evidence_rows = evidence_table(pilot)
    template = Path(__file__).with_suffix(".html").read_text(encoding="utf-8")
    return (
        template.replace("<!-- roles -->", roles)
        .replace("<!-- revision -->", revision[:10])
        .replace("<!-- cards -->", "\n".join(cards))
        .replace("<!-- evidence platforms -->", evidence_picker())
        .replace("<!-- evidence columns -->", columns)
        .replace("<!-- evidence rows -->", evidence_rows)
        .replace("<!-- evidence record -->", evidence_record(pilot, revision))
    )


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--revision", default="main", help="GitHub source revision for links"
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="verify the inventory against the Git tree and exit non-zero when it drifted",
    )
    args = parser.parse_args(argv)
    text = INDEX.read_text(encoding="utf-8")
    try:
        pilot = Pilot.read()
        page = render(text, args.revision, CHARTER.read_text(encoding="utf-8"), pilot)
    except ValueError as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    if args.check:
        print(
            f"All {len(sources())} toolkit sources Git tracks have a row or a reason."
        )
        print(
            f"The pilot records {len(pilot.cases)} cases on "
            f"{len(PLATFORM_LABEL)} platforms: {counted(pilot)}."
        )
        return 0
    print(page)
    return 0


if __name__ == "__main__":
    sys.exit(main())
