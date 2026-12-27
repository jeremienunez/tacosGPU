"""Add two schedules to a fresh export of the original full-generation lab."""
from pathlib import Path
import runpy
import shutil
import sys

HERE = Path(__file__).resolve().parent
PAIRS = runpy.run_path(str(HERE.parent / "pairs/prepare.py"))
replace = PAIRS["replace"]


def prepare(path):
    PAIRS["prepare"](path)
    core = path / "crates/tacosgpu-core/src"
    cli = path / "crates/tacosgpu-cli/src"
    bench = path / "crates/tacosgpu-bench/src/bin/generation/main.rs"
    for src in ("four.rs", "lifetime.rs", "jobs.rs", "tests.rs"):
        shutil.copyfile(HERE / src, core / src)
    replace(core / "lib.rs", "pub use q1::four::counts;",
            "pub use q1::four::{counts, with_workers, workers};")
    replace(cli / "lib.rs", "pub use model::{with_model,", "pub use model::{with_lab_model, with_model,")
    replace(cli / "model.rs", "    let file = File::open(path)", """    with_lab_model(path, context, |model, _| run(model))
}

pub fn with_lab_model<T>(
    path: &Path,
    context: usize,
    run: impl FnOnce(&Model<'_, '_>, &mut dyn FnMut() -> Result<()>) -> Result<T>,
) -> Result<T> {
    let file = File::open(path)""")
    replace(cli / "model.rs", "    run(&Model { gguf, tokenizer, longest, context })",
            """    tacosgpu_core::with_workers(&bytes, |finish| {
        run(&Model { gguf, tokenizer, longest, context }, finish)
    })""")
    replace(cli / "model.rs", "        let (blocks, head) = tacosgpu_core::counts();",
            """        let (started, joined) = tacosgpu_core::workers();
        eprintln!("workers {started} {joined}");
        let (blocks, head) = tacosgpu_core::counts();""")
    replace(bench, "read_text, with_model,", "read_text, with_lab_model,")
    replace(bench, "    with_model(&path, context, |model| {",
            "    with_lab_model(&path, context, |model, finish| {")
    replace(bench, "            let total = request.elapsed();",
            "            finish()?;\n            let total = request.elapsed();")


if __name__ == "__main__":
    prepare(Path(sys.argv[1]))
