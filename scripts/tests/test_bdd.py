"""Check one-to-one binding across the test binaries, the browser scripts and the proofs on a card."""
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


def check(root, error=None):
    result = subprocess.run([sys.executable, "scripts/check_bdd.py"], cwd=root,
                            text=True, capture_output=True)
    if error is None:
        result.check_returncode()
        assert "2 mapped Rust tests, 1 future" in result.stdout, result.stdout
    else:
        assert result.returncode and error in result.stderr, result.stderr


with TemporaryDirectory() as work:
    root = Path(work)
    (root / "scripts").mkdir()
    shutil.copyfile(Path(__file__).resolve().parents[1] / "check_bdd.py", root / "scripts/check_bdd.py")
    (root / "features").mkdir()
    (root / "features/test.feature").write_text(
        "@implemented @bdd_first\nScénario: premier\n"
        "@implemented @bdd_second\nScénario: second\n"
        "@planned @bdd_future\nScénario: à venir\n", encoding="utf-8")
    core = root / "crates/tacosgpu-core/tests/example.rs"
    cli = root / "crates/tacosgpu-cli/tests/example.rs"
    core.parent.mkdir(parents=True)
    cli.parent.mkdir(parents=True)
    core.write_text("#[test]\nfn bdd_first() {}\n")
    check(root, "bdd_second")
    cli.write_text('#[ignore = "model"]\n#[test]\nfn bdd_second() {}\n')
    check(root)
    cli.write_text(cli.read_text() + core.read_text())
    check(root, "Rust test defined more than once: ['bdd_first']")
    cli.write_text('#[test]\nfn bdd_second() {}\n')
    # A scenario that a browser proves has one script, and no Rust test. What a package brings
    # along proves nothing of ours.
    with (root / "features/test.feature").open("a", encoding="utf-8") as feature:
        feature.write("@implemented @bdd_page @navigateur\nScénario: page\n")
    page, other = root / "web/gpu/tests/page.mjs", root / "web/tests/other.mjs"
    package = root / "web/site/node_modules/one/tests/page.mjs"
    for file in (page, other, package):
        file.parent.mkdir(parents=True)
    package.write_text('passed("bdd_page");\n')
    check(root, "bdd_page")
    page.write_text('passed("bdd_page");\n')
    check(root)
    other.write_text('passed("bdd_page");\n')
    check(root, "browser script defined more than once: ['bdd_page']")
    other.write_text('passed("bdd_first");\n')
    check(root, "bdd_first")
    other.unlink()
    cli.write_text(cli.read_text() + "#[test]\nfn bdd_page() {}\n")
    check(root, "bdd_page")
    cli.write_text('#[test]\nfn bdd_second() {}\n')
    check(root)
    # A scenario that a card proves is said by the tests of the native program, and by nobody else.
    with (root / "features/test.feature").open("a", encoding="utf-8") as feature:
        feature.write("@implemented @bdd_card @carte\nScénario: carte\n")
    judge = root / "crates/tacosgpu-native/tests/judge.rs"
    judge.parent.mkdir(parents=True)
    page.write_text('passed("bdd_page");\npassed("bdd_card");\n')
    check(root, "bdd_card")
    page.write_text('passed("bdd_page");\n')
    check(root, "bdd_card")
    judge.write_text('passed("bdd_card");\n')
    check(root)
    with (root / "features/test.feature").open("a", encoding="utf-8") as feature:
        feature.write("@implemented @bdd_both @carte @navigateur\nScénario: deux\n")
    check(root, "bdd_both")
