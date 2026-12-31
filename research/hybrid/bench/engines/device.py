"""The devices a campaign runs on: the phone through adb, or the desk computer."""
import datetime
import math
import pathlib
import posixpath
import re
import shlex
import subprocess
import sys
import time

from . import LinkLost, tabs

PLACEHOLDER = "/data/local/tmp/tg008.XXXXXXXX"  # the lab reader insists on a directory
OWN = "heartbeat"  # the only files the bench ever removes on the desk computer
QUIET = {"stdin": subprocess.DEVNULL, "stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
STATE = ("date +%s; dumpsys window policy | grep -E '^ *showing='; "
         "dumpsys battery | grep -c 'powered: true'; "
         "dumpsys activity activities | grep -m1 ResumedActivity")
FAILURES = (subprocess.CalledProcessError, subprocess.TimeoutExpired, OSError)


class Clock:
    now, sleep = staticmethod(time.monotonic), staticmethod(time.sleep)

    @staticmethod
    def stamp():
        return datetime.datetime.now(datetime.timezone.utc).isoformat()


def connect(device, clock, readers):
    """The device of a campaign entry: the phone through adb, or the desk computer."""
    if device["kind"] == "phone":
        return Adb(device, readers.installed_version)
    return Still(device, clock, readers.program_version)


class Adb:
    """The connected phone. Sensors come from the lab reader already in the repository."""

    def __init__(self, device, version_reader):
        self.device, self.version_reader = device, version_reader
        sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[3] / "oneplus" / "pairs"))
        import monitor
        self.monitor = monitor

    def call(self, *arguments):
        try:
            return subprocess.check_output(["adb", "-d", *arguments], text=True, stderr=subprocess.DEVNULL,
                                           timeout=self.device["command_seconds"]).strip()
        except FAILURES as error:
            raise LinkLost(f"adb does not answer ({type(error).__name__})") from error

    def shell(self, command):
        return self.call("shell", "-T", command)

    def start(self, line):
        """Run a shell line on the phone without waiting; the local process follows it."""
        return subprocess.Popen(["adb", "-d", "shell", "-T", line], **QUIET)

    def push(self, local, remote):
        """Copy one file to the phone. A large file takes minutes: its own time limit."""
        try:
            subprocess.run(["adb", "-d", "push", str(local), remote], check=True, **QUIET,
                           timeout=self.device["push_seconds"])
        except FAILURES as error:
            raise LinkLost(f"adb push did not finish ({type(error).__name__})") from error

    def read(self, path):
        """The text of a file of the phone; nothing when it is not there yet."""
        return self.shell(f"cat '{path}' 2>/dev/null || true")

    def snapshot(self):
        try:
            state = self.monitor.snapshot(PLACEHOLDER)
        except FAILURES as error:
            raise LinkLost(f"adb does not answer ({type(error).__name__})") from error
        extra = self.shell(STATE)
        first, _, rest = extra.partition("\n")
        state["stamp"] = int(first) if first.isdigit() else None
        state["locked"] = "showing=true" in rest
        state["plugged"] = any(line.strip().isdigit() and int(line) > 0 for line in rest.splitlines())
        state["foreground"] = self.device["browser"] in rest
        return state

    def model(self):
        return self.shell("getprop ro.product.model")

    def browser_version(self):
        return self.version_reader(self.shell("dumpsys package " + self.device["browser"]))

    def background_apps(self):
        """Third-party packages that have a process, the browser under test excluded."""
        installed = set(re.findall(r"package:(\S+)", self.shell("pm list packages -3")))
        alive = set(self.shell("ps -A -o NAME").split())
        return sorted((installed & alive) - {self.device["browser"]})

    def close(self, package):
        self.shell("am kill " + package)

    def tunnels(self):
        return [line for line in self.call("reverse", "--list").splitlines() if line.strip()]

    def remove(self, kind, value):
        """Undo one thing the bench created: a process, a tab of the browser, a tunnel or a
        file of its directory. A folder is never deleted, whatever its name."""
        if kind == "tab":
            tabs.close(self, value)
        elif kind == "tunnel":  # "tcp:N" is a reverse tunnel, "forward tcp:N" a forward one
            way, _, port = str(value).rpartition(" ")
            self.call(way or "reverse", "--remove", port)
        elif kind == "process":
            self.shell(f"kill {int(value)} 2>/dev/null; true")
        elif value.startswith(self.device["remote_dir"] + "/") and posixpath.normpath(value) == value:
            self.shell(f"rm -f {shlex.quote(value)}")
        else:
            raise ValueError(f"{value} is outside the bench directory")


class Still:
    """A device without sensors to watch, such as the desk computer."""

    def __init__(self, device, clock, version_reader):
        self.device, self.clock, self.version_reader = device, clock, version_reader

    def snapshot(self):
        return {"stamp": self.clock.now()}

    def model(self):
        return self.device["model"]

    def browser_version(self):
        try:
            report = subprocess.check_output([self.device["browser"], "--version"], text=True,
                                             timeout=self.device["command_seconds"])
        except FAILURES:
            report = ""
        return self.version_reader(report)

    def background_apps(self):
        return []

    def tunnels(self):
        return []

    def shell(self, command):
        try:
            return subprocess.check_output(["sh", "-c", command], text=True, stderr=subprocess.DEVNULL,
                                           timeout=self.device["command_seconds"]).strip()
        except FAILURES as error:
            raise LinkLost(f"the command did not answer ({type(error).__name__})") from error

    def start(self, line):
        return subprocess.Popen(["sh", "-c", line], start_new_session=True, **QUIET)

    def read(self, path):
        found = pathlib.Path(path)
        return found.read_text(errors="replace") if found.is_file() else ""

    def remove(self, kind, value):
        """Only a heartbeat is ever removed here: its guard then stops what it watched."""
        if kind != "file" or not pathlib.Path(value).name.startswith(OWN):
            raise ValueError(f"nothing else is created on this device: {kind} {value}")
        pathlib.Path(value).unlink(missing_ok=True)


def guarded(command, heartbeat, guard_seconds):
    """Shell line for the device: run `command`, and stop it by itself once the
    bench has not refreshed `heartbeat` for `guard_seconds` (link lost)."""
    guard = math.ceil(guard_seconds)
    return (f"{command} & job=$!; while kill -0 $job 2>/dev/null; do "
            f"age=$(( $(date +%s) - $(stat -c %Y {heartbeat} 2>/dev/null || echo 0) )); "
            f"if [ $age -gt {guard} ]; then kill $job; fi; sleep 1; done")
