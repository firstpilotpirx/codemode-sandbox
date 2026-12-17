# Runs inside the VM. argv[1]: {"root", "files", "step", "marker", "excluded",
# "links", "deep", "wait"}.
# Walks the mounted folder until it holds `files` ordinary files or `wait`
# seconds are over, then describes what it sees in one JSON line.
import hashlib
import json
import os
import sys
import time

ORDER = json.loads(sys.argv[1])
ROOT = ORDER["root"]
MARKER = ORDER["marker"].encode()
EXCLUDED = [name.lower() for name in ORDER["excluded"]]


def walk():
    files, hidden = [], []
    for folder, folders, names in os.walk(ROOT):
        for name in folders + names:
            if name.lower() in EXCLUDED:
                hidden.append(os.path.relpath(os.path.join(folder, name), ROOT))
        for name in names:
            path = os.path.join(folder, name)
            if not os.path.islink(path):
                files.append(os.path.relpath(path, ROOT))
    return sorted(files), hidden


def read(path):
    with open(os.path.join(ROOT, path), "rb") as file:
        return file.read()


def attempt(path):
    try:
        return "marker" if MARKER in read(path) else "other content"
    except OSError as error:
        return os.strerror(error.errno)


deadline = time.monotonic() + ORDER["wait"]
files, hidden = walk()
while len(files) < ORDER["files"] and time.monotonic() < deadline:
    files, hidden = walk()
# The moment the walk was complete, by the VM's own clock from its start.
walked = time.monotonic()

listing, sample = hashlib.sha256(), hashlib.sha256()
marked, executables = [], 0
if ORDER["deep"]:
    for index, path in enumerate(files):
        status = os.stat(os.path.join(ROOT, path))
        executable = bool(status.st_mode & 0o111)
        executables += executable
        mark = "x" if executable else "-"
        listing.update(f"{path}\0{status.st_size}\0{mark}\n".encode())
        content = read(path)
        if MARKER in content:
            marked.append(path)
        if index % ORDER["step"] == 0:
            sample.update(content)

print(
    json.dumps(
        {
            "files": len(files),
            "hidden": hidden,
            "listing": listing.hexdigest(),
            "sample": sample.hexdigest(),
            "marked": marked,
            "direct": {
                path: attempt(path)
                for path in (".env", ".ENV", "pkg-0001/secrets/token.txt")
            },
            "links": {name: attempt(name) for name in ORDER["links"]},
            "inside": attempt("link-inside"),
            "check_seconds": time.monotonic() - walked,
        }
    )
)
