#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/23 23:22:03.109670
#+ Revised: 	2026/12/25 11:36:00.909933
# ------------------------------------------------------------------------------


# The checks to run before every push to main: `bash packaging/ci.sh`. GitHub runs them for pull requests, releases and
# by hand (.github/workflows/ci.yml), on Windows, Linux and macOS, and builds and tests the installers there. Without a
# part: lint, coverage (which runs every test), scripts and audit.
#
#   lint      format, and Clippy with warnings as errors, with every feature and with the default ones
#   test      the tests that need no window, then every test with the desktop code
#   rendered  the real application, driven and compared with its images (GitHub, on Linux and macOS)
#   coverage  the same tests under cargo-llvm-cov, with the domain and the whole-application line gates (Windows)
#   scripts   the source files' size and docs, the Python tools' tests and lint, and the shell scripts
#   audit     cargo audit: known vulnerabilities in Cargo.lock
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

lint() {
    cargo fmt --all -- --check
    cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
    cargo clippy --locked --workspace --all-targets -- -D warnings
}

tests() {
    cargo test-headless
    cargo test --locked --workspace --all-features
}

rendered() {
    case "$(uname -s)" in
        Linux) bash packaging/linux/rendered-tests.sh ;;
        *) cargo test --locked -p orin --all-features --test desktop -- --ignored --test-threads=1 ;;
    esac
}

coverage() {
    # Test programs left from an older commit would be counted, their changed code as never run
    cargo llvm-cov clean --workspace
    cargo coverage
    cargo coverage-all
}

scripts() {
    # Git Bash's python3 on Windows is the Microsoft Store's stand-in
    local python=python3
    case "$(uname -s)" in MINGW* | MSYS*) python=python ;; esac
    "$python" -m unittest discover -s tools
    "$python" tools/code_size_check.py
    "$python" tools/module_docs_check.py
    shellcheck -x -P SCRIPTDIR packaging/*.sh packaging/*/*.sh
    bash packaging/linux/test-install-checks.sh
    local run_ruff
    if command -v uvx >/dev/null; then run_ruff=(uvx ruff@0.12.3); else run_ruff=(pipx run ruff==0.12.3); fi
    "${run_ruff[@]}" format --check tools
    "${run_ruff[@]}" check tools
}

case "${1:-}" in
    lint) lint ;;
    test) tests ;;
    rendered) rendered ;;
    coverage) coverage ;;
    scripts) scripts ;;
    audit) cargo audit ;;
    "")
        lint
        coverage
        scripts
        cargo audit
        ;;
    *) echo "usage: bash packaging/ci.sh [lint | test | rendered | coverage | scripts | audit]" >&2; exit 2 ;;
esac
