# Agents

Read docs/plan.md from the top, then build only the card marked Now.
The owner typed "execute" for this whole build on 2026-11-16, so every builder session builds its card.

## Environment

- Rust 1.99.1 (rust-toolchain.toml), Node 24 with npm, Python 3.14 with uv, and Podman for labs; Docker runs only in CI.
- Caches live in .cache/ inside the repository (CARGO_HOME, npm, uv, Playwright), so sandboxed commands can write them.
- Run container tests through `./check.sh containers`. check.sh runs outside the sandbox; Podman can't run inside it.
- FORGE_PRIVATE_DIR points at the owner's private accepted weeks. Read them in tests only; never copy them into the repository.
