"""What the installer puts on a device, and what it takes away: its command, launched on a
phone that is a directory of this machine."""
import contextlib
import io
import json
import pathlib

from engines import device as devices, install, native

from .support import raises
from .test_native import OVERLAY, STAND, TOOL, stand

WITNESS, STRANGER = "witness.txt", "a-model-the-bench-did-not-install"


def command(loaded, phone, *words):
    """One launch of engines.install. Returns its code and what it printed."""
    plain, devices.connect = devices.connect, lambda *_: phone
    try:
        with contextlib.redirect_stdout(io.StringIO()) as said:
            code = install.main(["--campaign", str(OVERLAY), "--only", TOOL, *words,
                                 "--set", f"provenance.record={loaded.values['provenance']['record']}",
                                 "--set", f"devices.{STAND}.remote_dir={phone.device['remote_dir']}"])
    finally:
        devices.connect = plain
    return code, said.getvalue()


def tree(root):
    """Every file and folder under a directory, with the content of the files."""
    return {str(path.relative_to(root)): path.read_text() if path.is_file() else None
            for path in pathlib.Path(root).rglob("*")}


def put(path, text=""):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def bdd_e44_remove_only_installed():
    loaded, phone, session, job, _ = stand("#!/bin/sh\n")
    root, record = pathlib.Path(phone.device["remote_dir"]), pathlib.Path(loaded.values["provenance"]["record"])
    engine, model = native.names(job)
    assert command(loaded, phone)[0] == 0
    installed, listed = tree(root), json.loads(record.read_text())
    # What stands beside: a file in the folder of the engine, a neighbour whose name is longer,
    # with the mark of its runs, and a model that the bench did not install.
    put(root / engine / WITNESS, "mine")
    put(root / f"{model}-gpu" / "weights.bin", "the neighbour")
    neighbour = root / f"ran-litert-lm-android-gpu-gpu-{model}-gpu"
    put(neighbour)
    put(root / STRANGER / "weights.bin", "a stranger")
    ran = pathlib.Path(native.ran(job, session))
    put(ran)
    code, said = command(loaded, phone, "--remove")
    left = tree(root)
    assert left.pop(f"{engine}/{WITNESS}", None) == "mine" and WITNESS in said, f"the witness is gone: {said}"
    for name, text in ((f"{model}-gpu", "the neighbour"), (STRANGER, "a stranger")):
        assert left.pop(name, 0) is None and left.pop(f"{name}/weights.bin") == text
    assert code == 0 and set(left) - {neighbour.name} == {engine}, left  # its folder holds the witness
    # The record named each path of the device with its exact mark; once removed, it names none.
    kept = listed["installed"][STAND]
    assert set(kept) == {engine, model} and {**kept[engine]["files"], **kept[model]["files"]} == {
        str(root / name): installed[name + ".proved"].strip() for name, text in installed.items()
        if text is not None and not name.endswith(".proved")}
    assert not json.loads(record.read_text())["installed"][STAND]
    # The mark of a neighbour goes with its engine, whose runs it counts, never with a longer name.
    put(neighbour)
    assert command(loaded, phone)[0] == 0
    put(ran)
    entries = install.wanted(loaded, STAND, TOOL)
    install.remove(phone, phone.device, model, entries[model])
    assert neighbour.is_file() and not ran.exists() and not (root / model).exists()
    # Removed, or never installed: no list, nothing is deleted, and the bench says so.
    before = tree(root)
    code, said = command(loaded, phone, "--remove")
    assert code == 1 and f"{model} not removed" in said and "no list" in said, said
    assert set(before) - set(tree(root)) and (root / engine / WITNESS).is_file()  # the engine had its list
    # Installed by a version that kept no list: the same refusal, with what is there. Launched
    # again, the installer checks the files that are there, lists them, and they can go.
    assert command(loaded, phone)[0] == 0
    content = json.loads(record.read_text())
    del content["installed"]
    record.write_text(json.dumps(content))
    before = tree(root)
    code, said = command(loaded, phone, "--remove")
    assert code == 1 and said.count("not removed") == len((engine, model)) and tree(root) == before, said
    assert "liblitert-lm.so" in said and "weights.bin" in said
    code, said = command(loaded, phone)
    assert code == 0 and install.THERE in said and install.SENT not in said
    # A file changed on the device since its install is not the one that the bench left there.
    program = pathlib.Path(root / engine / "litert_lm")
    program.write_text("changed by someone")
    code, said = command(loaded, phone, "--remove")
    assert program.read_text() == "changed by someone" and str(program) in said
    assert not (root / engine / "liblitert-lm.so").exists() and not (root / model).exists()
    # The device itself deletes files, one by one: no folder, and nothing outside its own.
    raises(Exception, phone.remove, "file", str(root / STRANGER))
    assert (root / STRANGER / "weights.bin").is_file()
    raises(ValueError, phone.remove, "file", f"{root}/../{record.name}")
    assert record.is_file()
