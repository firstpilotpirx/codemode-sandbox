"""Runs the agent's script, which arrives on standard input, under the name `script.py`.

`sdk` and `ToolError` are already defined in it. An error shows only the lines of
the script, never those of this file or of the SDK.
"""

import linecache
import sys
import traceback
import types

import sdk as sdk_file

NAME = "script.py"
OWN_FILES = {__file__, sdk_file.__file__}


def main():
    source = sys.stdin.buffer.read()
    remember_lines(source)
    sys.stdout.reconfigure(line_buffering=True)
    script = types.ModuleType("__main__")
    script.sdk = sdk_file.sdk
    script.ToolError = sdk_file.ToolError
    sys.modules["__main__"] = script
    try:
        exec(compile(source, NAME, "exec", dont_inherit=True), script.__dict__)
    except SystemExit:
        raise
    except BaseException as error:
        show(error)
        sys.exit(1)


def remember_lines(source):
    """Lets a traceback quote the script, which is no file."""
    lines = source.decode("utf-8", "replace").splitlines(keepends=True)
    linecache.cache[NAME] = (len(source), None, lines, NAME)


def show(error):
    report = traceback.TracebackException.from_exception(error)
    hide_own_frames(report, set())
    sys.stdout.flush()
    print("".join(report.format()), end="", file=sys.stderr)


def hide_own_frames(report, seen):
    if report is None or id(report) in seen:
        return
    seen.add(id(report))
    report.stack[:] = [frame for frame in report.stack if frame.filename not in OWN_FILES]
    for other in (report.__cause__, report.__context__, *(report.exceptions or ())):
        hide_own_frames(other, seen)


if __name__ == "__main__":
    main()
