# Runs inside the VM. argv[1]: {"action": "cover" | "link" | "read", ...}.
# cover: bind-mount an empty file over `path`. link: hard-link `path` to `to`.
# read: say for each of `paths` whether it holds `marker`.
import ctypes
import json
import os
import sys

ORDER = json.loads(sys.argv[1])
MS_BIND = 4096


def cover(path):
    empty = "/tmp/empty"
    open(empty, "w").close()
    libc = ctypes.CDLL(None, use_errno=True)
    if libc.mount(empty.encode(), path.encode(), None, MS_BIND, None):
        raise OSError(ctypes.get_errno(), "mount")


def read(path):
    with open(path) as file:
        text = file.read()
    if ORDER["marker"] in text:
        return "readable"
    return "empty" if not text else "other content"


def attempt(action, *arguments):
    try:
        return action(*arguments) or "worked"
    except OSError as error:
        return os.strerror(error.errno)


if ORDER["action"] == "cover":
    print(json.dumps(attempt(cover, ORDER["path"])))
elif ORDER["action"] == "link":
    print(json.dumps(attempt(os.link, ORDER["path"], ORDER["to"])))
else:
    print(json.dumps([attempt(read, path) for path in ORDER["paths"]]))
