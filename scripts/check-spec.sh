#!/usr/bin/env bash
# ABOUTME: Run the specification tool tests and graph checks for local and CI use.
# ABOUTME: Keep the Python dependencies isolated from the system interpreter.
#
# The schema tests import jsonschema. They run in a private virtual
# environment at target/spec-venv holding exactly the pinned
# docs/spaceport/tools/requirements.txt, so the result never depends on what
# the system Python happens to have. The pinned jsonschema needs `python3`
# 3.10 or newer; macOS's /usr/bin/python3 is 3.9, so pip finds no matching
# version there.

set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

requirements=docs/spaceport/tools/requirements.txt
venv=target/spec-venv
stamp=$venv/requirements.txt

# The environment's interpreter: bin/ on Unix, Scripts/ on Windows.
interpreter() {
    if [ -x "$venv/bin/python" ]; then
        echo "$venv/bin/python"
    elif [ -x "$venv/Scripts/python.exe" ]; then
        echo "$venv/Scripts/python.exe"
    fi
}

python=$(interpreter)
# Rebuild the environment when it is missing or its pins changed.
if [ -z "$python" ] || ! cmp -s "$requirements" "$stamp"; then
    rm -rf "$venv"
    python3 -m venv "$venv"
    python=$(interpreter)
    if [ -z "$python" ]; then
        echo "check-spec: python3 -m venv made no interpreter in $venv" >&2
        exit 1
    fi
    "$python" -m pip install --quiet --disable-pip-version-check --requirement "$requirements"
    cp "$requirements" "$stamp"
fi

export PYTHONDONTWRITEBYTECODE=1
"$python" -m unittest discover -s docs/spaceport/tools -p 'test_*.py'
"$python" docs/spaceport/tools/spec.py check --skip-schema
