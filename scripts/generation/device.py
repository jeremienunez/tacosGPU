"""Isolate each trial in a fresh process. Only the worker measures time."""
import os
import platform
import re
import subprocess
import tempfile
from contextlib import contextmanager
from pathlib import Path


def shell(*args):
    return subprocess.check_output(args, text=True, timeout=30).strip()


def adb(command):
    return shell("adb", "-d", "shell", "-T", command)


def read(path):
    try:
        return Path(path).read_text().strip()
    except OSError:
        return ""


def memory(text):
    match = re.search(r"^MemTotal:\s+(\d+) kB", text, re.M)
    return int(match[1]) * 1024 if match else None


def battery(text):
    def value(key):
        match = re.search(rf"^\s*{key}:\s*(-?\d+)\s*$", text, re.M)
        return int(match[1]) if match else None

    raw = value("temperature")
    return (raw / 10 if raw is not None else None), value("level")


def android():
    maker, model, soc, release, abi = adb(
        "getprop ro.product.manufacturer; getprop ro.product.model; getprop ro.soc.model; "
        "getprop ro.build.version.release; getprop ro.product.cpu.abi").splitlines()
    if abi != "arm64-v8a":
        raise ValueError("expected an ARM64 Android device")
    info = dict(device_id=model, hardware=f"{maker} {model} {soc}".strip(), arch=abi,
                os=f"Android {release}", ram_bytes=memory(adb("cat /proc/meminfo")),
                temperature_source="battery (dumpsys battery, tenths C)",
                power_mode="USB attached", adb_version=shell("adb", "version").splitlines()[1])

    def sample():
        try:
            return battery(adb("dumpsys battery"))
        except (OSError, subprocess.SubprocessError):
            return None, None

    return info, sample


def linux():
    processor = re.search(r"^model name\s*:\s*(.+)", read("/proc/cpuinfo"), re.M)
    hardware = read("/proc/device-tree/model").rstrip("\0") or (
        processor[1] if processor else platform.machine())
    info = dict(device_id="local", hardware=hardware, arch=platform.machine(),
                os=f"{platform.system()} {platform.release()}", ram_bytes=memory(read("/proc/meminfo")),
                temperature_source=None, power_mode=read(
                    "/sys/firmware/acpi/platform_profile") or None, adb_version=None)
    sensor = None
    for zone in sorted(Path("/sys/class/thermal").glob("thermal_zone*")):
        name = read(zone / "type")
        if name in ("x86_pkg_temp", "cpu-thermal", "cpu_thermal", "soc_thermal"):
            sensor = zone / "temp"
            info["temperature_source"] = f"{name} ({zone.name}, millidegrees C)"
            break

    def sample():
        raw = read(sensor) if sensor else ""
        return (int(raw) / 1000 if re.fullmatch(r"-?\d+", raw) else None), None

    return info, sample


@contextmanager
def command(args, binary, reference):
    """Transfer only the verified model, executable and optional public system fixture."""
    with tempfile.TemporaryDirectory() as tmp:
        system = Path(tmp) / "system"
        if reference.system is not None:
            system.write_bytes(reference.system)
        options = [] if args.threads is None else ["--threads", str(args.threads)]
        if options and options[-1] not in ("1", "2", "3", "4"):
            raise ValueError("invalid thread count")
        sizes = [str(args.context), str(args.max_new_tokens)]
        if not args.adb:
            cmd = ["prlimit", "--as=4000000000:4000000000"] if args.cap_4gb else []
            cmd += [str(binary), *options, str(args.model), *sizes]
            if reference.system:
                cmd.append(str(system))
            env = os.environ.copy()
            if args.cap_4gb:
                env["TACOSGPU_CAP_4GB"] = "1"
            yield cmd, env
            return
        remote = adb("umask 077; mktemp -d /data/local/tmp/tg007.XXXXXXXX")
        if not re.fullmatch(r"/data/local/tmp/tg007\.[A-Za-z0-9]{8}", remote):
            raise ValueError("unrecognized remote temporary directory")
        try:
            def push(path, name):
                subprocess.run(["adb", "-d", "push", str(path), f"{remote}/{name}"],
                               check=True, stdout=subprocess.DEVNULL, timeout=300)

            push(binary, "generation")
            push(args.model, "model")
            if reference.system:
                push(system, "system")
                sizes.append("system")
            adb(f"cd {remote} && chmod 700 generation && chmod 600 model")
            cap = "ulimit -v 3906250 && export TACOSGPU_CAP_4GB=1 && " if args.cap_4gb else ""
            run = f"cd {remote} && {cap}exec ./generation " + " ".join([*options, "model", *sizes])
            yield ["adb", "-d", "shell", "-T", run], None
        finally:
            adb(f"cd {remote} && rm -f generation model system && cd / && rmdir {remote}")


def cached_bytes(path, cold=False):
    """Linux only. Never drop system caches. Inspect the file before loading."""
    if cold:
        with path.open("rb") as file:
            os.posix_fadvise(file.fileno(), 0, 0, os.POSIX_FADV_DONTNEED)
    try:
        resident = int(shell("fincore", "-bnro", "RES", path.resolve()))
    except (OSError, ValueError, subprocess.SubprocessError):
        resident = None
    if cold and resident != 0:
        raise ValueError("could not verify an empty file cache")
    return resident
