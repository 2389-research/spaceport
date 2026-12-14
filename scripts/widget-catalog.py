"""Render the 2389 Vibes component and design-role inventory offline."""

import argparse
import re
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INDEX = ROOT / "crates/spaceport-widgets/README.md"
CHARTER = ROOT / "docs/vibes.md"
MOBILE = {
    "Apple": ("mobile/apple/Sources", ".swift", "iPhone + iPad"),
    "Android": (
        "mobile/android/app/src/main/java/ai/spaceport/mobile",
        ".kt",
        "Android",
    ),
}


def entries(text, *, mobile=False):
    seen = set()
    for line in text.splitlines():
        if not line.startswith("|") or line.startswith(("| Control |", "|---")):
            continue
        name, scope, owner, path, symbol, note = map(str.strip, line[1:-1].split("|"))
        if scope not in {"Shared", "Specialized", "Local"} or not name or not note:
            raise ValueError(line)
        if mobile:
            if owner not in MOBILE:
                raise ValueError(line)
            folder, extension, _ = MOBILE[owner]
        else:
            if not re.fullmatch(r"[a-z][a-z-]*", owner):
                raise ValueError(line)
            folder, extension = f"crates/spaceport-{owner}/src", ".rs"
        source = Path(folder) / path
        if (
            source.is_absolute()
            or ".." in source.parts
            or source.suffix != extension
            or not symbol.isidentifier()
        ):
            raise ValueError(line)
        if (source, symbol) in seen:
            raise ValueError(f"Duplicate: {symbol} in {source}")
        seen.add((source, symbol))
        lines = (ROOT / source).read_text(encoding="utf-8").splitlines()
        pattern = rf"^\s*(?:pub(?:\([^)]*\))? )?(?:fn|enum|trait|struct) {symbol}\b"
        if mobile:
            pattern = rf"^(?:(?:internal|final|data|enum) )*(?:class|struct|enum|fun|object) {symbol}\b"
        matches = [i for i, value in enumerate(lines) if re.match(pattern, value)]
        if len(matches) != 1:
            raise ValueError(f"Expected one definition of {symbol} in {source}")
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
        raise ValueError("Missing control inventory")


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
    cards = []
    inventory = list(entries(text))
    roles = ""
    if charter is not None:
        roles, native = native_content(charter)
        inventory.extend(entries(native, mobile=True))
    for name, scope, owner, path, line, signature, note in inventory:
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


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--revision", default="main", help="GitHub source revision for links"
    )
    args = parser.parse_args()
    print(
        render(
            INDEX.read_text(encoding="utf-8"),
            args.revision,
            CHARTER.read_text(encoding="utf-8"),
        )
    )
