# curriculum_forge

curriculum_forge plans a course for a learner and writes each study package of it clean, sized and tailored to
that learner. A package is one week of study: Theory, a Practical and its Answers, with real lesson code that runs
in a locked-down lab and pictures that step through each run, all on one reading page.

Status: round 1 is being built. It proves the engine on five weeks of the owner's AI Engineering course. The plan
and its progress log are in [docs/plan.md](docs/plan.md).

## Why it exists

Two earlier projects each solved half of the job. study_master aimed at any subject and any learner, but never
delivered a clean package on a real model. The repo engine delivered 30 of 30 weeks clean, but one week took about
four hours and half of a top AI plan's five-hour window. curriculum_forge keeps the first one's aim and the
second one's reliability, at least ten times cheaper.

It gets there by driving a few fresh AI agents with small briefs from fixed code. The engine runs every exact
check as code, an independent Reviewer checks every package, and nothing is delivered while any finding is open.
A usage limit only pauses the work; finished steps are never lost.

## How it is used

The learner asks Claude Code or Codex, through the forge skill, to make the next package. The skill calls forge's
MCP server, which starts the engine in the background on the learner's own AI plan. Everything stays on the
learner's computer.

## Setup

1. Install the tools: rustup (rust-toolchain.toml pins Rust), Node 24 with npm, Python 3.14 with uv, Podman or
   Docker for labs, and cargo-deny and gitleaks at the versions check.sh pins.
2. Sign in to Codex or Claude Code. forge never holds a login; the AI tool keeps its own.
3. Copy settings.example.toml to `~/.config/curriculum_forge/settings.toml` and set the course folder, the AI
   tool and the model. Any setting can also come from an environment variable of the same name.
4. Build forge with `cargo build --release`.
5. Run `./check.sh all` to check everything, as CI does.
6. Optional: run `pre-commit install` for the quick checks before each commit.

## Help

- [AGENTS.md](AGENTS.md) holds the commands, the module table and the code rules.
- [docs/](docs) holds the brief, the pitch, both designs and the plan.
- For anything else, open an issue in the GitHub repository.

## Who runs it

Hari owns curriculum_forge, decides its rules, and is its first learner. AI agents build it one plan card at a
time, and Hari approves each design stage and the finished build.
