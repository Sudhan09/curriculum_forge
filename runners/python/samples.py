"""Runs a document's code samples, one namespace per section, and writes each one's output as a JSON line."""

import builtins
import contextlib
import io
import json
import sys
import traceback
from typing import Any


def failure(error: BaseException) -> str:
    """The traceback the terminal would show, without this runner's own frame."""
    return "".join(
        traceback.format_exception(type(error), error, error.__traceback__.tb_next if error.__traceback__ else None)
    )


def run_code(source: str, mode: str, namespace: dict[str, Any]) -> tuple[str, bool]:
    """Runs one statement or script in the namespace; gives its printed output and whether it failed."""
    printed = io.StringIO()
    failed = False
    with contextlib.redirect_stdout(printed), contextlib.redirect_stderr(printed):
        try:
            exec(compile(source, "<stdin>" if mode == "single" else "<sample>", mode), namespace)  # noqa: S102 - running samples is this file's job
        except SystemExit as stop:
            failed = stop.code not in (None, 0)
        except BaseException as error:  # noqa: BLE001 - the sample's own failure is its output
            printed.write(failure(error))
            failed = True
    return printed.getvalue(), failed


def main(argv: list[str]) -> int:
    """Runs the sections in argv[0] and writes one result line per piece to argv[1]; later arguments join sys.path."""
    sys.path[0:0] = argv[2:]
    with open(argv[0], encoding="utf-8") as plan:
        sections = json.load(plan)
    with open(argv[1], "w", encoding="utf-8") as out:
        for s, pieces in enumerate(sections):
            namespace: dict[str, Any] = {"__name__": "__main__", "__builtins__": builtins}
            for p, piece in enumerate(pieces):
                result: dict[str, Any] = {"section": s, "piece": p}
                if piece["kind"] == "session":
                    result["outputs"] = [run_code(st, "single", namespace)[0] for st in piece["statements"]]
                else:
                    result["output"], result["failed"] = run_code(piece["code"], "exec", namespace)
                out.write(json.dumps(result) + "\n")
                out.flush()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
