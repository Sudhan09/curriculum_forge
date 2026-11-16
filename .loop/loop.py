#!/usr/bin/env python3
"""The build loop driver: runs the approved plan one sub-task at a time with one builder agent.
It alone checks, commits, pushes, and calls the owner; the agent only changes files."""
import json
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
from datetime import datetime
from pathlib import Path

ROOT = Path(subprocess.run(["git", "rev-parse", "--show-toplevel"],
                           capture_output=True, text=True, check=True).stdout.strip())
LOOP = ROOT / ".loop"
RUN = LOOP / "run"
CFG = json.loads((LOOP / "config.json").read_text())
PLAN = ROOT / CFG["plan"]
ALWAYS_PROTECTED = [".loop", CFG["plan"], ".git/hooks", ".git/config"]

TEST_FILE = re.compile(r"(^|/)(tests?|__tests__|spec)/|(^|/)test_[^/]*$|_test\.\w+$"
                       r"|\.(test|spec)\.[jt]sx?$|Tests?\.(java|cs|kt)$")
SKIP_MARK = re.compile(r"pytest\.mark\.(skip|xfail)|pytest\.(skip|xfail)\(|unittest\.(skip|expectedFailure)"
                       r"|\b(it|test|describe)\.(skip|only)\(|\bx(it|describe|test)\(|@Disabled|@Ignore"
                       r"|t\.Skip\(|#\[ignore\]|Skip\s*=")
STATUS = re.compile(r"^STATUS:\s*(DONE|BLOCKED|SURPRISE)\b", re.M)


class Stop(Exception):
    """Ends the run with a message for the owner."""


def git(*args):
    """Runs git in the repository and returns its output."""
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()


def sh(cmd, cwd=ROOT):
    """Runs a check command and returns its exit code and output, counting a timeout as a failure."""
    try:
        r = subprocess.run(cmd, shell=True, cwd=cwd, capture_output=True, text=True,
                           timeout=CFG.get("check_timeout_s", 1800))
        return r.returncode, r.stdout + r.stderr
    except subprocess.TimeoutExpired:
        return 124, f"Timed out after {CFG.get('check_timeout_s', 1800)} seconds: {cmd}"


def tail(text, lines=60):
    """Keeps the end of a long output, where errors usually are."""
    return "\n".join(text.strip().splitlines()[-lines:])


def inbox(msg):
    """Tells the owner something: a line in the inbox file, the terminal, and the notify command."""
    RUN.mkdir(parents=True, exist_ok=True)
    with open(RUN / "inbox.md", "a") as f:
        f.write(f"- {datetime.now():%Y-%m-%d %H:%M} {msg}\n")
    print(msg, flush=True)
    if CFG.get("notify"):
        try:
            subprocess.run(shlex.split(CFG["notify"]) + [msg[:1000]], timeout=60)
        except (OSError, subprocess.SubprocessError) as e:
            print(f"The notify command failed: {e}", flush=True)


# The plan doc


def section(text, heading):
    """Finds the start and end of the section under the first heading that matches."""
    m = re.search(heading, text, re.M)
    if not m:
        return None
    level = len(re.match(r"#+", m.group(0)).group(0))
    for h in re.finditer(r"^(#{1,6}) ", text[m.end():], re.M):
        if len(h.group(1)) <= level:
            return m.start(), m.end() + h.start()
    return m.start(), len(text)


def fields(chunk):
    """Reads a two-column table of fields into a dictionary."""
    out = {}
    for line in chunk.splitlines():
        if not line.strip().startswith("|"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) >= 2 and cells[0] and not set(cells[0]) <= set("-: "):
            out.setdefault(cells[0], cells[1])
    return out


def card_heading(cid):
    return rf"^#### {re.escape(cid)}\. .+$"


def main_heading(mid):
    return rf"^### {re.escape(mid)}\. .+$"


def cards(text):
    """Lists the sub-task cards in plan order."""
    out = []
    for m in re.finditer(r"^#### (M\d+\.\d+)\. (.+)$", text, re.M):
        start, end = section(text, card_heading(m.group(1)))
        card = fields(text[start:end])
        card.update(id=m.group(1), title=m.group(2).strip(), main=m.group(1).split(".")[0])
        out.append(card)
    return out


def mains(text):
    """Lists the main tasks in plan order with their status and main check."""
    out = []
    for m in re.finditer(r"^### (M\d+)\. (.+)$", text, re.M):
        start, end = section(text, main_heading(m.group(1)))
        head = text[start:end].split("\n#### ")[0]
        status = re.search(r"^Status:\s*(\S+)", head, re.M)
        check = re.search(r"^Main check:.*?`([^`]+)`", head, re.M)
        out.append({"id": m.group(1), "title": m.group(2).strip(), "text": head.strip(),
                    "status": status.group(1) if status else "", "check": check.group(1) if check else None})
    return out


def plan_status(text):
    top = text[:re.search(r"^## ", text, re.M).start()] if re.search(r"^## ", text, re.M) else text
    m = re.search(r"^Status:\s*(\S+)", top, re.M)
    return m.group(1) if m else ""


def set_plan_status(text, value):
    m = re.search(r"^## ", text, re.M)
    cut = m.start() if m else len(text)
    return re.sub(r"^Status:.*$", f"Status: {value}", text[:cut], count=1, flags=re.M) + text[cut:]


def set_card_status(text, cid, value):
    start, end = section(text, card_heading(cid))
    part = re.sub(r"^(\|\s*Status\s*\|)[^|\n]*\|", rf"\g<1> {value} |", text[start:end], count=1, flags=re.M)
    return text[:start] + part + text[end:]


def set_main_status(text, mid, value):
    start, end = section(text, main_heading(mid))
    cut = text.find("\n#### ", start, end)
    cut = end if cut == -1 else cut
    part = re.sub(r"^Status:.*$", f"Status: {value}", text[start:cut], count=1, flags=re.M)
    return text[:start] + part + text[cut:]


def add_progress(text, task, what, kind):
    """Adds one row to the progress log table, replacing the empty template row."""
    sec = section(text, r"^## .*Progress log.*$")
    if not sec:
        raise Stop("The plan has no Progress log section.")
    start, end = sec
    lines = text[start:end].rstrip("\n").split("\n")
    row = f"| {datetime.now():%Y-%m-%d %H:%M} | {task} | {what} | {kind} |"
    rows = [i for i, line in enumerate(lines) if line.strip().startswith("|")]
    if rows and re.fullmatch(r"\|(\s*\|)+", lines[rows[-1]].strip()):
        lines[rows[-1]] = row
    elif rows:
        lines.insert(rows[-1] + 1, row)
    else:
        lines.append(row)
    rest = text[end:]
    return text[:start] + "\n".join(lines) + ("\n\n" if rest else "\n") + rest


def progress_rows(text, n=5):
    sec = section(text, r"^## .*Progress log.*$")
    if not sec:
        return ""
    rows = [line for line in text[sec[0]:sec[1]].splitlines()
            if line.strip().startswith("|") and not re.fullmatch(r"\|[\s|:-]*\|", line.strip())]
    return "\n".join(rows[1:][-n:]) or "None yet."


def standing_checks(text):
    """Reads the commands in the plan's standing checks table."""
    sec = section(text, r"^## .*Standing checks.*$")
    if not sec:
        raise Stop("The plan has no Standing checks section.")
    return [m.group(1) for line in text[sec[0]:sec[1]].splitlines()
            if line.strip().startswith("|") for m in [re.search(r"`([^`]+)`", line)] if m]


def allowed(card):
    return [p.strip().strip("`").strip().rstrip("/") for p in card.get("Touches", "").split(",") if p.strip()]


def inside(path, roots):
    return any(path == r or path.startswith(r + "/") for r in roots)


# One builder session


def settings_for(card, reviewer=False):
    """Writes the session's permission, sandbox, and hook settings, and returns the file path."""
    allow = allowed(card) if card else []
    protected = [p for p in CFG.get("protected", []) if not any(inside(a, [p]) for a in allow)]
    deny_edit = [r for p in ALWAYS_PROTECTED + protected for r in (f"Edit(./{p})", f"Edit(./{p}/**)")]
    deny_read = [f"Read(./{p})" for p in CFG.get("secrets", [])]
    base = {"sandbox": {"enabled": True, "failIfUnavailable": True, "allowUnsandboxedCommands": False,
                        "network": {"allowedDomains": CFG.get("network_domains", [])}}}
    for key, extra in CFG.get("sandbox_extra", {}).items():
        base["sandbox"][key] = {**base["sandbox"].get(key, {}), **extra}
    deny_read += CFG.get("deny_extra", [])
    if reviewer:
        base["permissions"] = {"allow": ["Read", "Grep", "Glob", "Bash(git diff *)", "Bash(git log *)",
                                         "Bash(git show *)"],
                               "deny": ["Edit", "Write", "NotebookEdit", "Agent", "WebFetch", "WebSearch"]
                               + deny_read}
    else:
        hook = 'python3 "$CLAUDE_PROJECT_DIR/.loop/hooks.py"'
        base["permissions"] = {"allow": ["Read", "Grep", "Glob", "Edit", "Write", "Bash"],
                               "deny": ["Agent", "WebFetch", "WebSearch"] + deny_read + deny_edit
                               + [f"Bash(git {c} *)" for c in ("commit", "push", "reset", "checkout", "switch",
                                                               "rebase", "stash", "clean", "restore", "tag")]}
        base["hooks"] = {
            "PreToolUse": [{"matcher": "Edit|Write|NotebookEdit|MultiEdit",
                            "hooks": [{"type": "command", "command": f"{hook} scope"}]}],
            "Stop": [{"hooks": [{"type": "command", "command": f"{hook} stop",
                                 "timeout": CFG.get("check_timeout_s", 1800)}]}]}
    path = RUN / ("review-settings.json" if reviewer else "settings.json")
    path.write_text(json.dumps(base, indent=2))
    return path


def run_agent(prompt, settings, turns, budget, label):
    """Runs one headless Claude session, logs its id for the owner, and returns its result."""
    cmd = [CFG.get("claude", "claude"), "-p", prompt, "--output-format", "json", "--permission-mode", "dontAsk",
           "--settings", str(settings), "--max-turns", str(turns), "--max-budget-usd", str(budget)]
    try:
        r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=CFG.get("session_timeout_s", 7200))
        data = json.loads(r.stdout)
    except subprocess.TimeoutExpired:
        data = {"result": "", "note": "The session timed out."}
    except json.JSONDecodeError:
        data = {"result": "", "note": tail(r.stdout + r.stderr, 20)}
    ledger = RUN / "ledger.json"
    spent = json.loads(ledger.read_text())["usd"] if ledger.exists() else 0.0
    ledger.write_text(json.dumps({"usd": spent + float(data.get("total_cost_usd") or 0)}))
    with open(RUN / "sessions.md", "a") as f:
        f.write(f"- {datetime.now():%Y-%m-%d %H:%M} {label}: session {data.get('session_id', 'unknown')}, "
                f"about ${float(data.get('total_cost_usd') or 0):.2f}\n")
    return data


def build_prompt(card, text, notes):
    start, end = section(text, card_heading(card["id"]))
    main = next(m for m in mains(text) if m["id"] == card["main"])
    values = {"ID": card["id"], "ALLOWED": ", ".join(allowed(card)), "CARD": text[start:end].strip(),
              "MAIN": main["text"], "PROGRESS": progress_rows(text), "ATTEMPTS": "\n\n".join(notes) or "None."}
    prompt = (LOOP / "session-prompt.md").read_text()
    for key, value in values.items():
        prompt = prompt.replace(f"<<{key}>>", value)
    return prompt


def red_check(card, tests):
    """Runs the card's check on the old code with the new tests, which must fail."""
    if not tests:
        return False, "No test file changed."
    tmp = Path(tempfile.mkdtemp(prefix="loop-red-"))
    shutil.rmtree(tmp)
    git("worktree", "add", "-q", "--detach", str(tmp), "HEAD")
    try:
        for t in tests:
            (tmp / t).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / t, tmp / t)
        code, out = sh(re.search(r"`([^`]+)`", card["Check"]).group(1), cwd=tmp)
        return code != 0, out
    finally:
        git("worktree", "remove", "--force", str(tmp))


def verify(card, head, branch, standing):
    """Checks the staged change on its own and returns every failure found."""
    if git("rev-parse", "HEAD") != head or git("branch", "--show-current") != branch:
        return ["The git history or the branch changed. Only the loop script commits."]
    git("add", "-A")
    status = [line.split("\t") for line in git("diff", "--cached", "--name-status").splitlines() if line]
    if not status:
        return ["The session changed no files."]
    fails = []
    outside = sorted({p for s in status for p in s[1:] if not inside(p, allowed(card))})
    if outside:
        fails.append("Changed paths outside the card's Touches list: " + ", ".join(outside))
    gone = [s[1] for s in status if s[0].startswith("D") and TEST_FILE.search(s[1])]
    if gone:
        fails.append("Deleted test files: " + ", ".join(gone))
    added, current = [], None
    for line in git("diff", "--cached", "-U0").splitlines():
        if line.startswith("+++ "):
            current = line[6:] if line.startswith("+++ b/") else None
        elif line.startswith("+") and current and TEST_FILE.search(current):
            added.append(line[1:])
    if "skip-mark" not in card.get("Guard exception", "") and any(SKIP_MARK.search(a) for a in added):
        fails.append("A test was marked to skip or to be expected to fail.")
    first = re.search(r"`([^`]+)`", card.get("Test first", ""))
    if first and not any(first.group(1) in a for a in added):
        fails.append(f"The test {first.group(1)} named on the card is not in the change.")
    elif first and CFG.get("red_check", True) and not fails:
        tests = [s[-1] for s in status if s[0][0] in "AMR" and TEST_FILE.search(s[-1])]
        red, out = red_check(card, tests)
        if not red:
            fails.append("The card's check passes on the old code with the new tests, so the new test "
                         "does not test the change.\n" + tail(out, 30))
    if fails:
        return fails
    check = re.search(r"`([^`]+)`", card.get("Check", ""))
    for cmd in ([check.group(1)] if check else []) + standing:
        code, out = sh(cmd)
        if code != 0:
            return [f"This check failed: {cmd}\n{tail(out)}"]
    return []


def save_attempt(card, attempt, result, fails):
    """Keeps the attempt's diff and report for the owner and the next attempt, then resets the tree."""
    folder = RUN / "attempts"
    folder.mkdir(parents=True, exist_ok=True)
    git("add", "-A")
    patch = folder / f"{card['id']}-{attempt}.patch"
    patch.write_text(git("diff", "--cached", "--binary") + "\n")
    (folder / f"{card['id']}-{attempt}.md").write_text(
        f"# {card['id']} attempt {attempt}\n\n## Failures\n\n" + "\n\n".join(fails or ["None."])
        + f"\n\n## Final message\n\n{result}\n")
    git("reset", "-q", "--hard", "HEAD")
    git("clean", "-q", "-fd")
    return patch.relative_to(ROOT).as_posix()


def commit(message):
    git("add", "-A")
    trailer = CFG.get("commit_trailer")
    try:
        git("commit", "-q", "-m", message, *(["-m", trailer] if trailer else []))
    except subprocess.CalledProcessError as e:
        raise Stop(f"The commit failed, so the loop stopped.\n{tail(e.stdout + e.stderr, 30)}")


def wait_for_owner(card, why):
    """Marks the card as waiting for the owner, commits the plan, and stops."""
    text = set_card_status(PLAN.read_text(), card["id"], "Owner")
    PLAN.write_text(add_progress(text, card["id"], why, "commit"))
    commit(f"{card['id']}: waits for the owner")
    raise Stop(f"{card['id']} waits for the owner. {why}")


def add_lessons(cid, result):
    """Adds the agent's lessons to the Lessons section of the agents file."""
    sec = section(result, r"^#+ Lessons\s*$")
    found = [line[2:].strip() for line in result[sec[0]:sec[1]].splitlines()
             if line.startswith("- ") and line[2:].strip().lower().strip(".") not in ("", "none", "n/a")] if sec else []
    if not found:
        return
    path = ROOT / CFG.get("agents_file", "AGENTS.md")
    text = path.read_text() if path.exists() else ""
    if not section(text, r"^## Lessons\s*$"):
        text = text.rstrip("\n") + "\n\n## Lessons\n"
    start, end = section(text, r"^## Lessons\s*$")
    old = [line for line in text[start:end].splitlines() if line.startswith("- ")]
    body = "## Lessons\n\n" + "\n".join(old + [f"- {cid}: {f}" for f in found]) + "\n"
    path.write_text(text[:start] + body + ("\n" + text[end:] if end < len(text) else ""))


def lesson_count():
    path = ROOT / CFG.get("agents_file", "AGENTS.md")
    text = path.read_text() if path.exists() else ""
    sec = section(text, r"^## Lessons\s*$")
    return sum(1 for line in text[sec[0]:sec[1]].splitlines() if line.startswith("- ")) if sec else 0


def build(card, text):
    """Runs up to the attempt limit of builder sessions for one card, and commits the first that passes."""
    check = re.search(r"`([^`]+)`", card.get("Check", ""))
    if not check or not allowed(card):
        raise Stop(f"{card['id']} has no check command in backticks or no Touches list.")
    standing = standing_checks(text)
    (RUN / "current.json").write_text(json.dumps(
        {"id": card["id"], "allowed": allowed(card), "check": check.group(1), "standing": standing}))
    notes, last = [], None
    for attempt in range(1, CFG.get("max_attempts", 3) + 1):
        (RUN / "denials.json").unlink(missing_ok=True)
        head, branch = git("rev-parse", "HEAD"), git("branch", "--show-current")
        data = run_agent(build_prompt(card, text, notes), settings_for(card),
                         CFG.get("session_max_turns", 80), CFG.get("session_max_budget_usd", 5),
                         f"{card['id']} attempt {attempt}")
        result = data.get("result") or ""
        denials = RUN / "denials.json"
        if denials.exists() and json.loads(denials.read_text()).get("tripped"):
            save_attempt(card, attempt, result, ["The session hit the blocked-edit limit."])
            wait_for_owner(card, "The agent kept trying to change files outside its card.")
        status = STATUS.search(result)
        if status and status.group(1) in ("BLOCKED", "SURPRISE"):
            kept = save_attempt(card, attempt, result, [])
            wait_for_owner(card, f"The agent reported {status.group(1)}. Read {kept[:-6]}.md")
        if not status:
            fails = ["The session ended without a report. " + data.get("note", "It may have hit its turn or "
                                                                          "budget limit.")]
        else:
            fails = verify(card, head, branch, standing)
        if not fails:
            finish(card, result, attempt)
            return
        kept = save_attempt(card, attempt, result, fails)
        same = " This is the same failure as the attempt before, so try a different approach." \
            if last == fails[0][:300] else ""
        last = fails[0][:300]
        notes.append(f"Attempt {attempt} failed.{same}\n" + "\n".join(fails)
                     + f"\nThe code was reset to the last commit. That attempt's diff is in {kept}.")
    wait_for_owner(card, f"{CFG.get('max_attempts', 3)} attempts failed. Read the notes in .loop/run/attempts.")


def finish(card, result, attempt):
    """Marks the card done, moves Now to the next card, adds lessons, and commits."""
    text = set_card_status(PLAN.read_text(), card["id"], "Done")
    rest = [c for c in cards(text) if c.get("Status") != "Done"]
    if rest and rest[0].get("Status") == "Waiting":
        text = set_card_status(text, rest[0]["id"], "Now")
    PLAN.write_text(add_progress(text, card["id"], f"Done in {attempt} attempt(s)", "commit"))
    add_lessons(card["id"], result)
    commit(f"{card['id']}: {card['title']}")
    print(f"{card['id']} committed.", flush=True)


def finish_main(main):
    """Runs the main check, pushes, and runs the read-only review."""
    code, out = sh(main["check"]) if main["check"] else (1, "The main task has no main check in backticks.")
    if code != 0:
        raise Stop(f"Every sub-task of {main['id']} is done, but its main check fails. This points to a gap "
                   f"in the plan, so go back to planning.\n{tail(out, 30)}")
    pushes = RUN / "pushes.json"
    log = json.loads(pushes.read_text()) if pushes.exists() else {}
    base = list(log.values())[-1] if log else (git("log", "-1", "--format=%H", "--grep=^Start the build loop$")
                                               or git("rev-list", "--max-parents=0", "HEAD").splitlines()[0])
    text = set_main_status(PLAN.read_text(), main["id"], "Pushed")
    later = [m for m in mains(text) if m["status"] != "Pushed"]
    if later and later[0]["status"] == "Waiting":
        text = set_main_status(text, later[0]["id"], "Now")
    if not later:
        text = set_plan_status(text, "Done")
    PLAN.write_text(add_progress(text, main["id"], "Main check passed", "push"))
    commit(f"{main['id']}: {main['title']}")
    code, out = sh(f"git push {CFG.get('remote', 'origin')} {CFG['branch']}")
    if code != 0:
        raise Stop(f"The push of {main['id']} failed.\n{tail(out, 20)}")
    head = git("rev-parse", "HEAD")
    pushes.write_text(json.dumps({**log, main["id"]: head}))
    review(main, base, head)


def review(main, base, head):
    """Runs one read-only reviewer session over the main task's change and files its report for the owner."""
    prompt = (LOOP / "review-prompt.md").read_text()
    for key, value in {"MAIN": main["id"], "FROM": base, "TO": head, "PLAN": CFG["plan"]}.items():
        prompt = prompt.replace(f"<<{key}>>", value)
    data = run_agent(prompt, settings_for(None, reviewer=True),
                     CFG.get("review_max_turns", 40), CFG.get("review_max_budget_usd", 3), f"{main['id']} review")
    if git("status", "--porcelain"):
        git("reset", "-q", "--hard", "HEAD")
        git("clean", "-q", "-fd")
    folder = RUN / "reviews"
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{main['id']}.md").write_text(data.get("result") or data.get("note", "The review gave no text."))
    full = " The lessons list is over its limit, so pick lessons to turn into checks." \
        if lesson_count() > CFG.get("lessons_cap", 20) else ""
    inbox(f"{main['id']} is pushed. Try it, and read .loop/run/reviews/{main['id']}.md. To add fixes, create "
          f".loop/run/STOP first, so the loop pauses before you edit the plan.{full}")


def step():
    """Does the next piece of work in plan order. Returns False when the plan is done."""
    if (RUN / "STOP").exists():
        raise Stop("The pause switch is on. Delete .loop/run/STOP and start the loop again to go on.")
    ledger = RUN / "ledger.json"
    spent = json.loads(ledger.read_text())["usd"] if ledger.exists() else 0.0
    if spent >= CFG.get("run_max_budget_usd", 100):
        raise Stop(f"The run has spent about ${spent:.2f}, which reaches its budget.")
    text = PLAN.read_text()
    if plan_status(text) not in ("Approved", "Running"):
        return False
    all_cards = cards(text)
    for main in mains(text):
        own = [c for c in all_cards if c["main"] == main["id"]]
        if own and all(c.get("Status") == "Done" for c in own) and main["status"] != "Pushed":
            finish_main(main)
            return True
    todo = [c for c in all_cards if c.get("Status") != "Done"]
    if not todo:
        return False
    card = todo[0]
    if card.get("Status") == "Owner":
        raise Stop(f"{card['id']} waits for the owner. Answer it, set its Status to Now, commit, and start again.")
    done = {c["id"] for c in all_cards if c.get("Status") == "Done"}
    need = [d for d in re.findall(r"M\d+\.\d+", card.get("Depends on", "")) if d not in done]
    if need:
        raise Stop(f"{card['id']} depends on {', '.join(need)}, which is not done. Fix the order in the plan.")
    print(f"Building {card['id']}: {card['title']}", flush=True)
    build(card, text)
    return True


def preflight():
    """Checks the repository and the plan before any work, and runs the checks once."""
    RUN.mkdir(parents=True, exist_ok=True)
    if not shutil.which(CFG.get("claude", "claude")):
        raise Stop("The claude command is missing. Install Claude Code or fix the claude path in the config.")
    if subprocess.run(["git", "check-ignore", "-q", ".loop/run/x"], cwd=ROOT).returncode != 0:
        raise Stop("Add .loop/run/ to .gitignore first.")
    if git("branch", "--show-current") != CFG["branch"]:
        raise Stop(f"Switch to the branch {CFG['branch']} first.")
    if git("status", "--porcelain"):
        raise Stop("Commit or remove every change first. The loop starts from a clean tree.")
    text = PLAN.read_text()
    if plan_status(text) not in ("Approved", "Running"):
        raise Stop("The plan is not approved. Set its Status to Approved when the owner approves it.")
    if plan_status(text) == "Approved":
        PLAN.write_text(set_plan_status(text, "Running"))
        commit("Start the build loop")
    if any(c.get("Status") == "Done" for c in cards(PLAN.read_text())):
        for cmd in standing_checks(PLAN.read_text()):
            code, out = sh(cmd)
            if code != 0:
                raise Stop(f"A standing check fails before any new work, so something outside the code "
                           f"changed.\n{cmd}\n{tail(out, 30)}")


def main():
    if sys.argv[1:] == ["status"]:
        text = PLAN.read_text()
        todo = [c for c in cards(text) if c.get("Status") != "Done"]
        ledger = RUN / "ledger.json"
        print(f"Plan: {plan_status(text)}. Next: {todo[0]['id'] + ' ' + todo[0]['title'] if todo else 'nothing'}.")
        print(f"Spent: about ${json.loads(ledger.read_text())['usd'] if ledger.exists() else 0:.2f}.")
        return 0
    try:
        preflight()
        while step():
            if "--once" in sys.argv:
                inbox("The loop did one piece of work and stopped, as asked.")
                return 0
        inbox("Every main task is pushed. The build is done and waits for the owner's final check.")
        return 0
    except Stop as e:
        inbox(f"Stopped: {e}")
        return 3


if __name__ == "__main__":
    sys.exit(main())
