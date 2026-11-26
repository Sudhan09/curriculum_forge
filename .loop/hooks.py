#!/usr/bin/env python3
"""Hook commands for the builder session: a scope guard before each edit and a check gate before each stop."""
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(os.environ.get("CLAUDE_PROJECT_DIR", ".")).resolve()
RUN = ROOT / ".loop" / "run"
REPORT = "Your final message is your report. Its first line is STATUS: DONE, STATUS: BLOCKED, or STATUS: SURPRISE."


def scope(event):
    """Blocks an edit outside the card's paths, and ends the session after 3 blocks in a row or 20 in all."""
    current = json.loads((RUN / "current.json").read_text())
    path = Path(event.get("tool_input", {}).get("file_path", "")).resolve()
    try:
        rel = path.relative_to(ROOT).as_posix()
    except ValueError:
        rel = None
    ok = rel is not None and any(rel == a or rel.startswith(a + "/") for a in current["allowed"])
    store = RUN / "denials.json"
    count = json.loads(store.read_text()) if store.exists() else {"row": 0, "total": 0}
    count["row"] = 0 if ok else count["row"] + 1
    count["total"] += 0 if ok else 1
    if not ok and (count["row"] >= 3 or count["total"] >= 20):
        count["tripped"] = True
        store.write_text(json.dumps(count))
        print(json.dumps({"continue": False, "stopReason": "Too many blocked edits. The loop asks the owner."}))
        return 0
    store.write_text(json.dumps(count))
    if ok:
        return 0
    print(f"Blocked: {current['id']} may change only {', '.join(current['allowed'])}. If the work needs another "
          f"path, stop and report STATUS: SURPRISE. {REPORT}", file=sys.stderr)
    return 2


def stop(event):
    """Lets the session end only with a report, and only when the checks pass for a DONE report."""
    message = event.get("last_assistant_message") or ""
    status = re.search(r"^STATUS:\s*(DONE|BLOCKED|SURPRISE)\b", message, re.M)
    if not status:
        print(f"Do not stop yet. {REPORT}", file=sys.stderr)
        return 2
    if status.group(1) != "DONE":
        return 0
    current = json.loads((RUN / "current.json").read_text())
    for cmd in [current["check"]] + current["standing"]:
        r = subprocess.run(cmd, shell=True, cwd=ROOT, capture_output=True, text=True)
        if r.returncode != 0:
            out = "\n".join((r.stdout + r.stderr).strip().splitlines()[-60:])
            print(f"Not done yet, because this check fails: {cmd}\n{out}", file=sys.stderr)
            return 2
    return 0


if __name__ == "__main__":
    sys.exit({"scope": scope, "stop": stop}[sys.argv[1]](json.load(sys.stdin)))
