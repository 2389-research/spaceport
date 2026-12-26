default:
    @just --list

# Launch the bundle so macOS reads its identity and privacy declarations.
run *args:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ "$(uname -s)" != Darwin ]; then
        # The app starts chats with sheprd-acp beside its executable.
        cargo build --locked --release -p spaceport-acp
        exec cargo run --locked --release -p spaceport-gpui -- {{args}}
    fi
    {{just_executable()}} bundle release
    # Open the bundle instead of executing its binary: macOS asks for Local
    # Network access (Bonjour, SSH hosts on the LAN) only for an app it
    # launched, and denies a binary started from a shell without asking.
    # Output still reaches this terminal; Ctrl-C quits the app.
    app="$PWD/target/release/Spaceport.app"
    out=/dev/null
    if [ -t 0 ]; then out=$(tty); fi
    env_args=()
    while IFS= read -r variable; do
        env_args+=(--env "$variable")
    done < <(env | grep -E '^(RUST_LOG|RUST_BACKTRACE|HERDR_[A-Z0-9_]*)=' || true)
    trap 'pkill -f "^$app/Contents/MacOS/spaceport" || true' INT TERM
    open -n -W --stdout "$out" --stderr "$out" ${env_args[@]+"${env_args[@]}"} "$app" --args {{args}}

run-debug *args:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ "$(uname -s)" != Darwin ]; then
        cargo build --locked -p spaceport-acp
        exec cargo run --locked -p spaceport-gpui -- {{args}}
    fi
    {{just_executable()}} bundle debug
    exec target/debug/Spaceport.app/Contents/MacOS/spaceport {{args}}

format:
    cargo fmt --all

format-check:
    cargo fmt --all -- --check

# Check both feature sets so optional test and platform code stays honest.
lint:
    cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
    cargo clippy --locked --workspace --all-targets --no-default-features -- -D warnings

test:
    cargo test --locked --workspace
    cargo test --locked --workspace --all-features

# The same suites under cargo-nextest, a process per test (see .config/nextest.toml).
# Doctests do not run here; `just test` remains the CI gate.
nextest *args:
    cargo nextest run --locked --workspace {{args}}
    cargo nextest run --locked --workspace --all-features {{args}}

# Verify fold continuity with an explicitly selected Duo and disposable SSH session.
test-ios-duo $device:
    #!/usr/bin/env bash
    set -euo pipefail
    for field in SSH_HOST SSH_PORT SSH_USER SSH_PASSWORD SSH_FINGERPRINT DUO_SESSION; do
        variable="TEST_RUNNER_SPACEPORT_TEST_${field}"
        if [[ -z ${!variable:-} ]]; then
            echo "Set $variable for the disposable Herdr fixture. See mobile/README.md." >&2
            exit 2
        fi
    done
    ./mobile/build-apple --release
    xcodebuild test -project mobile/apple/SpaceportMobile.xcodeproj -scheme SpaceportMobile \
        -destination "platform=iOS Simulator,id=$device" -parallel-testing-enabled NO \
        -only-testing:SpaceportMobileUITests/SessionWorkflowTests/testDuoKeepsReviewerInputWhenFolding \
        -only-testing:SpaceportMobileUITests/SessionWorkflowTests/testDuoTerminalControlsUseAvailableHeight \
        -only-testing:SpaceportMobileUITests/SessionWorkflowTests/testHeaderHomeReturnsToSessionList

# Explicit opt-in: launches and cleans up its own isolated daemon only.
test-live binary:
    HERDR_TEST_BINARY="{{binary}}" cargo test --locked -p spaceport-client --test live -- --ignored --nocapture

# Explicit opt-in: runs its own herdr-core (Herdr 2) in a private home and
# socket, and stops only that core.
test-core binary:
    HERDR_CORE_TEST_BINARY="{{binary}}" cargo test --locked -p spaceport-core-client live -- --ignored --nocapture

# Opens a real native window; requires an active desktop. Uses an isolated daemon.
test-gui binary:
    HERDR_TEST_BINARY="{{binary}}" cargo test --locked -p spaceport-gpui --features integration-test --test live_gui -- --ignored --nocapture --test-threads=1

# Repeat the Linux suite under CPU pressure in a container, where scheduling
# races reproduce that a fast machine hides. Needs Docker; nothing else.
stress-linux iterations="30" cpus="0.5" filter="":
    bash scripts/stress-linux.sh {{iterations}} {{cpus}} {{filter}}

# Native font/glyph regression across repeated frames and sizes; no daemon needed.
test-sidebar:
    cargo test --locked -p spaceport-gpui --features integration-test --test live_gui native_sidebar -- --ignored --nocapture --test-threads=1

# Real AppKit events and glyphs; requires macOS WindowServer, but no unlocked desktop.
test-sidebar-routing:
    cargo test --locked -p spaceport-gpui --features integration-test --test live_gui sidebar_routing::native_host_routing -- --ignored --exact --nocapture --test-threads=1

# Isolated macOS/Windows native benchmark; budget in calibrated milliseconds.
test-perf budget="30":
    #!/usr/bin/env bash
    set -euo pipefail
    case "$(uname -s)" in
        Darwin|MINGW*|MSYS*|CYGWIN*) ;;
        *) echo "Native performance requires macOS or Windows event delivery." >&2; exit 2 ;;
    esac
    test_filter=dense_terminal_sidebar_performance
    if [[ ${HERDR_PERF_UNCACHED+x} ]]; then test_filter=reference_terminal_sidebar_performance; fi
    HERDR_PERF_P95_MS="{{budget}}" cargo test --locked --release -p spaceport-gpui --features integration-test --test performance_gui "$test_filter" -- --ignored --nocapture --exact

# Assert the recorded chat budgets; see docs/spaceport/evidence/acp-c0c-baseline.md.
# The defaults are one machine's release numbers; pass your own to compare.
test-chat-perf update="10" reconnect="1000" command="200" bytes="65536":
    #!/usr/bin/env bash
    set -euo pipefail
    SPACEPORT_ACP_PERF_UPDATE_US="{{update}}" \
    SPACEPORT_ACP_PERF_RECONNECT_US="{{reconnect}}" \
    SPACEPORT_ACP_PERF_COMMAND_US="{{command}}" \
    SPACEPORT_ACP_PERF_SNAPSHOT_BYTES="{{bytes}}" \
    cargo test --locked --release -p spaceport-acp --bins performance -- --nocapture --test-threads=1

# Rex baselines: first paint, live paint, reconnect, roster, pane projection and key to paint.
test-perf-rex:
    cargo test --locked --release -p spaceport-rex-client --all-features --lib performance -- --nocapture --test-threads=1

# Rex performance gate: the release decoder suite against each cell's recorded p95
# times 1.5, read from docs/spaceport/evidence/rex-p1-perf-baselines.json. Set a
# SPACEPORT_REX_PERF_* variable to compare against your own number. Advisory and
# not in `just ci`: a shared runner reads two to three times the recorded p95.
check-rex-perf:
    #!/usr/bin/env bash
    set -euo pipefail
    budgets="$(python3 scripts/rex-perf-budgets.py)"
    eval "$budgets"
    cargo test --locked --release -p spaceport-rex-client --all-features --lib performance -- --nocapture --test-threads=1

# The #1053 Rex failure scenarios that need no server: control, data, watch and replay faults.
test-rex-failures:
    cargo test --locked -p spaceport-rex-client --all-features --lib -- control::tests:: control::attachment::tests:: control::projection::tests:: replay::tests:: tests::watch:: tests::control:: tests::compat:: tests::scenarios:: performance

# Golden parity for the Duty Cycle, Far Reach, Night Shift and Nearfield against
# the handoffs' own compare.cjs; needs a handoff root and Node, else skips.
ambient-parity root="/tmp/handoffs":
    bash scripts/ambient-parity.sh "{{root}}"

build-release:
    cargo build --locked --release -p spaceport-gpui -p spaceport-acp

# Compile and install the release executable into Cargo's bin directory.
[unix]
install:
    cargo install --locked --force --path crates/spaceport-gpui --bin spaceport
    cargo install --locked --force --path crates/spaceport-acp

# Only installation bypasses the POSIX shell used by the other recipes.
[windows]
[extension(".cmd")]
install:
    #!cmd.exe /c
    cargo install --locked --force --path crates/spaceport-gpui --bin spaceport || exit /b 1
    cargo install --locked --force --path crates/spaceport-launcher || exit /b 1
    cargo install --locked --force --path crates/spaceport-acp || exit /b 1

# Regenerate circular Linux artwork on any platform (Python standard library).
icons-linux:
    python3 scripts/generate-linux-icons.py

# Regenerate the Windows executable icons and the installer's images (Python
# standard library and rsvg-convert).
icons-windows:
    python3 scripts/generate-windows-icons.py
    python3 scripts/generate-installer-images.py

# Regenerate all checked-in artwork on macOS (requires brew install librsvg).
icons: icons-linux icons-windows
    swift scripts/generate-icons.swift

# Validate committed platform artwork without invoking native image generators.
check-artwork:
    PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s assets/icons -p 'test_*.py'

# Local, unsigned bundle with the app's companions beside it.
# Never installs or starts a daemon.
bundle profile="release" features="":
    #!/usr/bin/env bash
    set -euo pipefail
    test "$(uname -s)" = Darwin
    case "{{profile}}" in
        release) flags=--release ;;
        debug) flags= ;;
        *) echo "Unknown profile: {{profile}} (release or debug)" >&2; exit 2 ;;
    esac
    app=target/{{profile}}/Spaceport.app
    gui=(cargo build --locked $flags --target-dir target -p spaceport-gpui --features "{{features}}")
    model=
    if [ "{{profile}}" = debug ] && [ "$(uname -m)" = arm64 ]; then
        # Cargo may have several build directories. Use the companion for this exact build.
        model=$("${gui[@]}" --message-format=json-render-diagnostics | jq -r '
            select(.reason == "build-script-executed" and (.cfgs | index("briefing_model")))
            | .out_dir + "/briefing-model"')
    else
        "${gui[@]}"
    fi
    cargo build --locked $flags --target-dir target -p spaceport-acp
    mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
    # Replace the executables rather than rewrite them in place: macOS keeps
    # a signed file's old signature with its inode, so reading the rewritten
    # pages kills the reader, and a chat still running the old sheprd-acp
    # keeps its own copy.
    rm -f "$app/Contents/MacOS/spaceport" "$app/Contents/MacOS/sheprd" "$app/Contents/MacOS/herdr-gpui" "$app/Contents/MacOS/sheprd-acp" "$app/Contents/MacOS/herdr-acp"
    cp target/{{profile}}/spaceport "$app/Contents/MacOS/spaceport"
    rm -f "$app/Contents/MacOS/briefing-model"
    if [ -n "$model" ]; then
        cp "$model" "$app/Contents/MacOS/briefing-model"
    fi
    # Chats the app starts run the sheprd-acp beside its executable.
    cp target/{{profile}}/sheprd-acp "$app/Contents/MacOS/sheprd-acp"
    # A stale development bundle must not keep a previously packaged Core.
    rm -f "$app/Contents/MacOS/herdr-core"
    cp assets/macos/Info.plist "$app/Contents/Info.plist"
    for lproj in assets/macos/*.lproj; do
        if [[ -d "$lproj" ]]; then cp -R "$lproj" "$app/Contents/Resources/"; fi
    done
    # LaunchServices and the Dock cache icons by bundle ID, so every worktree
    # build sharing the release ID competed with the installed app's icon.
    plutil -insert CFBundleIdentifier -string "$(cat crates/spaceport-gpui/development-app-id)" "$app/Contents/Info.plist"
    plutil -replace CFBundleName -string Spaceport "$app/Contents/Info.plist"
    plutil -replace CFBundleDisplayName -string Spaceport "$app/Contents/Info.plist"
    icons=$(python3 scripts/release/build-icon.py macos "$app/Contents/MacOS/spaceport")
    cp "${icons%$'\n'*}" "$app/Contents/Resources/Sheprd.icns"
    cp "${icons##*$'\n'}" "$app/Contents/Resources/Assets.car"
    plutil -lint "$app/Contents/Info.plist"
    # The linker's ad-hoc signature names the bare executable and binds no
    # Info.plist, so services that trust the bundle ID refuse the app:
    # notification authorization fails without a prompt. Ad-hoc sign the
    # assembled bundle so its identity is spaceport.development.
    codesign --force --sign - "$app"

# Link the actual optimized application and exercise its CLI without a desktop.
test-build: build-release
    cargo test --locked --release -p spaceport-gpui --test cli

# Fail on source files over 1,000 lines.
check-file-size:
    bash scripts/check-file-size.sh

# Fail when a `keep-sorted start`/`end` region is out of order.
check-sorted:
    python3 scripts/test_check_sorted.py
    python3 scripts/check-sorted.py

# Fail when a Fluent message is unused, a migrated module shows English, or
# a platform file names other languages (docs/i18n.md). The build, not this,
# rejects a malformed `.ftl` file.
check-i18n:
    PYTHONDONTWRITEBYTECODE=1 python3 scripts/test_check_i18n.py
    python3 scripts/check-i18n.py

# Fail when a crate breaks a machine-checked convention: manifest
# description, workspace dependency versions, GPUI layering, error exports,
# inline tests, string errors, or sleeping tests (scripts/check-conventions.py).
check-conventions:
    python3 scripts/test_check_conventions.py
    python3 scripts/check-conventions.py

# Fail when the Vibes control catalog has drifted from the tree it points at:
# a toolkit source with no row and no reason, a stale path, a duplicate entry
# or a renamed symbol (crates/spaceport-widgets/README.md). Also check the
# agent status evidence for missing cases, unsupported claims and missing notes.
check-widget-catalog:
    PYTHONDONTWRITEBYTECODE=1 python3 scripts/test_widget_catalog.py
    python3 scripts/widget-catalog.py --check

# The architecture map: every workspace crate and what it owns, read from
# each Cargo.toml's description.
crates:
    @cargo metadata --no-deps --format-version 1 | python3 -c 'import json, sys; [print(p["name"].ljust(28), p["description"]) for p in sorted(json.load(sys.stdin)["packages"], key=lambda p: p["name"])]'

# Sort every `keep-sorted start`/`end` region in place.
sort:
    python3 scripts/check-sorted.py --fix

# Fail when GitHub issues and the spaceport-crew board disagree: an open
# issue with no card, or a done card on an open issue (g1414). Needs gh and
# $ARTIFACT_HOST_URL; reverse drifts are listed, never fixed.
check-board-sync:
    PYTHONDONTWRITEBYTECODE=1 python3 scripts/test_check_board_sync.py
    python3 scripts/check-board-sync.py

# Fail when the Spaceport specification's cross-file references, evidence
# paths or generated views are out of step (docs/spaceport/tools/README.md).
# Runs the tool tests in a virtual environment with the pinned requirements.
check-spec:
    scripts/check-spec.sh

ci: format-check check-file-size check-sorted check-conventions check-just-operations check-i18n check-widget-catalog check-spec check-artwork lint test

# Fail when a justfile recipe is missing from docs/just-operations.md, or the
# guide names a recipe the justfile does not define.
check-just-operations:
    python3 scripts/test_check_just_operations.py
    python3 scripts/check-just-operations.py

# Tools are listed in scripts/setup-ci.sh; Docker for lint-linux is only checked.
# Install the tools local CI-equivalent runs need, on macOS or Ubuntu.
setup-ci:
    bash scripts/setup-ci.sh

# Cross type-check the Windows target without a Windows machine. CI lints the
# MSVC target on a Windows runner; this uses the GNU target because a Mac or
# Linux host cannot supply the MSVC C toolchain some dependencies build against.
# Needs `rustup target add x86_64-pc-windows-gnu` and mingw-w64
# (`brew install mingw-w64`, or `apt install gcc-mingw-w64-x86-64`).
lint-windows:
    CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc \
    AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar \
    cargo clippy --locked --workspace --all-targets --all-features \
        --target x86_64-pc-windows-gnu -- -D warnings
    CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc \
    AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar \
    cargo clippy --locked --workspace --all-targets --no-default-features \
        --target x86_64-pc-windows-gnu -- -D warnings

# Clippy for Linux in the Ubuntu 24.04 that CI uses, from any host with Docker.
# A cfg gate that is wrong only on Linux is invisible from macOS, and
# lint-windows only covers Windows. The container runs the host architecture;
# pass a platform, for example linux/amd64 on Apple Silicon, for the other one.
lint-linux platform="":
    bash scripts/lint-linux.sh {{platform}}

# Audit the GitHub workflows for injection, over-broad permissions, and unpinned actions.
audit-workflows:
    zizmor .github/

# License, advisory, and source checks over the dependency graph.
audit-deps:
    cargo deny check

# Check commit subjects the way CI does; the changelog is generated from them.
check-commits base="origin/main":
    python3 scripts/release/check-commit-messages.py range "{{base}}..HEAD"

# Report what upstream sheprd changed since the last reviewed snapshot, with the
# cheapest port first (scripts/upstream-census.py). Fetches upstream's commits
# blob-free — no blobs, no tags — then writes
# docs/investigations/upstream-census-<date>.md and advances the state file the
# next run starts from.
upstream-census:
    python3 scripts/test_upstream_census.py
    git fetch --filter=blob:none --no-tags upstream main
    python3 scripts/upstream-census.py --write-state

# Install the hooks, and the merge settings that cut repeated conflict work,
# for this checkout and every worktree of it.
hooks:
    git config core.hooksPath .githooks
    git config rerere.enabled true
    git config rerere.autoupdate true
    git config merge.cargo-lock.name "Cargo.lock: keep one side, then rebuild with Cargo"
    git config merge.cargo-lock.driver "bash scripts/git/merge-cargo-lock.sh %O %A %B"
    @echo "Hooks, rerere, and the Cargo.lock merge driver are configured."

# Whether the release gate would allow VERSION at SHA; names what is missing.
release-gate version sha="HEAD":
    python3 scripts/release/release-gate.py {{version}} {{sha}}

# What changed since the last release tag, straight from git history.
changelog-unreleased:
    git-cliff --config cliff.toml --unreleased

# The whole generated changelog; it is never tracked in git.
changelog:
    git-cliff --config cliff.toml

# Local signed/notarized preview; uses the installed identity, never publishes.
dmg $VERSION profile="debug" architecture="arm64":
    bash scripts/release/build-macos.sh "$VERSION" "{{profile}}" "{{architecture}}" installed

# Static checks and mocked release tests; does not dispatch or publish anything.
release-check:
    for script in scripts/*.sh scripts/release/*.sh; do bash -n "$script" || exit; done
    PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts/release/tests -v
    PYTHONDONTWRITEBYTECODE=1 python3 scripts/release/test-release-security.py
    actionlint .github/workflows/*.yml
    zizmor .github/
    git diff --check

# The gpui bin's unit/integration tests, filtered: the common focused loop.
# Repetitions for flake-hunting: just test-gpui endpoint:: 10
test-gpui filter="package = spaceport" repetitions="1":
    #!/usr/bin/env bash
    set -euo pipefail
    bin="$(cargo test --locked -p spaceport-gpui --bin spaceport --no-run 2>/dev/null | grep -m1 -oE '/[^ ]*deps/spaceport-[0-9a-f]+' || true)"
    if [ -z "$bin" ]; then echo "no test binary; build failed" >&2; exit 1; fi
    for i in $(seq 1 {{repetitions}}); do
        if [ {{repetitions}} -gt 1 ]; then echo "--- run $i/{{repetitions}} ---"; fi
        "$bin" --quiet {{filter}}
    done

# The small-crate suites workers touch most, in one command.
test-protocol:
    cargo test --locked -p spaceport-protocol -p spaceport-chat-protocol -p spaceport-client -p spaceport-core-client -p spaceport-control-protocol

# The release-scripts suite the way CI runs it (cwd matters: repo root).
test-release-scripts:
    PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts/release/tests

# The specification package's own checks (cwd matters: docs/spaceport).
check-spec-tools:
    cd docs/spaceport && python3 tools/test_spec.py && python3 tools/spec.py check --skip-schema

# The deterministic endpoint lifecycle loop, loaded: flake-hunting harness.
stress-gpui filter="endpoint::" repetitions="10" cores="10":
    #!/usr/bin/env bash
    set -euo pipefail
    sysproc="$(sysctl -n hw.ncpu 2>/dev/null || nproc)"
    cores="{{cores}}"; [ "$cores" -le "$sysproc" ] || cores="$sysproc"
    for i in $(seq "$cores"); do yes > /dev/null & done
    trap 'kill %1 2>/dev/null; wait 2>/dev/null' EXIT
    {{just_executable()}} test-gpui "{{filter}}" {{repetitions}}
