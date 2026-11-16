# Software design status for curriculum_forge

Owner: Hari
Round: 1.0.0

The /software-design skill keeps this file. Each stage marks itself approved here when the owner approves it.

| Stage | Command | Doc | Status | Approved on |
| --- | --- | --- | --- | --- |
| 1 Discovery | /software-design-discovery | docs/brief.md | Approved | 2026-11-16 |
| 2 Shaping | /software-design-shaping | docs/pitch.md | Approved | 2026-11-16 |
| 3 High-level design | /software-design-hld | docs/design.md | Approved | 2026-11-16 |
| 4 Low-level design | /software-design-lld | docs/low-level-design.md | Not started | |
| 5 Planning | /software-design-plan | docs/plan.md | Not started | |
| 6 Build loop | /software-design-build | The plan's progress log | Not started | |
| 7 Closure | /software-design-closure | CHANGELOG.md | Not started | |

Status values: Not started, In progress, Waiting for approval, Approved, Reopened, Stopped.

Inputs agreed before the round: agreed.txt (grounds and the owner's 32 goals, 2026-11-16).

## Decisions at the gates

| Date | Stage | Decision | Note |
| --- | --- | --- | --- |
| 2026-11-16 | 1 Discovery | Brief approved (v1, tag brief-1) | Round 1 covers only the five AI Engineering proof weeks; all tests wait until stage 5 is approved |
| 2026-11-16 | 2 Shaping | Go; pitch approved (v2, tag pitch-1) | Size limit 29 sessions, must-haves 17; engine drives the loop; MCP is round 1's front door; warehouses are plain folders |
| 2026-11-16 | 2 Shaping (reopened from stage 3) | Pitch changed and approved (v3, tag pitch-2) | Labs run in containers (Docker or Podman) in round 1; size limit 30, must-haves 17.5 |
| 2026-11-16 | 2 Shaping (reopened from stage 3 review) | Pitch changed and approved (v4, tag pitch-3) | "Run my code" added (must-haves 18 of 30); the no-false-alarm rule covers only rules the accepted weeks followed; T2 is a hard gate after stage 5 |
| 2026-11-16 | 3 High-level design | Design approved (v5, tag design-1) | One Rust program with a TypeScript reading page; agents work in staging folders; all 14 of Sol's review findings handled, the usage gap left to T2 |

## Earlier rounds

| Round | Closed on | Change log entry |
| --- | --- | --- |
| | | |
