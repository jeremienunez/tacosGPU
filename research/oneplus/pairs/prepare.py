"""Build an isolated copy with both kernels and optional score fingerprints."""
from pathlib import Path
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
BASE = "f60b74e094bfba8bcd508cb7c157904c24955d76"
ROOT = HERE.parents[2]


def replace(path, before, after, count=1):
    text = path.read_text()
    if text.count(before) != count:
        raise ValueError(f"unexpected source in {path.name}")
    path.write_text(text.replace(before, after))


def prepare(path):
    path = path.resolve()
    if path.is_relative_to(ROOT):
        raise ValueError("use a new directory outside the checkout")
    path.mkdir(parents=True, exist_ok=False)
    files = ["Cargo.toml", "Cargo.lock", "rustfmt.toml", "crates", "fixtures"]
    archive = subprocess.check_output(["git", "archive", BASE, *files], cwd=ROOT)
    subprocess.run(["tar", "-xf", "-", "-C", path], input=archive, check=True)
    core = path / "crates/tacosgpu-core/src"
    shutil.copyfile(HERE / "four.rs", core / "four.rs")
    replace(core / "q1.rs", "mod panel;", 'mod panel;\n#[path = "four.rs"]\npub mod four;')
    replace(core / "lib.rs", "mod q1;", "mod q1;\npub use q1::four::counts;")
    # Only the production call sites. Do not intercept the scalar tail in q1_panel.rs.
    for name, count in (("advance", 7), ("scores", 1)):
        replace(core / f"block/{name}.rs", ".gemv_f32(", ".project_four(", count)
    replace(path / "crates/tacosgpu-cli/src/model.rs",
            "consume(&mut || session.step(&mut self.work, &mut self.scores))",
            """let audit = std::env::var_os("TG_SCORE_AUDIT").is_some();
        let mut bytes = Vec::new();
        let result = consume(&mut || {
            let decision = session.step(&mut self.work, &mut self.scores);
            if audit && matches!(decision, Ok(GenerationStep::Token(_) | GenerationStep::Eos)) {
                bytes.clear();
                for value in &self.scores {
                    bytes.extend_from_slice(&value.to_le_bytes());
                }
                let digest = sha256(&bytes);
                let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
                eprintln!("scores {hex}");
            }
            decision
        });
        let (blocks, head) = tacosgpu_core::counts();
        eprintln!("projections {blocks} {head}");
        result""")


if __name__ == "__main__":
    prepare(Path(sys.argv[1]))
