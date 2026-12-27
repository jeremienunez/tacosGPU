"""Estimate from first-parent changes only, never from PR count or task age."""
from datetime import datetime, timezone
import math
import subprocess

from .tasks import parse, scope, totals

DAY = 86400


def git(root, *args):
    return subprocess.check_output(["git", "-C", str(root), *args], text=True)


def snapshots(root):
    # The first-parent history represents what actually reached the main branch.
    # No markers in older revisions is normal, not evidence of zero progress.
    log = git(root, "log", "--first-parent", "--format=%ct %H", "--", "TODO.md")
    result = []
    for line in reversed(log.splitlines()):
        seconds, sha = line.split()
        text = git(root, "show", f"{sha}:TODO.md")
        try:
            tasks = parse(text)
        except ValueError:
            tasks = None
        result.append((int(seconds), tasks))
    return result


def estimate(current, observations, now):
    done, total = totals(current)
    if done == total:
        return (0, 0)
    # Reset whenever IDs, stages or weights change; do not credit scope changes.
    stable = []
    for when, tasks in observations:
        if tasks is None or scope(tasks) != scope(current):
            stable = []
        else:
            stable.append((when, tasks))
    if not stable or stable[-1][1] != current:
        return None
    if any(a[0] > b[0] for a, b in zip(stable, stable[1:])) or stable[-1][0] > now:
        return None
    # Compare observed net progress over up to 28 and 14 calendar days.
    # A full week and three net newly completed tasks are required per window.
    recent_start = max(stable[0][0], now - 14 * DAY)
    recent_initial = next(t for ts, t in reversed(stable) if ts <= recent_start)
    if done <= totals(recent_initial)[0]:
        return None
    bounds = []
    for days in (14, 28):
        start = max(stable[0][0], now - days * DAY)
        if now - start < 7 * DAY:
            continue
        initial = next(t for ts, t in reversed(stable) if ts <= start)
        net_count = sum(t.done for t in current.values()) - sum(t.done for t in initial.values())
        delta = done - totals(initial)[0]
        if net_count < 3 or delta <= 0:
            continue
        # Require completion changes on at least two UTC dates since the baseline.
        previous = initial
        dates = set()
        for ts, tasks in stable:
            if ts <= start:
                continue
            if any(t.done and not previous[k].done for k, t in tasks.items()):
                dates.add(datetime.fromtimestamp(ts, timezone.utc).date())
            previous = tasks
        if len(dates) < 2:
            continue
        bounds.append(math.ceil((total - done) * (now - start) / (DAY * delta)))
    if not bounds:
        return None
    return min(bounds), max(bounds)
