"""Runs one Python script and records each call, line, return and exception in it as JSON lines."""

import argparse
import json
import os
import runpy
import sys
from types import FrameType
from typing import Any, TextIO


def make_tracer(script: str, out: TextIO) -> Any:
    """Builds the trace function that writes the script's own events to out."""

    def tracer(frame: FrameType, event: str, arg: Any) -> Any:
        if os.path.abspath(frame.f_code.co_filename) != script:
            return None
        record = {"event": event, "line": frame.f_lineno, "function": frame.f_code.co_name}
        if event == "exception":
            record["exception"] = arg[0].__name__
        out.write(json.dumps(record) + "\n")
        return tracer

    return tracer


def main(argv: list[str]) -> int:
    """Records the script named in argv and returns its exit code."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, help="where the JSON lines go")
    parser.add_argument("script")
    parser.add_argument("args", nargs=argparse.REMAINDER)
    options = parser.parse_args(argv)
    script = os.path.abspath(options.script)
    sys.argv = [script, *options.args]
    folder = os.path.dirname(script)
    sys.path[0:0] = [folder, os.path.join(folder, "src")]
    code = 0
    with open(options.out, "w", encoding="utf-8") as out:
        sys.settrace(make_tracer(script, out))
        try:
            runpy.run_path(script, run_name="__main__")
        except SystemExit as stop:
            code = stop.code if isinstance(stop.code, int) else 1
        except BaseException:  # noqa: BLE001 - the script's own failure is recorded, then reported
            code = 1
        finally:
            sys.settrace(None)
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
