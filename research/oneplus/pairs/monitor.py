"""Read the current Android thermal values and this worker's own procfs counters."""
import datetime
import re
import subprocess


def utc():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()


def adb(cmd):
    return subprocess.check_output(["adb", "-d", "shell", "-T", cmd], timeout=10, text=True).strip()


def remote(path):
    if not re.fullmatch(r"/data/local/tmp/tg008\.[A-Za-z0-9]{8}", path):
        raise ValueError("unrecognized remote path")
    return path


def snapshot(directory):
    text = adb('''for p in $(pidof generation); do
  if [ "$(readlink /proc/$p/exe)" = "DIR/generation" ]; then
    echo "pid: $p"
    grep -E '^Vm(RSS|Size|HWM|Swap):|^Threads:|^Cpus_allowed_list:' /proc/$p/status
    grep '^Max address space' /proc/$p/limits
  fi
done
grep '^MemAvailable:' /proc/meminfo
dumpsys battery | grep -E '^  (temperature|level):'
dumpsys thermalservice | sed -n '/^Thermal Status:/p;/^Current temperatures from HAL:/,/^Current cooling devices from HAL:/p'
'''.replace("DIR", remote(directory)))

    def value(key, unit=1):
        m = re.search(r"^ *" + key + r":\s*(-?\d+)", text, re.M)
        return int(m[1]) * unit if m else None

    sensors = re.findall(r"Temperature\{mValue=(-?[\d.]+), mType=([0123]), mName=\w+, mStatus=(\d+)\}", text)
    cap = re.search(r"Max address space +(\d+) +(\d+) +bytes", text)
    cpus = re.search(r"Cpus_allowed_list:\s*([\d,-]+)", text)

    def peak(kind):
        return max((float(v) for v, t, _ in sensors if t == kind), default=None)

    temp = value("temperature")
    return dict(utc=utc(), pid=value("pid"), threads=value("Threads"),
                affinity=cpus[1] if cpus else None, cap=int(cap[1]) if cap else None,
                rss_bytes=value("VmRSS", 1024), hwm_bytes=value("VmHWM", 1024),
                virtual_bytes=value("VmSize", 1024), swap_bytes=value("VmSwap", 1024),
                available_bytes=value("MemAvailable", 1024), cpu_c=peak("0"), gpu_c=peak("1"),
                skin_c=peak("3"), battery_c=temp/10 if temp is not None else None,
                charge_pct=value("level"), thermal=value("Thermal Status"),
                sensor_status=max((int(s) for _, _, s in sensors), default=None))


def stop(directory, pid):
    if type(pid) is int and pid > 1:
        adb(f'if [ "$(readlink /proc/{pid}/exe)" = "{remote(directory)}/generation" ]; '
            f'then kill -TERM {pid}; fi')
