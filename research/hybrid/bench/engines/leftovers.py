"""What a bench leaves behind: the things it created on a device, and its lock."""
import contextlib
import json
import os
import pathlib
import tempfile

from . import Unavailable

KINDS = ("process", "tab", "tunnel", "file")  # removed in this order: a tab before its tunnel
START_FIELD = 19  # the start time, counted after the process name in /proc/<pid>/stat
# Where every bench of this machine puts its locks, whatever its output directory.
SHARED = pathlib.Path(tempfile.gettempdir()) / "tacosgpu-bench"


class Created:
    """What the bench created on a device. Only this is ever removed."""

    def __init__(self, path):
        self.path = pathlib.Path(path)
        self.items = json.loads(self.path.read_text()) if self.path.exists() else []

    def add(self, kind, value):
        assert kind in KINDS, kind
        if [kind, value] not in self.items:
            self.items.append([kind, value])
            self.path.write_text(json.dumps(self.items))

    def clear(self, phone):
        """Remove everything recorded. Returns what could not be removed, with the reason."""
        left = []
        for kind, value in sorted(self.items, key=lambda item: KINDS.index(item[0])):
            try:
                phone.remove(kind, value)
            except Exception as error:  # the device decides what can fail
                left.append([kind, value, str(error)])
        self.items = [item[:2] for item in left]
        if self.items:
            self.path.write_text(json.dumps(self.items))
        else:
            self.path.unlink(missing_ok=True)
        return left

    def clean(self, phone, name):
        """Clear, and refuse to go on while something the bench created is still there."""
        left = self.clear(phone)
        if left:
            raise Unavailable(f"cleanup still to do on {name} before anything else: {left}")


def started(pid):
    """When a process started, as the kernel counts it. None if it is gone."""
    try:
        return pathlib.Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[START_FIELD]
    except (OSError, IndexError):
        return None


class Lock:
    """One bench per device. A lock left by a dead bench is taken over."""

    def __init__(self, directory, device):
        self.path = pathlib.Path(directory) / f"lock-{device}.json"

    def acquire(self):
        self.path.parent.mkdir(parents=True, exist_ok=True)
        try:
            handle = os.open(self.path, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
        except FileExistsError:
            try:
                holder = json.loads(self.path.read_text())
            except ValueError:
                holder = {}
            if holder.get("started") and started(holder.get("pid")) == holder["started"]:
                raise Unavailable(f"a bench already runs on this device (process {holder['pid']})")
            self.path.unlink(missing_ok=True)
            return self.acquire()
        os.write(handle, json.dumps({"pid": os.getpid(), "started": started(os.getpid())}).encode())
        os.close(handle)

    def release(self):
        self.path.unlink(missing_ok=True)


def lock_of(name, phone):
    """The lock of a device, in the one place of this machine: two benches cannot hold one
    device, towards one output directory or towards two. A scripted phone has a lock of its
    own, so a rehearsal neither holds the device it stands for nor waits for it."""
    return Lock(SHARED, getattr(phone, "LOCK", "") + name)


@contextlib.contextmanager
def held(directory, name, phone):
    """Hold a device for one campaign, then give it back clean or say what is left on it."""
    pathlib.Path(directory).mkdir(parents=True, exist_ok=True)
    lock = lock_of(name, phone)
    lock.acquire()
    created = Created(pathlib.Path(directory) / f"created-{name}.json")
    try:
        yield created
    finally:
        left = created.clear(phone)
        lock.release()
    if left:
        raise Unavailable(f"cleanup failed on {name}, do it before the next campaign: {left}")
