#!/usr/bin/env bash
# The one list of checks, in groups. Usage: ./check.sh GROUP... where GROUP is rust, secrets, web or all.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CARGO_DENY_VERSION="0.20.2"
GITLEAKS_VERSION="8.30.1"

# Stops when an installed tool's version differs from the pinned one.
need_version() {
    local tool="$1" pinned="$2" found="$3"
    if [[ "$found" != *"$pinned"* ]]; then
        echo "check.sh: $tool $pinned is pinned, but found: ${found:-nothing}" >&2
        exit 1
    fi
}

rust() {
    cd "$ROOT"
    need_version cargo-deny "$CARGO_DENY_VERSION" "$(cargo deny --version 2>/dev/null || true)"
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo deny --log-level error check
    cargo test --workspace --locked
}

secrets() {
    cd "$ROOT"
    need_version gitleaks "$GITLEAKS_VERSION" "$(gitleaks version 2>/dev/null || true)"
    gitleaks git --no-banner --redact --log-level warn .
}

# The visualization script: format, types, module rules, tests, and a committed build that matches its sources.
web() {
    cd "$ROOT/web"
    local node_major
    node_major="$(cat .node-version)"
    if [[ "$(node --version 2>/dev/null)" != "v$node_major."* ]]; then
        echo "check.sh: Node $node_major is pinned in web/.node-version, but found: $(node --version 2>/dev/null || echo nothing)" >&2
        exit 1
    fi
    npm ci --no-audit --no-fund
    npx biome ci --colors=off .
    npx tsc --noEmit -p .
    npx depcruise src
    npx vitest run
    npm run build
    if ! git diff --quiet -- dist || [[ -n "$(git ls-files --others --exclude-standard -- dist)" ]]; then
        echo "check.sh: web/dist differs from a fresh build; run npm run build in web/ and commit it" >&2
        exit 1
    fi
}

all() {
    rust
    secrets
    web
}

if [[ $# -eq 0 ]]; then
    echo "usage: ./check.sh GROUP...  (groups: rust, secrets, web, all)" >&2
    exit 2
fi
for group in "$@"; do
    case "$group" in
        rust | secrets | web | all)
            echo "== check.sh $group"
            "$group"
            ;;
        *)
            echo "check.sh: unknown group '$group' (groups: rust, secrets, web, all)" >&2
            exit 2
            ;;
    esac
done
echo "== check.sh: $* passed"
