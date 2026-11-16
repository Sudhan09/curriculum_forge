import json
import subprocess
import sys
from pathlib import Path

RECORDER = Path(__file__).resolve().parent.parent / "recorder.py"


def record(tmp_path: Path, source: str) -> tuple[int, list[dict]]:
    script = tmp_path / "lesson.py"
    script.write_text(source)
    out = tmp_path / "run.jsonl"
    done = subprocess.run([sys.executable, str(RECORDER), "--out", str(out), str(script)], check=False)
    return done.returncode, [json.loads(line) for line in out.read_text().splitlines()]


def test_records_call_line_and_return(tmp_path: Path) -> None:
    code, events = record(tmp_path, "def double(x):\n    return x * 2\n\nprint(double(3))\n")
    assert code == 0
    kinds = [(e["event"], e["function"]) for e in events]
    assert ("call", "double") in kinds
    assert ("line", "double") in kinds
    assert ("return", "double") in kinds


def test_records_an_exception_and_a_failing_exit(tmp_path: Path) -> None:
    code, events = record(tmp_path, "def boom():\n    raise ValueError('no')\n\nboom()\n")
    assert code == 1
    assert {"event": "exception", "line": 2, "function": "boom", "exception": "ValueError"} in events
