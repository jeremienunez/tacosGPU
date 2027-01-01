"""Engine modules share one interface: prepare, run, parse. The bench assumes nothing else.

prepare(job, session) -> {"version": text, "fresh_install": bool}; cheap when nothing changed
run(job, session)     -> handle with done(), stop() and output()
parse(raw, job)       -> {"input_tokens", "output_tokens", "context", "reused", "backend" (the one
                          that this output proves, or None), and either
                          "token_ms" (one time per token) or "own_rate" + "rate_definition"}

A vocabulary is also a module of this directory: encode(text) -> list of token identifiers.
"""
import importlib
import re

INTERFACE = ("prepare", "run", "parse")


class Unavailable(Exception):
    """This cannot be measured here and now. The message is the reason."""


class Unreadable(Exception):
    """The output of an engine cannot be trusted. The message is the reason."""


class LinkLost(Exception):
    """The device no longer answers."""


class Session:
    """What an engine module may use: the device, the clock, where to write, and a way
    to declare what it creates. An engine with a device-side guard replaces `beat`."""

    def __init__(self, phone, clock, created, path):
        self.phone, self.clock, self.created, self.path = phone, clock, created, path
        self.pass_index, self.beat = 0, lambda: None
        self.kept = {}  # what an engine module keeps from one pass to the next


def job(item, values):
    """What one series asks of an engine module. The bench adds the prompt, and gives the
    sizes of a point that the file of the model decides. The arguments that ask the engine
    for a format of cache (options.kv_arguments) join its own."""
    entry = values["engines"][item["engine"]]
    options = dict(entry.get("options", {}))
    asked = options.pop("kv_arguments", {}).get(item.get("kv"))
    if asked:
        options["arguments"] = [*options.get("arguments", []), *asked]
    return {"series": item, "point": values["points"][item["point"]], "backend": item["backend"],
            "model": values["models"][item["model"]], "options": options,
            "kv_bits": values["kv_formats"].get(item.get("kv"), {}).get("bits"),
            "device": values["devices"][item["device"]], "server": values["server"],
            "browser": bool(entry.get("browser")), "provenance": values.get("provenance", {})}


def refusal(job, text):
    """What the engine itself says when a point does not fit it, or None: the pattern is a
    setting of its entry (options.refusals), taken from one of its real refusals."""
    pattern = job["options"].get("refusals")
    found = re.search(pattern, text) if pattern else None
    return found and found[0]


def module(name):
    try:
        return importlib.import_module(f"{__name__}.{name}")
    except ModuleNotFoundError as error:
        raise Unavailable(f"no module named {name} in engines/") from error


def load(name):
    """Import engines/<name>.py and refuse a module that lacks a function."""
    found = module(name)
    missing = [function for function in INTERFACE if not callable(getattr(found, function, None))]
    if missing:
        raise Unavailable(f"engine module {name} lacks {', '.join(missing)}")
    return found


def encoder(name):
    found = module(name)
    if not callable(getattr(found, "encode", None)):
        raise Unavailable(f"vocabulary module {name} lacks encode")
    return found.encode
