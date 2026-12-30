"""Scenario y01: the witness is the prototype of origin, and the product never imports it."""
import hashlib
import pathlib
import tempfile

import compare
import product

ENGINE = pathlib.Path(compare.__file__).parent
REPOSITORY = ENGINE.parents[2]
LISTING = ENGINE / "origin.sha256"
MODULES, LAUNCHER, LOADER = ".mjs", "pc.cjs", "loader.mjs"
OWN = {"isolated.mjs"}


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def bdd_y01_untouched_import():
    # Étant donné les empreintes du prototype d'origine
    listed = [line.split()[1] for line in LISTING.read_text().splitlines()]
    modules = sorted(path.name for path in ENGINE.glob("*" + MODULES) if path.name not in OWN)
    # Quand je contrôle le dossier du témoin et les fichiers du produit
    # Alors chaque fichier du témoin a son empreinte d'origine
    assert sorted(listed) == sorted(modules + [LAUNCHER]), "the listing names other files"
    assert product.unchanged(ENGINE, LISTING, sha256) == []
    assert (ENGINE / LOADER).read_bytes() == (ENGINE.parent / LOADER).read_bytes()
    with tempfile.TemporaryDirectory() as scratch:
        copy = pathlib.Path(scratch)
        for name in listed:
            (copy / name).write_bytes((ENGINE / name).read_bytes())
        (copy / listed[0]).write_bytes((ENGINE / listed[0]).read_bytes() + b"\n")
        (copy / listed[1]).unlink()
        assert product.unchanged(copy, LISTING, sha256) == [
            f"{listed[0]} is not the file of origin", f"{listed[1]} is missing"]
    # Et aucun fichier du produit n'importe le témoin ni BitGPU
    settings = compare.SETTINGS["product"]
    assert product.imports(REPOSITORY, settings) == []
    with tempfile.TemporaryDirectory() as scratch:
        fake = pathlib.Path(scratch)
        root = fake / settings["roots"][0] / "src"
        root.mkdir(parents=True)
        (root / "page.mjs").write_text('import { create } from "../research/hybrid/engine/runtime.mjs";\n')
        (root / "lib.rs").write_text("//! BitGPU is only named here.\nuse bitgpu::Engine;\n")
        (root / "note.mjs").write_text("// compared with BitGPU on the same prompt\nexport const A = 1;\n")
        (root / "Cargo.toml").write_text('[dependencies]\nbitgpu = "1"\n')
        skipped = fake / settings["roots"][0] / settings["skipped"][0]
        skipped.mkdir()
        (skipped / "witness.mjs").write_text('import { engine } from "./bitgpu.mjs";\n')
        found = sorted(path for path, _ in product.imports(fake, settings))
        assert [pathlib.Path(path).name for path in found] == ["Cargo.toml", "lib.rs", "page.mjs"], found
