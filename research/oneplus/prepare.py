"""Add the thread experiment to a private git archive of the pinned baseline."""
from pathlib import Path
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
BASE = "b7a4606"
ROOT = HERE.parents[1]


def prepare(path):
    path = path.resolve()
    if path.is_relative_to(ROOT):
        raise ValueError("use a new directory outside the checkout")
    path.mkdir(parents=True, exist_ok=False)
    paths = ["Cargo.toml", "Cargo.lock", "rustfmt.toml", "crates", "fixtures"]
    archive = subprocess.check_output(["git", "archive", BASE, *paths], cwd=ROOT)
    subprocess.run(["tar", "-xf", "-", "-C", path], input=archive, check=True)
    source = path / "crates/tacosgpu-core/src/q1.rs"
    original = source.read_text()
    signature = "    pub fn gemv_f32(&self, input: &[f32], output: &mut [f32]) -> Result<(), Error> {"
    if original.count(signature) != 1:
        raise ValueError("unexpected projection source")
    wrapper = signature + "\n        parallel::project(self, input, output)\n    }\n\n"
    code = original.replace(signature, wrapper + signature.replace("pub fn gemv_f32", "fn serial"))
    source.write_text(code.replace("use crate::Error;", '#[path = "parallel.rs"]\nmod parallel;\nuse crate::Error;', 1))
    shutil.copyfile(HERE / "parallel.rs", source.with_name("parallel.rs"))


if __name__ == "__main__":
    prepare(Path(sys.argv[1]))
