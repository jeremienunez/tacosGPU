//! Scenario n05 of features/settings.feature: the bound of the context is the length
//! that the file of the model declares.
//!
//! | Variable | What it gives | Without it |
//! |---|---|---|
//! | `TACOSGPU_BONSAI_GGUF` | the pinned 1.7B file | the test fails |
//! | `TACOSGPU_HYBRID_MODELS` | the directory of the pinned hybrid files | only the 1.7B file is held |
//!
//! The test reads the length itself, by the reader of the core, under the key that the
//! architecture of the file names: it is written nowhere here. Nothing is generated: a
//! plan counts the memory of the longest context without taking it.
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tacosgpu_cli::{index_len, read_directory, ADMITTED};
use tacosgpu_core::{Gguf, GgufLimits};

const DENSE: &str = "TACOSGPU_BONSAI_GGUF";
const HYBRID: &str = "TACOSGPU_HYBRID_MODELS";
const DONE: i32 = 0;
const FAILED: i32 = 1;
const REFUSED: i32 = 2;

struct Gave {
    code: Option<i32>,
    out: String,
    log: String,
}

fn run(model: &Path, options: &[&str], input: &str) -> Gave {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tacosgpu"))
        .arg("--model")
        .arg(model)
        .args(options)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    // A command refused before it reads may have closed its input already.
    let _ = child.stdin.take().expect("an input").write_all(input.as_bytes());
    let output = child.wait_with_output().expect("the program ends");
    Gave {
        code: output.status.code(),
        out: String::from_utf8(output.stdout).expect("a text"),
        log: String::from_utf8(output.stderr).expect("a diagnostic"),
    }
}

/// The length of context that a file declares: `start` holds its directory.
fn declared(start: &[u8]) -> u64 {
    let mut index = vec![0; index_len(start).expect("the start of a directory")];
    let gguf =
        Gguf::parse_directory(start, &GgufLimits::default(), &mut index).expect("a directory");
    let architecture = gguf.metadata("general.architecture").and_then(|value| value.as_str());
    let key = format!("{}.context_length", architecture.expect("an architecture"));
    gguf.metadata(&key).and_then(|value| value.as_u64()).expect("a length of context")
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF; TACOSGPU_HYBRID_MODELS adds the hybrid files"]
#[test]
fn bdd_n05_file_bound() {
    // Étant donné chaque fichier admis et la longueur de contexte qu'il déclare
    let dense: PathBuf = std::env::var_os(DENSE).unwrap_or_else(|| panic!("set {DENSE}")).into();
    let length = declared(&fs::read(&dense).expect("the 1.7B file"));
    let mut files = vec![(dense, length)];
    for entry in &ADMITTED {
        let Some(models) = std::env::var_os(HYBRID) else { break };
        let path = PathBuf::from(models).join(entry.name);
        match File::open(&path) {
            Ok(file) => {
                let directory = read_directory(file, entry).expect("the directory of the file");
                files.push((path, declared(&directory)));
            }
            Err(_) => println!("bound\t{}\tignored: the file is absent", entry.name),
        }
    }
    for (path, length) in files {
        let name = path.display().to_string();
        let (at, above) = (length.to_string(), (length + 1).to_string());
        // Quand je demande cette longueur
        let plan = run(&path, &["--context", &at, "--memory-plan"], "");
        // Alors la première n'est refusée que si la mémoire manque, avec la raison
        assert_eq!((plan.code, plan.log.as_str()), (Some(DONE), ""), "{name}");
        assert!(plan.out.starts_with(&format!("{{\"context\":{at},")), "{name}: {}", plan.out);
        let field = plan.out.split("\"required_bytes\":").nth(1).expect("the bytes of a plan");
        let required: u64 = field.split(',').next().unwrap().parse().unwrap();
        let short = (required - 1).to_string();
        let options = ["--context", &at, "--memory-plan", "--memory-budget-bytes", &short];
        let lacking = run(&path, &options, "");
        let reason =
            format!("tacosgpu: InsufficientMemory {{ required: {required}, budget: {short} }}\n");
        assert_eq!((lacking.code, lacking.out.as_str()), (Some(FAILED), ""), "{name}");
        assert_eq!(lacking.log, reason, "{name}");
        // puis une de plus
        // Et la seconde est refusée avant tout calcul, par le nom du réglage et la valeur du fichier
        let bound = format!("expected --context 1..={at}\n");
        let plan = ["--context", &above, "--memory-plan"];
        let generation = ["--context", &above, "--max-new-tokens", "1"];
        for options in [&plan[..], &generation[..]] {
            let found = run(&path, options, "Hello");
            assert_eq!((found.code, found.out.as_str()), (Some(REFUSED), ""), "{name}");
            assert!(found.log.starts_with(&bound), "{name}: {}", found.log);
        }
        println!("bound\t{name}\t{at}");
    }
}
