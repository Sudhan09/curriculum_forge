"""Runs a document's code samples, one namespace per section, and writes each one's output as a JSON line."""

import builtins
import contextlib
import io
import json
import os
import sys
import traceback
from typing import Any

LIMIT = 1024 * 1024


class Capped(io.StringIO):
    """One piece's printed output, kept up to LIMIT bytes of UTF-8; past it, the piece is cut."""

    def __init__(self) -> None:
        super().__init__()
        self.cut = False
        self.size = 0

    def write(self, text: str) -> int:
        data = text.encode("utf-8")
        if self.cut:
            return len(text)
        room = max(LIMIT - self.size, 0)
        if len(data) > room:
            self.cut = True
            data = data[:room]
        kept = data.decode("utf-8", "ignore")
        self.size += len(kept.encode("utf-8"))
        super().write(kept)
        return len(text)


def failure(error: BaseException) -> str:
    """The traceback the terminal would show, without this runner's own frame."""
    return "".join(
        traceback.format_exception(type(error), error, error.__traceback__.tb_next if error.__traceback__ else None)
    )


def run_code(source: str, mode: str, namespace: dict[str, Any], printed: Capped) -> tuple[str, bool]:
    """Runs one statement or script in the namespace; gives what it printed and whether it failed."""
    start = printed.tell()
    failed = False
    with contextlib.redirect_stdout(printed), contextlib.redirect_stderr(printed):
        try:
            exec(compile(source, "<stdin>" if mode == "single" else "<sample>", mode), namespace)  # noqa: S102 - running samples is this file's job
        except SystemExit as stop:
            failed = stop.code not in (None, 0)
        except BaseException as error:  # noqa: BLE001 - the sample's own failure is its output
            printed.write(failure(error))
            failed = True
    return printed.getvalue()[start:], failed


def main(argv: list[str]) -> int:
    """Runs the sections in argv[0], each in its folder, and writes one result line per piece to argv[1]; later arguments join sys.path."""
    sys.path[0:0] = argv[2:]
    with open(argv[0], encoding="utf-8") as plan:
        sections = json.load(plan)
    with open(argv[1], "w", encoding="utf-8") as out:
        for s, section in enumerate(sections):
            os.chdir(section["folder"])
            namespace: dict[str, Any] = {"__name__": "__main__", "__builtins__": builtins}
            for p, piece in enumerate(section["pieces"]):
                result: dict[str, Any] = {"section": s, "piece": p}
                printed = Capped()
                if piece["kind"] == "session":
                    result["outputs"] = [run_code(st, "single", namespace, printed)[0] for st in piece["statements"]]
                else:
                    result["output"], failed = run_code(piece["code"], "exec", namespace, printed)
                    result["failed"] = failed or printed.cut
                result["cut"] = printed.cut
                out.write(json.dumps(result) + "\n")
                out.flush()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
