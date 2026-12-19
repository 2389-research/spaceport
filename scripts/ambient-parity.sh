#!/usr/bin/env bash
# Run the handoffs' own comparator against the four new ambient families.
#
# The handoff package is authoritative for a family's geometry, so this script
# does not translate the comparator: it dumps what the port draws for every
# fixture input the handoff shipped, then pipes that dump back through the
# handoff's own compare.cjs. A failing frame is reported by the package itself,
# which tolerates 0.001 px coordinates and widths and 0.00001 alpha.
#
# Usage: scripts/ambient-parity.sh [HANDOFF_ROOT]
#
# HANDOFF_ROOT holds the four packages under their own names:
#
#   $HANDOFF_ROOT/Duty-Cycle/{core.js,compare.cjs,fixtures/}
#   $HANDOFF_ROOT/Far-Reach/{core.js,compare.cjs,fixtures/}
#   $HANDOFF_ROOT/Night-Shift/{core.js,compare.cjs,fixtures/}
#   $HANDOFF_ROOT/Nearfield/{core.js,compare.cjs,fixtures/}
#
# It defaults to $SPACEPORT_AMBIENT_HANDOFF, then /tmp/handoffs. Nothing here
# reaches the network, unpacks an archive or installs a package.
#
# Node is optional. CI has no handoff package, so a run with no package and a run
# with no `node` on PATH both say what is missing and exit 0: the geometry the
# port promises by itself is the in-tree suite, and this script is the golden
# parity check beside it.
#
# The Duty Cycle package predates the Night Shift's rework: its Dunnage, Muster
# and Brood are the three watch-count designs the Night Shift supersedes, and the
# port implements the Night Shift's, so those three files are emptied here and
# the Duty Cycle run covers the seven studies the port owns (672 of its 1,536
# fixtures). The 864 it leaves are the same 288 inputs per study the Night Shift
# package draws, and the Night Shift run covers them.
#
# The first three packages arrived as archives to unpack under those names. The
# Nearfield pack arrives as a directory that already holds core.js, compare.cjs
# and fixtures/ beside each other, one fixture of 288 inputs per study, so this
# script runs it without a special case; every one of its 2,880 fixtures is
# matched exactly once.

set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

root=${1:-${SPACEPORT_AMBIENT_HANDOFF:-/tmp/handoffs}}

if ! command -v node >/dev/null 2>&1; then
  echo "SKIP ambient parity: no node on PATH (the handoff's compare.cjs needs Node)." >&2
  exit 0
fi

# The dump test: one ignored test in the sidebar crate writes the NDJSON the
# comparator reads.
dump_test=ambient::tests::parity::the_handoff_fixtures_export_for_its_comparator

# Each package, the scenes it hands over to another family, and the frames the
# port owns there: the package's whole fixture set unless a scene moves out.
packages=(
  "Duty-Cycle|duty-cycle|dunnage muster brood|672"
  "Far-Reach|far-reach||5760"
  "Night-Shift|night-shift||2880"
  "Nearfield|nearfield||2880"
)

work=$(mktemp -d "${TMPDIR:-/tmp}/spaceport-ambient-parity.XXXXXX")
trap 'rm -rf "$work"' EXIT

missing=0
failed=0
passed=()
for package in "${packages[@]}"; do
  IFS='|' read -r name family superseded expected <<<"$package"
  source="$root/$name"
  if [[ ! -f "$source/core.js" || ! -f "$source/compare.cjs" || ! -d "$source/fixtures" ]]; then
    echo "SKIP $name: $source is not an unpacked handoff package." >&2
    missing=$((missing + 1))
    continue
  fi

  # The comparator reads its own directory's fixtures and core.js, so it runs from
  # a copy: a working tree beside the package's compare.cjs, never an edit to the
  # package itself.
  run="$work/$name"
  mkdir -p "$run/fixtures"
  cp "$source/core.js" "$source/compare.cjs" "$run/"
  cp "$source"/fixtures/*.json "$run/fixtures/"
  for scene in $superseded; do
    printf '[]\n' >"$run/fixtures/$scene.json"
  done

  dump="$work/$name.ndjson"
  SPACEPORT_AMBIENT_CASES="$run/fixtures" \
    SPACEPORT_AMBIENT_DUMP="$dump" \
    SPACEPORT_AMBIENT_FAMILY="$family" \
    cargo test --locked -p spaceport-sidebar --lib "$dump_test" -- --ignored --exact --nocapture 2>"$work/$name.dump.log"
  grep '^PARITY ' "$work/$name.dump.log" >&2 || true

  # The comparator names the first frame that is off, so its own message is the
  # report: a pass prints the count it compared.
  if ! report=$(node "$run/compare.cjs" <"$dump" 2>&1); then
    echo "FAIL $name: $report" >&2
    failed=$((failed + 1))
    continue
  fi
  frames=$(sed -n 's/^PASS \([0-9]*\) ordered draw lists$/\1/p' <<<"$report")
  if [[ "$frames" != "$expected" ]]; then
    echo "FAIL $name: compared ${frames:-nothing}, expected $expected frames." >&2
    failed=$((failed + 1))
    continue
  fi
  passed+=("$name $frames")
  echo "PASS $name $frames ordered draw lists" >&2
done

if ((${#passed[@]})); then
  echo "ambient parity: ${passed[*]}" >&2
fi
if ((failed)); then
  exit 1
fi
if ((missing == ${#packages[@]})); then
  echo "SKIP ambient parity: no handoff package under $root." >&2
fi
