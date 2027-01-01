"""The fixed conversations that are given to the reference runtime, read from a JSON file.

The file lists them under `conversations`: for each a name, what it `shows`, and its
messages, a `role` and a `text` each. In a list made for the thinking of a model, an answer
may also carry its `thinking`.
"""
import json
import re

from reference_record import LONGEST_RECORD, read_bytes, stop

ROLES, MOST_MESSAGES = ("system", "user", "assistant"), 64
FIELDS, THINKING = {"role", "text"}, "thinking"


def is_message(message, thinking):
    """Whether this is a role and a text and, where a list takes it, the thinking of an answer."""
    if not isinstance(message, dict) or message.get("role") not in ROLES:
        return False
    more = {THINKING} if thinking and message["role"] == "assistant" else set()
    return FIELDS <= set(message) <= FIELDS | more and all(isinstance(value, str) for value in message.values())


def conversations_of(script, path, thinking=False):
    """The conversations that a JSON file lists, each name once. Roles and texts are given
    back as bytes; with `thinking`, the thinking of each message too, empty where it has none."""
    def require(condition, message):
        if not condition:
            stop(script, message)

    try:
        entries = json.loads(read_bytes(script, path, LONGEST_RECORD).decode("utf-8"))["conversations"]
    except (ValueError, KeyError, TypeError):
        stop(script, f"{path}: not a JSON file with `conversations`")
    require(isinstance(entries, list) and entries, f"{path}: `conversations` lists nothing")
    found = []
    for entry in entries:
        require(isinstance(entry, dict) and isinstance(entry.get("name"), str)
                and re.fullmatch(r"[a-z0-9-]+", entry["name"]) is not None, f"{path}: an entry has no name")
        name, messages = entry["name"], entry.get("messages")
        require(isinstance(entry.get("shows"), str) and entry["shows"] != "", f"{name}: nothing says what it shows")
        require(isinstance(messages, list) and 0 < len(messages) <= MOST_MESSAGES,
                f"{name}: no message, or more than {MOST_MESSAGES}")
        require(all(is_message(message, thinking) for message in messages),
                f"{name}: a message is not a role and a text")
        try:
            found.append({"name": name, "messages": [
                {field: message.get(field, "").encode("utf-8") for field in ("role", "text", THINKING)}
                for message in messages]})
        except UnicodeEncodeError:
            stop(script, f"{name}: a text is not made of whole characters")
    names = [entry["name"] for entry in found]
    twice = sorted({name for name in names if names.count(name) > 1})
    require(not twice, f"several conversations have the same name: {', '.join(twice)}")
    return found
