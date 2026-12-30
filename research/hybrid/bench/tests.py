"""Run the scenario tests of the bench: python3 research/hybrid/bench/tests.py

One test per realised scenario of bench.feature, named bdd_<identifier>. They live in
engines/tests/ and need no phone and no network. A scenario proved by another suite is
listed in ELSEWHERE with the file that holds its test."""
import importlib
import pathlib
import re

HERE = pathlib.Path(__file__).parent
REPOSITORY = HERE.parents[2]
ELSEWHERE = {"bdd_e26_lab_context": HERE.parent / "tests.mjs",
             "bdd_e27_literals_seen": REPOSITORY / "scripts" / "tests" / "test_literals.py",
             "bdd_e28_literals_coverage": REPOSITORY / "scripts" / "tests" / "test_literals.py"}


def collect():
    """Every bdd_ test of engines/tests/, and the files where a name is defined twice."""
    tests, twice = {}, []
    for path in sorted((HERE / "engines" / "tests").glob("test_*.py")):
        module = importlib.import_module(f"engines.tests.{path.stem}")
        for name in dir(module):
            if name.startswith("bdd_"):
                twice += [name] * (name in tests)
                tests[name] = getattr(module, name)
    return tests, twice


def main():
    tests, twice = collect()
    feature = (HERE / "bench.feature").read_text()
    realised = set(re.findall(r"@implemented @(bdd_\w+)", feature))
    declared = re.findall(r"@(?:implemented|planned) @(bdd_\w+)", feature)
    assert len(declared) == len(set(declared)), "an identifier is used by two scenarios"
    assert not twice, f"two tests for one scenario: {twice}"
    assert set(tests) <= realised, f"tests without a realised scenario: {sorted(set(tests) - realised)}"
    missing = sorted(realised - set(tests) - set(ELSEWHERE))
    assert not missing, f"realised scenarios without a test: {missing}"
    for name, path in ELSEWHERE.items():
        if name in realised:
            assert path.read_text().count(name) == 1, f"{name} is not proved once in {path.name}"
    for name in sorted(tests):
        tests[name]()
    there = sorted(realised & set(ELSEWHERE))
    print(f"Bench scenarios: {len(tests)} pass here, {len(there)} are proved by other suites, "
          f"{len(set(declared) - realised)} are still planned.")


if __name__ == "__main__":
    main()
