"""Run the scenario tests of the witness: python3 research/hybrid/engine/tests.py

One test per realised scenario of engine.feature, named bdd_<identifier>, in tests/. They
need no browser, no model and no network: a scenario proved in a browser is held here by
its rule and by the hashes that the replay left in base.json. The numbers of this folder
are checked like those of the bench; the files of the witness are exempt by name, since
they are kept as they came."""
import importlib
import importlib.util
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).parent
REPOSITORY = HERE.parents[2]
WHY = "a file of the witness, kept as it came"


def collect():
    """Every bdd_ test of tests/, and the names defined twice."""
    tests, twice = {}, []
    for path in sorted((HERE / "tests").glob("test_*.py")):
        module = importlib.import_module(f"tests.{path.stem}")
        for name in dir(module):
            if name.startswith("bdd_"):
                twice += [name] * (name in tests)
                tests[name] = getattr(module, name)
    return tests, twice


def numbers():
    """The hard-coded numbers of this folder, outside the files of the witness."""
    spec = importlib.util.spec_from_file_location("check_literals", REPOSITORY / "scripts" / "check_literals.py")
    literals = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(literals)
    folder = str(HERE.relative_to(REPOSITORY))
    kept = [line.split()[1] for line in (HERE / "origin.sha256").read_text().splitlines()]
    exempt = {f"{folder}/{name}": WHY for name in kept if pathlib.Path(name).suffix in literals.LANGUAGES}
    checked, found = literals.check(REPOSITORY, (folder,), exempt)
    assert checked, "no file of this folder was checked"
    return found


def main():
    sys.path.insert(0, str(HERE))
    tests, twice = collect()
    feature = (HERE / "engine.feature").read_text()
    realised = set(re.findall(r"@implemented @(bdd_\w+)", feature))
    declared = re.findall(r"@(?:implemented|planned) @(bdd_\w+)", feature)
    assert len(declared) == len(set(declared)), "an identifier is used by two scenarios"
    assert not twice, f"two tests for one scenario: {twice}"
    assert set(tests) <= realised, f"tests without a realised scenario: {sorted(set(tests) - realised)}"
    missing = sorted(realised - set(tests))
    assert not missing, f"realised scenarios without a test: {missing}"
    for name in sorted(tests):
        tests[name]()
    found = numbers()
    assert not found, f"numbers written outside a named constant: {found}"
    print(f"Witness scenarios: {len(tests)} pass, {len(set(declared) - realised)} are still planned.")


if __name__ == "__main__":
    main()
