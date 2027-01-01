"""Guards on the state of a device. A guard names what is wrong; it never invents a value."""
import math
import re

from engines import LinkLost

UNKNOWN = "unknown"
FROZEN = "stamp"
HIDDEN = "Hidden system packages:"
COMPARE = {"at_least": lambda value, limit: value >= limit,
           "at_most": lambda value, limit: value <= limit,
           "below": lambda value, limit: value < limit,
           "above": lambda value, limit: value > limit}
# What must not change during a pass, and the value that discards it.
DISTURBANCES = {"locked": (True, "screen locked"), "plugged": (False, "unplugged"),
                "foreground": (False, "browser not in front")}
BROWSER_ONLY = ("foreground",)  # asked only of an engine that runs in the browser
OVERTIME = "series.max_seconds reached during the pass"


def readable(value):
    number = isinstance(value, (int, float)) and not isinstance(value, bool)
    return number and math.isfinite(value)


def blind(snapshot, required):
    """Required sensors that are absent or unreadable. Never counted as cold."""
    return [name for name in required if not readable(snapshot.get(name))]


def holds(value, condition):
    return all(COMPARE[how](value, limit) for how, limit in condition.items())


def not_ready(snapshot, conditions):
    """Sensors that do not allow a start yet."""
    return [name for name, condition in conditions.items()
            if readable(snapshot.get(name)) and not holds(snapshot[name], condition)]


def stops(snapshot, conditions):
    """Each declared stop that is reached, with the value that reached it."""
    return [(name, snapshot[name]) for name, condition in conditions.items()
            if readable(snapshot.get(name)) and holds(snapshot[name], condition)]


def disturbed(snapshot, browser):
    """Why a pass no longer runs in the stated conditions. An engine outside the browser
    does not need the browser in front; the screen and the charge are asked of every engine."""
    return [cause for name, (bad, cause) in DISTURBANCES.items()
            if snapshot.get(name) is bad and (browser or name not in BROWSER_ONLY)]


class Watch:
    """Follow the sensors of one device: blind, frozen, and the peaks of a pass.
    `browser` says whether the engine of the series runs in the browser."""

    def __init__(self, rules, clock, browser=True):
        self.rules, self.clock, self.browser = rules, clock, browser
        self.stamp, self.since = None, clock.now()
        self.peaks, self.first, self.last = {}, None, None  # of the pass that is running

    def unreadable(self, snapshot):
        names = blind(snapshot, self.rules["required"])
        if snapshot.get(FROZEN) != self.stamp:
            self.stamp, self.since = snapshot.get(FROZEN), self.clock.now()
        elif self.clock.now() - self.since > self.rules["stale_seconds"]:
            names.append(FROZEN)
        return names

    def danger(self, snapshot):
        """Why the device must be left alone now, or None."""
        unreadable = self.unreadable(snapshot)
        if unreadable:
            return "sensor unreadable: " + ", ".join(unreadable)
        reached = stops(snapshot, self.rules["stop"])
        if reached:
            return "stop: " + ", ".join(f"{name} at {value}" for name, value in reached)
        return None

    def note(self, snapshot):
        kept = {name: value for name, value in snapshot.items() if readable(value) and name != FROZEN}
        self.first, self.last = self.first or kept, kept
        for name, value in kept.items():
            self.peaks[name] = max(value, self.peaks.get(name, value))

    def throttled(self):
        rest = self.rules["rest_status"]
        return self.peaks.get("thermal", rest) > rest


def installed_version(report):
    """The version in use, wherever the factory copy is listed. Unknown if unreadable."""
    hidden, found = False, []
    for line in report.splitlines():
        text = line.strip()
        if text.endswith("ackages:"):
            hidden = text == HIDDEN
        match = re.match(r"versionName=(\S+)", text)
        if match and not hidden:
            found.append(match[1])
    return found[0] if len(set(found)) == 1 else UNKNOWN


def program_version(report):
    """The version a program prints about itself, such as a desk browser. Unknown if unreadable."""
    found = re.findall(r"\d+(?:\.\d+)+", report)
    return found[0] if len(found) == 1 else UNKNOWN


def wait(phone, watch, conditions, clock, log):
    """Wait until the device answers, every sensor allows a start and no stop is reached.
    Returns (status, cause) if the pass must not start: a blind sensor refuses at once."""
    began = clock.now()
    while True:
        try:
            snapshot, late = phone.snapshot(), []
        except LinkLost:
            snapshot, late = None, ["link"]
        if snapshot is not None:
            log(snapshot)
            unreadable = watch.unreadable(snapshot)
            if unreadable:
                return "refused", "sensor unreadable: " + ", ".join(unreadable)
            late = not_ready(snapshot, conditions)
            late += [name for name, _ in stops(snapshot, watch.rules["stop"]) if name not in late]
            if not late:
                return None
        if clock.now() - began >= watch.rules["wait_seconds"]:
            return "abandoned", "still not ready after thermal.wait_seconds: " + ", ".join(late)
        clock.sleep(watch.rules["poll_seconds"])


def follow(handle, phone, watch, clock, log, beat, until=math.inf):
    """Watch one pass until the engine is done, and stop it when the time `until` comes.
    Returns (verdict, cause), or (None, None) when nothing happened. The engine is stopped
    before the next reading."""
    causes = []
    while not handle.done():
        try:
            snapshot = phone.snapshot()
            beat()
        except LinkLost as lost:
            handle.stop()
            return "interrupted", f"link lost: {lost}"
        log(snapshot)
        watch.note(snapshot)
        cause = watch.danger(snapshot)
        if cause:
            handle.stop()
            return "interrupted", cause
        if clock.now() >= until:
            handle.stop()
            return "abandoned", OVERTIME
        causes += [cause for cause in disturbed(snapshot, watch.browser) if cause not in causes]
        clock.sleep(watch.rules["poll_seconds"])
    return ("discarded", ", ".join(causes)) if causes else (None, None)


def free_memory(phone, device, need_bytes):
    """Close background apps except the kept ones. Say whether the model then fits."""
    before = phone.snapshot().get("available_bytes")
    for package in phone.background_apps():
        if package not in device["keep_apps"]:
            phone.close(package)
    after = phone.snapshot().get("available_bytes")
    wanted = need_bytes + device["memory_margin_bytes"]
    cause = None
    if not readable(after):
        cause = "sensor unreadable: available_bytes"
    elif after < wanted:
        cause = (f"not enough memory left after closing the background apps: {after} bytes free, "
                 f"{wanted} needed")
    return {"before_bytes": before, "after_bytes": after, "wanted_bytes": wanted, "cause": cause}
