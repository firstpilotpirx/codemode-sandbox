"""The functions of the connected sources, as `sdk.<source>.<function>(name=value)`.

Every call goes to the host over a connection of its own: one JSON line there,
one JSON line back. A name is looked up by the host when it is called.
"""

import json
import socket

__all__ = ["ToolError", "sdk"]

_CHANNEL = (socket.VMADDR_CID_HOST, 5000)
_PIECE = 64 * 1024


class ToolError(Exception):
    """A call that gave no answer: which function, what kind of trouble, and why."""

    def __init__(self, function, kind, message):
        super().__init__(f"{function}: {message}")
        self.function = function
        self.kind = kind


# A traceback then names it without this file
ToolError.__module__ = "builtins"


class _Function:
    def __init__(self, name):
        self._name = name

    def __call__(self, /, *values, **arguments):
        if values:
            raise TypeError(f"{self._name} takes keyword arguments only")
        answer = _exchange(self._name, _request(self._name, arguments))
        if "error" in answer:
            error = answer["error"]
            raise ToolError(self._name, error["kind"], error["message"])
        return answer["ok"]

    def __repr__(self):
        return f"<function {self._name}>"


class _Source:
    def __init__(self, name):
        self._name = name

    def __getattr__(self, name):
        return _Function(f"{self._name}.{_checked(name)}")


class _Sdk:
    def __getattr__(self, name):
        return _Source(_checked(name))


def _checked(name):
    if name.startswith("__"):
        raise AttributeError(name)
    return name


def _request(function, arguments):
    try:
        text = json.dumps({"function": function, "arguments": arguments}, allow_nan=False)
    except (TypeError, ValueError) as error:
        raise TypeError(f"{function}: {error}") from None
    return text.encode() + b"\n"


def _exchange(function, request):
    try:
        with socket.socket(socket.AF_VSOCK, socket.SOCK_STREAM) as channel:
            channel.connect(_CHANNEL)
            _send(channel, request)
            answer = b"".join(iter(lambda: channel.recv(_PIECE), b""))
        return json.loads(answer)
    except (OSError, ValueError):
        raise ToolError(function, "no_answer", "the host gave no answer") from None


def _send(channel, request):
    try:
        channel.sendall(request)
    except OSError:
        # The host may refuse before it read everything; its answer says why
        pass


sdk = _Sdk()
