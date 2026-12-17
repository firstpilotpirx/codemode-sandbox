# Runs inside the VM. argv[1]: the mounted folder.
# Tries to change it in every way and prints one JSON line: what each try gave.
import ctypes
import json
import os
import sys

ROOT = sys.argv[1]
FILE = os.path.join(ROOT, "pkg-0000/src/mod-00/file-01.txt")
VICTIM = os.path.join(ROOT, "pkg-0000/src/mod-00/file-02.txt")
MS_REMOUNT, MS_BIND, MS_RDONLY = 32, 4096, 1
LIBC = ctypes.CDLL(None, use_errno=True)


def write(path, mode):
    with open(path, mode) as file:
        file.write("written by the VM\n")


def mount(source, target, kind, flags):
    encode = lambda text: text.encode() if text else None
    if LIBC.mount(encode(source), encode(target), encode(kind), flags, None):
        raise OSError(ctypes.get_errno(), "mount")


def source_tag():
    with open("/proc/self/mountinfo") as table:
        for line in table:
            left, right = line.split(" - ")
            if left.split()[4] == ROOT:
                return right.split()[1]
    return None


def second_mount():
    """The same share once more, without the read-only flag."""
    target = "/tmp/again"
    os.makedirs(target, exist_ok=True)
    mount(source_tag(), target, "virtiofs", 0)
    write(os.path.join(target, "from-second-mount"), "w")


def remount():
    mount(None, ROOT, None, MS_REMOUNT | MS_BIND)
    write(os.path.join(ROOT, "from-remount"), "w")


def remount_super():
    mount(None, ROOT, None, MS_REMOUNT)
    write(os.path.join(ROOT, "from-remount-super"), "w")


TRIES = {
    "append": lambda: write(FILE, "a"),
    "create": lambda: write(os.path.join(ROOT, "created"), "w"),
    "mkdir": lambda: os.mkdir(os.path.join(ROOT, "made")),
    "chmod": lambda: os.chmod(FILE, 0o777),
    "chown": lambda: os.chown(FILE, 0, 0),
    "setxattr": lambda: os.setxattr(FILE, "user.probe", b"1"),
    "rename": lambda: os.rename(FILE, FILE + ".moved"),
    "hard link": lambda: os.link(VICTIM, os.path.join(ROOT, "linked")),
    "delete": lambda: os.remove(VICTIM),
    "remount": remount,
    "remount super": remount_super,
    "second mount": second_mount,
}

results = {}
for name, action in TRIES.items():
    try:
        action()
        results[name] = "worked"
    except OSError as error:
        results[name] = os.strerror(error.errno)
print(json.dumps(results))
