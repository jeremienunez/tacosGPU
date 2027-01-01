"""The check of dependencies: every way to take a crate from elsewhere, and what is ours."""
import pathlib
import subprocess
import sys
import tempfile

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
import check_dependencies as check  # noqa: E402

CRATE = "crates/tacosgpu-core/Cargo.toml"
NATIVE = check.ALLOWED + "/Cargo.toml"
REFUSED = [
    (CRATE, '[dependencies]\nwgpu = "31"\n'),
    (CRATE, '[dependencies]\nwgpu = { version = "31", optional = true }\n'),
    (CRATE, '[dependencies.wgpu]\nversion = "31"\noptional = true\n'),
    (CRATE, '[dev-dependencies]\nwgpu = "31"\n'),
    (CRATE, '[build-dependencies]\nwgpu = { git = "https://example.org/wgpu" }\n'),
    (CRATE, '[target."cfg(unix)".dependencies]\nwgpu = "31"\n'),
    (CRATE, '[dependencies]\nwgpu = { path = "../../../wgpu" }\n'),  # out of the repository
    ("Cargo.toml", '[workspace.dependencies]\nwgpu = "31"\n'),
    ("Cargo.lock", '[[package]]\nname = "wgpu"\nversion = "31.0.1"\nsource = "registry"\n'),
    ("crates/tacosgpu-native-too/Cargo.toml", '[dependencies]\nwgpu = "31"\n'),
]
ACCEPTED = [
    (CRATE, '[package]\nname = "tacosgpu-core"\n[features]\nwgpu = []\n'),
    (CRATE, '[dependencies]\ntacosgpu-gpu = { path = "../tacosgpu-gpu" }\n'),
    (CRATE, '[dependencies]\ntacosgpu-gpu.workspace = true\n'),
    ("Cargo.lock", '[[package]]\nname = "tacosgpu-core"\nversion = "0.1.0"\n'),
    (NATIVE, '[dependencies]\nwgpu = "=31.0.1"\n'),
    (check.ALLOWED + "/Cargo.lock", '[[package]]\nname = "wgpu"\nsource = "registry"\n'),
]


def found(name, text):
    """What the check says of a repository that holds this file alone."""
    with tempfile.TemporaryDirectory() as work:
        root = pathlib.Path(work)
        subprocess.run(["git", "init", "-q"], cwd=root, check=True)
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        (root / name).write_text(text, encoding="utf-8")
        assert check.known(root) == [name]
        return check.faults(root, check.known(root))


for NAME, TEXT in REFUSED:
    SAID = found(NAME, TEXT)
    assert len(SAID) == 1 and SAID[0].startswith(f"{NAME} depends on wgpu: "), (NAME, TEXT, SAID)
for NAME, TEXT in ACCEPTED:
    assert found(NAME, TEXT) == [], (NAME, TEXT)
# The program of the card brings its crates to whoever depends on it: nothing of ours does.
SAID = found(CRATE, '[dependencies]\ntacosgpu-native = { path = "../tacosgpu-native" }\n')
assert len(SAID) == 1 and "tacosgpu-native" in SAID[0], SAID
DONE = subprocess.run([sys.executable, SCRIPTS / "check_dependencies.py"], capture_output=True, text=True)
assert DONE.returncode == 0 and DONE.stdout.startswith("Dependencies: "), DONE.stderr
print(f"Dependencies: {len(REFUSED) + 1} refused, {len(ACCEPTED)} accepted.")
