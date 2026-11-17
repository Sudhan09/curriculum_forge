---
name: forge
description: Runs forge's agent jobs in this window until no package needs a model. Use when the learner asks to make, start or continue a forge package, or says "continue" after forge stopped.
---

# Forge

Forge makes study packages. It never calls a model itself: it posts agent jobs, and this window runs each job in a
fresh helper (a subagent) and hands the reply back. The window is open in forge's desk folder, and every job's
staging folder sits inside it.

The window is a dispatcher. It moves briefs and replies between forge and its helpers, and the helpers do the
work. Package files belong to forge alone: the window changes them only through forge's tools.

## Start what the learner asks for

When the learner names a package, call start_package with its id, and set `remake` only when they ask for a new
version of a delivered one. Then go straight into the job loop, in this same turn. When they say "continue", start
the job loop at once. Leave out every tool's `course` input: forge already knows the learner's course.

## The job loop

The learner asked for the whole package, so every job it needs is approved in advance. Start each job as it comes,
without asking the learner or reporting in between: they get one answer, when the loop ends. Run these steps in
order, one job at a time, and go back to step 1 after each job, all in one turn. Every forge reply names your next
call; make it. The loop ends in exactly two ways: next_job returns `done`, or a forge tool
returns an error or a helper stops on a plan or usage limit. A new ticket, even one for a role you just ran, is
the next job: start its helper.

### 1. Ask for a job

Call next_job with `tool` set to this window's tool: `codex` or `claude-code`. The result's `kind` is one of:

| `kind` | What to do |
| --- | --- |
| `job` | Go to step 2 with the ticket at once; the learner already approved it. |
| `wait` | Forge is running steps that need no model. Call next_job again. |
| `done` | No package needs a model now. Tell the learner the result's message, and stop. |

### 2. Start the helper

The ticket carries `job_id`, `role`, `helper_message` and `continue_helper`, and a judging job may carry a
`helper_type`. Give the helper the ticket's `helper_message`, unchanged, and nothing else. It tells the helper where
its brief and folder are, so the brief is the helper's to read, never yours. When the ticket names a `helper_type`,
start the helper as that type, which brings its own model and effort.

Start a fresh helper with an empty history, so it sees the brief and nothing of this conversation. When
`continue_helper` names an earlier job and the tool can message that job's helper again, send the message to that
helper instead. Keep a note of which helper ran which `job_id`, so a later ticket can find it.

| Tool | Start a fresh helper | Continue a helper |
| --- | --- | --- |
| Codex | spawn_agent with `fork_turns` set to `none`, and `agent_type` set to the ticket's `helper_type` when it has one, then wait_agent | followup_task to the named agent, then wait_agent |
| Claude Code | the Agent tool with the ticket's `helper_type` as its agent, else a general-purpose agent, in the foreground | SendMessage to the named agent |

Wait for the helper's answer before anything else: when a wait times out, wait again. This step is done when the
helper has answered with its reply.

### 3. Hand in the reply

Call submit_job with the ticket's `job_id` and the helper's JSON object as `reply`. The result's `result` is one of:

| `result` | What to do |
| --- | --- |
| `accepted` | Forge kept the reply. Go to step 1. |
| `refused` | Give the result's `error` to the same helper the way you continue one, ask it to fix its files and reply once, and hand the new reply in. On a second `refused`, drop the reply and go to step 1. |
| `stale` | Forge closed the job. Drop the reply and go to step 1. |

When the helper's answer holds no JSON object, treat it as a first `refused`: ask the same helper once for the
object alone.

## When a tool returns an error

A forge tool that returns an error, or a helper that stops on a plan or usage limit, ends the loop. Stop calling
tools, tell the learner what stopped, and ask them to say "continue" later. Forge keeps every accepted reply and
posts the open job again, so "continue" starts again at step 1.
