# Agents

Read docs/plan.md from the top, then build only the card marked Now.
The owner typed "execute" for this whole build on 2026-11-16, so every builder session builds its card.

## Commands

| Command | What it runs |
| --- | --- |
| `./check.sh all` | Every group; run it before you report a card done |
| `./check.sh rust` | cargo fmt check, Clippy with `-D warnings`, cargo-deny, every Rust test including the repository rules |
| `./check.sh secrets` | gitleaks over the whole git history |
| `cargo test -p <crate>` | One crate's tests; `-p repo-tests` runs the repository rules in tests/repo_rules.rs |

check.sh pins the cargo-deny and gitleaks versions and stops when the installed tool differs. New checks join
check.sh as a group, so CI and local runs share one list.

## Environment

- Rust 1.99.1 (rust-toolchain.toml), Node 24 with npm, Python 3.14 with uv, and Podman for labs; Docker runs only in CI.
- Caches live in .cache/ inside the repository (CARGO_HOME, npm, uv, Playwright), so sandboxed commands can write them.
- Podman can't run inside your sandbox, so you can't run container tests or `./check.sh containers` yourself. The stop gate runs
  every check, containers included, outside the sandbox when you report DONE, and shows you any failure to fix.
- FORGE_PRIVATE_DIR points at the owner's private folder: accepted/<week>/ holds each accepted week's documents, and
  calibration/ holds hand-marked texts. Read them in tests only; never copy them into the repository.

## Modules and dependency rules

Each module is one crate in the Cargo workspace. A crate may name only the project crates in its "May use" column as
normal dependencies; `every_crate_uses_only_its_allowed_crates` in tests/repo_rules.rs enforces this table, and a new
crate needs a row there. The full reasoning is in docs/low-level-design.md, sections 2 and 3.

| Crate | Path | Job | May use |
| --- | --- | --- | --- |
| files | crates/files | Atomic writes, the course lock, hashes | Nothing in the project |
| course | crates/course | Loads and checks a course once | files |
| recording | crates/recording | The recorded run's format, reading it, finding values | Nothing in the project |
| package | crates/package | A package's lifecycle and rules; decides the next action | course, files |
| checks | crates/checks | Every exact check as a pure function, judging or shadow | package, course, recording |
| page | crates/page | Renders and checks the reading page | package, course, recording |
| agents | crates/agents | Runs one agent session; defines the AiTool port | package, course, files |
| runs | crates/runs | Runs lesson code in lab containers; defines the Lab port | recording, course, package, files |
| engine | crates/engine | Runs one package's loop; defines the Clock port | package, course, recording, checks, page, agents, runs, files |
| forge | crates/forge | The program and the forge binary: api, mcp, cli, settings | engine, package, course, agents, runs, files |
| testkit | crates/testkit | FakeAiTool, FakeLab, FakeClock, fixture courses | Every product crate |
| forge-tools | tools/forge-tools | Hand-run tools: imports and calibration | course, checks, agents, recording, files |
| repo-tests | tests | The repository rules | Nothing in the project |

- testkit is only ever a dev-dependency (`testkit_is_only_a_dev_dependency`).
- package and course reach files only inside a private storage file; their rules are pure functions. checks and
  page touch no files.
- Files have no port: tests use a real temporary folder.

## Code rules

- Every crate's Cargo.toml has `[lints] workspace = true`. Clippy denies unwrap, expect, todo, unimplemented, dbg,
  printing to stdout or stderr, and `let _ =` on a must-use value.
- Tests may unwrap: an integration test file starts with
  `#![allow(clippy::unwrap_used, clippy::expect_used, reason = "tests may unwrap")]` (only the lints it needs).
- Items stay private unless marked `pub`; helpers shared inside a crate use `pub(crate)`. lib.rs is the crate's public face.
- One error enum per crate, `XxxError`, with variants named for what went wrong.
- Names use the business words in docs/low-level-design.md section 8 (Package, Finding, Learner, Session, Run).
  Yes or no values start with is, has or can; settings are FORGE_ plus the area; tests are named for the behavior
  they check.
- A test named on a card lives in a tests folder: crates/NAME/tests, tests/, web/tests or runners/python/tests.
  Container tests carry `#[ignore]` and run only in check.sh's containers group.

## Comment rule (owner's rule)

A comment or docstring on a function or type is at most two lines. It says what the function or type is, or why it
exists. Capabilities, history and run logs stay out of comments.

## Lessons

- M1.1: Tests may unwrap, but clippy.toml is not a starter file. Each integration test file therefore starts with `#![allow(clippy::expect_used, reason = "tests may unwrap")]`, listing only the lints it needs. AGENTS.md records this.
- M1.1: Cargo fails when a workspace members glob (`crates/*`, `tools/*`) matches no folder.
- M1.1: A new crate needs a row in ALLOWED in tests/repo_rules.rs, or the boundary test fails.
- M1.1: After a quick manifest experiment, run plain `cargo metadata` to refresh Cargo.lock before running with `--locked`.
- M1.1: Inside the builder sandbox, `git status` lists untracked masked files such as .bashrc, .github and .mcp.json. They are sandbox mounts, not changes from this card, so I left them alone.
- M1.1: `cargo deny check` downloads the advisory database from github.com on each run.
- M1.2: M1.2: The comment rule scans every folder except hidden ones (.loop, .cache, .git), target, node_modules, dist and `__pycache__`. Put code samples in Rust tests as `concat!` lines that start with `"`, so the scan doesn't read them as real comments.
- M1.2: M1.2: The rule counts comment lines that hold words. Lines that are only `///`, `/**`, `*/` or `"""` don't count.
- M1.2: M1.2: Claude Code won't let a builder session write .pre-commit-config.yaml in don't-ask mode, even when the card allows the path. A card that needs this file has to be done outside the builder session.
- M1.3: dependency-cruiser can't read TypeScript 7 yet, so web/ stays on TypeScript 6 until it can.
- M1.3: web/dist is checked against the index, not HEAD, so a staged fresh build passes and a stale one fails.
- M1.4: The recorder's virtual environment and Ruff cache live in .cache, so runners/python stays clean.
- M1.5: The end-to-end test fixes the job fields it speaks: next_job gives kind, job_id, role and staging_folder; submit_job answers result; delivered/v1 holds theory.md, practical.md, answers.md and page.html.
- M1.5: Canned replies for the stand-in window live in crates/testkit/fixtures/replies/ROLE, as reply.json plus files/ to copy into staging.
- M1.6: Tests that need a second process re-run their own test program on a helper test that returns at once unless its env var is set; no ignore mark needed.
- M1.6: The course lock uses the standard library's file locks (File::try_lock), so it needs no extra crate.
- M1.7: testkit::fixture_course copies a fixture course into a temporary folder that is deleted when dropped; tests change only the copy.
- M1.7: The fixture lab pins python:3.14-slim by its multi-arch digest sha256:ac25e5af..., pulled and checked with Podman on 2026-11-16.
- M1.8: Generated schemas are refreshed with FORGE_WRITE_SCHEMAS=1 cargo test -p repo-tests generated_schemas_are_current; the rule fails while one is stale.
- M1.8: The recorder writes steps as JSON lines (Step::parse_lines); runs wraps them into a RecordedRun with the id, image digest, output and exit code.
- M1.9: Package::commit_until stops the commit protocol at a stage, so tests stand in for a crash without killing a process.
- M1.10: next_action reads only the committed index and phase; each step's evidence is a committed file (brief.json, code/, runs/, drafts/, examination.json, conditions.json, acceptance.json, certificate.json, admission.json, commit.json, delivered/).
- M1.11: A check's implementation hash is the SHA-256 of its own source file (include_str!), so editing a check makes its old reports stale.
- M1.11: Every check is shadow until M6.1 gives checks their modes from modes.json.
- M1.12: page::verify scans real tags only: document text is escaped, so a < in text never starts a tag, and the shipped script is left out of the scan.
- M1.13: Job desk tests play the learner's window inside the Timing sleep callback: take, write under out/, submit; no threads needed.
- M1.13: A helper writes its files under the staging folder's out/ at their package paths, and the reply lists those paths in files.
- M1.14: Rootless Podman here runs the lab with --network none, --read-only, --cap-drop all and --memory, in about 0.3 seconds a run.
- M1.14: Lab output pipes are drained on their own threads, so a chatty script never stalls into a false timeout.
- M1.15: engine::OnFirstUse makes the job desk and the lab only when a step needs them; a committed package delivers with both broken.
- M1.15: testkit::FakeClock moves time forward on sleep, so waits in the loop cost no real time.
- M1.16: The toml crate pulls two winnow versions, which cargo-deny refuses; forge reads its flat settings.toml with a small reader instead.
- M1.16: start-package checks the course lock, spawns forge job detached, and returns; the job's stderr goes to packages/ID/job.stderr.log.
- M1.17: CI installs cargo-deny with taiki-e/install-action and gitleaks from its release, checked against the published SHA-256; every action is pinned by a full commit hash, which a repository rule checks.
- M1.18: forge mcp is a small hand-written JSON-RPC loop over standard input and output; next_job long-polls up to 50 seconds and answers done only when every requested package is delivered.
- M1.18: The end-to-end test runs in about 10 seconds: the job desk polls every 2 seconds and Podman records the script in under a second.
- M2.1: Condition::move_to is the only way a condition changes; the allowed moves and their actors are one match, so the chart has one home.
