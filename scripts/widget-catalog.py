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

    python3 scripts/widget-catalog.py > spaceport-widgets.html
    python3 scripts/widget-catalog.py --check
"""

import argparse
import re
import subprocess
import sys
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INDEX = ROOT / "crates/spaceport-widgets/README.md"
CHARTER = ROOT / "docs/vibes.md"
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


def render(text, revision, charter=None):
    if not re.fullmatch(r"[0-9a-f]{40}|main", revision):
        raise ValueError("Expected main or a full Git SHA")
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
    template = Path(__file__).with_suffix(".html").read_text(encoding="utf-8")
    return (
        template.replace("<!-- roles -->", roles)
        .replace("<!-- revision -->", revision[:10])
        .replace("<!-- cards -->", "\n".join(cards))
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
        page = render(text, args.revision, CHARTER.read_text(encoding="utf-8"))
    except ValueError as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    if args.check:
        print(
            f"All {len(sources())} toolkit sources Git tracks have a row or a reason."
        )
        return 0
    print(page)
    return 0


if __name__ == "__main__":
    sys.exit(main())
