"""The format of the KV cache that an engine worked with. Its entry states it (kv), and its
output may prove it: options.kv_proof is a pattern whose first group is the name of the format.
A format without proof is `unconfirmed`, as a backend is."""
import re

from . import Unreadable, trial

OTHER = "asked a cache in {asked}, the output proves {found}"


def proved(job, raw):
    """The format that an output proves, or `unconfirmed`. Another one than asked is refused."""
    pattern, asked = job["options"].get("kv_proof"), job["series"]["kv"]
    found = re.search(pattern, raw) if pattern else None
    if not found:
        return trial.UNCONFIRMED
    if found[1] != asked:
        raise Unreadable(OTHER.format(asked=asked, found=found[1]))
    return asked


def told(passes):
    """What a session proved of its cache, as the table writes it."""
    return trial.among(passes, "kv")
