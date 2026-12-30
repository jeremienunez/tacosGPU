//! The pinned hybrid files through the program itself, held to what the reference
//! runtime gave on them: the tokens, the text and why the generation stops.
//!
//! The files are out of Git, and so is what the reference runtime gave. The tests run
//! only when they are asked for (`--ignored`, with `--release`: a file is read whole and
//! held to its SHA-256), and read every setting in the environment. `pinned_directories`
//! needs the files alone: it holds the length of each directory in the list of the
//! admitted files to the file itself, and counts the bytes that a plan reads.
//!
//! | Variable | What it gives | Without it |
//! |---|---|---|
//! | `TACOSGPU_HYBRID_MODELS` | the directory of the pinned files | the test fails |
//! | `TACOSGPU_HYBRID_REFERENCE` | the directory of the `reference-<name>.tsv` files | the test fails |
//! | `TACOSGPU_HYBRID_FILES` | the files to hold, by name: `2b,4b` | all four |
//! | `TACOSGPU_HYBRID_TOKENS` | how many tokens of the reference are asked for | 8 |
//! | `TACOSGPU_HYBRID_PARTED` | `27b:24`: the step at which a file is known to leave the reference at a near tie | none |
//! | `TACOSGPU_HYBRID_ALONE` | the files that are also run on one thread | `2b` |
//! | `TACOSGPU_HYBRID_PROGRAM` | the program to hold | the one built with this test |
//!
//! A reference names its file, its prompt and its tokens, and says how it ended: on
//! its quota, or on an end of text, which is then its last token. A file
//! `content-<name>.txt` beside it, if there is one, is the text that the reference
//! runtime wrote for those tokens. A file that is absent is printed as ignored.
//!
//! The program generates freely: once it has chosen another token than the reference,
//! at a step that `TACOSGPU_HYBRID_PARTED` names, what follows is its own text, and
//! is no longer compared. tests/hybrid_real.rs of the core judges such a step.
use std::fs;
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;
use tacosgpu_cli::{index_len, read_directory, ADMITTED};
use tacosgpu_core::{setting, Gguf, GgufError, GgufLimits};

const MODELS: &str = "TACOSGPU_HYBRID_MODELS";
const REFERENCE: &str = "TACOSGPU_HYBRID_REFERENCE";
const FILES: &str = "TACOSGPU_HYBRID_FILES";
const ALL: &str = "2b,4b,9b,27b";
const TOKENS: &str = "TACOSGPU_HYBRID_TOKENS";
const FEW: &str = "8";
const PARTED: &str = "TACOSGPU_HYBRID_PARTED";
const ALONE: &str = "TACOSGPU_HYBRID_ALONE";
const ALONE_BY_DEFAULT: &str = "2b";
const PROGRAM: &str = "TACOSGPU_HYBRID_PROGRAM";
/// The context of the plans that `pinned_directories` asks for.
const SMALL: &str = "512";
/// A group of the int8 rule that divides no pinned model, and what the program says.
const ODD: [&str; 4] = ["--activation", "int8", "--activation-group", "3"];
const NO_GROUP: &str = "tacosgpu: the activation group does not divide the model\n";

fn place(name: &str) -> PathBuf {
    std::env::var_os(name).unwrap_or_else(|| panic!("set {name}")).into()
}

fn chosen(name: &str, otherwise: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| otherwise.to_owned())
}

/// The fields of the only line of a kind, the kind apart.
fn line<'a>(record: &'a str, kind: &str) -> Vec<&'a str> {
    let mut lines = record.lines().filter(|line| line.split('\t').next() == Some(kind));
    let found = lines.next().unwrap_or_else(|| panic!("no line {kind}"));
    assert!(lines.next().is_none(), "two lines {kind}");
    found.split('\t').skip(1).collect()
}

struct Gave {
    code: Option<i32>,
    out: String,
    log: String,
    seconds: f64,
}

fn run(model: &Path, options: &[&str], input: &str) -> Gave {
    let started = Instant::now();
    let mut child = Command::new(chosen(PROGRAM, env!("CARGO_BIN_EXE_tacosgpu")))
        .arg("--model")
        .arg(model)
        .args(options)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    let _ = child.stdin.take().expect("an input").write_all(input.as_bytes());
    let output = child.wait_with_output().expect("the program ends");
    Gave {
        code: output.status.code(),
        out: String::from_utf8(output.stdout).expect("a text"),
        log: String::from_utf8(output.stderr).expect("a diagnostic"),
        seconds: started.elapsed().as_secs_f64(),
    }
}

/// The tokens that a diagnostic traces, and the line of its stop.
fn traced(log: &str) -> (Vec<u32>, &str) {
    let tokens = log.lines().filter_map(|line| line.strip_prefix("token ")?.parse().ok()).collect();
    (tokens, log.lines().find(|line| line.starts_with("stop ")).unwrap_or("no stop"))
}

#[ignore = "needs TACOSGPU_HYBRID_MODELS and TACOSGPU_HYBRID_REFERENCE"]
#[test]
fn pinned_files() {
    let (models, references) = (place(MODELS), place(REFERENCE));
    let asked: usize = chosen(TOKENS, FEW).parse().expect("a count of tokens");
    let (parted, alone) = (chosen(PARTED, ""), chosen(ALONE, ALONE_BY_DEFAULT));
    let contexts = setting("context").expect("the setting of the context").offered;
    let mut held = 0;
    for name in chosen(FILES, ALL).split(',') {
        let path = references.join(format!("reference-{name}.tsv"));
        let record = fs::read_to_string(&path).unwrap_or_else(|_| panic!("{}", path.display()));
        let file = line(&record, "file");
        let entry = ADMITTED.iter().find(|entry| entry.name == file[0]);
        let entry = entry.unwrap_or_else(|| panic!("{name}: {} is not admitted", file[0]));
        assert_eq!((entry.size.to_string().as_str(), entry.digest), (file[1], file[2]), "{name}");
        let model = models.join(entry.name);
        if !model.is_file() {
            println!("pinned\t{name}\tignored: {} is absent", model.display());
            continue;
        }
        // The plan of each offered context, from the directory alone.
        for context in contexts {
            let plan = run(&model, &["--context", &context.to_string(), "--memory-plan"], "");
            assert_eq!(plan.code, Some(0), "{name} at {context}: {}", plan.log);
            let bytes = plan.out.split("\"required_bytes\":").nth(1).expect("the bytes of a plan");
            let bytes: u64 = bytes.split(',').next().unwrap().parse().unwrap();
            assert!(bytes > entry.size, "{name}: a plan holds the file");
            println!("plan\t{name}\tcontext {context}\t{bytes} bytes\t{:.2}s", plan.seconds);
        }
        // The tokens of the reference, its text, and why it stops.
        let (prompt, wanted) = (line(&record, "prompt")[0], line(&record, "tokens")[0]);
        let mut wanted: Vec<u32> = wanted.split(',').map(|token| token.parse().unwrap()).collect();
        let ended = line(&record, "ended")[0];
        if ended == "eos" {
            wanted.pop().expect("the end of text that the reference chose");
        }
        let whole = asked > wanted.len() || (asked == wanted.len() && ended == "limit");
        wanted.truncate(asked);
        let step = parted.split(',').find_map(|one| one.strip_prefix(name)?.strip_prefix(':'));
        let step: Option<usize> = step.map(|step| step.parse().expect("a step"));
        let compared = step.map_or(wanted.len(), |step| step.min(wanted.len()));
        let context = (prompt.split(',').count() + asked).to_string();
        let quota = asked.to_string();
        let options =
            ["--context", &context, "--max-new-tokens", &quota, "--prompt-ids", "--trace-ids"];
        let found = run(&model, &[&options[..], &["--trace-settings"]].concat(), prompt);
        assert_eq!(found.code, Some(0), "{name}: {}", found.log);
        let (tokens, stop) = traced(&found.log);
        let same = tokens.iter().zip(&wanted).take_while(|(found, wanted)| found == wanted).count();
        println!(
            "pinned\t{name}\t{} tokens asked\tsame {same} of {compared} compared\t{stop}\t{:.1}s",
            asked, found.seconds
        );
        assert!(
            same >= compared,
            "{name}: step {same} gives {:?}, not {:?}",
            tokens.get(same),
            wanted.get(same)
        );
        if compared == wanted.len() {
            assert_eq!(tokens.len(), wanted.len(), "{name}");
            let reason = if whole && ended == "eos" { "stop Eos" } else { "stop Limit" };
            assert_eq!(stop, reason, "{name}");
            match fs::read_to_string(references.join(format!("content-{name}.txt"))) {
                Ok(text) if whole => assert_eq!(found.out, text, "{name}: the text"),
                Ok(text) => assert!(text.starts_with(&found.out), "{name}: {:?}", found.out),
                Err(_) => println!("pinned\t{name}\tno text of the reference: not compared"),
            }
        }
        assert!(!found.out.is_empty(), "{name}");
        for line in found.log.lines().filter(|line| line.starts_with("setting ")) {
            println!("pinned\t{name}\t{line}");
        }
        // One thread gives the same words.
        if alone.split(',').any(|one| one == name) {
            let single = run(&model, &[&options[..], &["--threads", "1"]].concat(), prompt);
            assert_eq!(single.code, Some(0), "{name}: {}", single.log);
            assert_eq!(single.out, found.out, "{name}: the text on one thread");
            assert_eq!(traced(&single.log), (tokens, stop), "{name}: the tokens on one thread");
            println!("pinned\t{name}\tone thread\tsame words\t{:.1}s", single.seconds);
        }
        held += 1;
    }
    println!("pinned\tfiles held {held}");
    assert!(held > 0, "no pinned file under {}", models.display());
}

/// A file that counts the bytes that are asked of it and given.
struct Counted {
    file: fs::File,
    read: u64,
}

impl Read for Counted {
    fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
        let given = self.file.read(bytes)?;
        self.read += given as u64;
        Ok(given)
    }
}

/// Scenarios l16 and l17 of features/cli.feature, on the pinned files: a plan reads
/// the directory of a file to its last byte and no byte of a tensor, a budget that
/// cannot hold the file is refused with its bound, and so is a group of the int8 rule
/// that does not divide the model.
#[ignore = "needs TACOSGPU_HYBRID_MODELS"]
#[test]
fn pinned_directories() {
    let (models, limits) = (place(MODELS), GgufLimits::default());
    let mut held = 0;
    for entry in &ADMITTED {
        let model = models.join(entry.name);
        if !model.is_file() {
            println!("directory\t{}\tignored: the file is absent", entry.name);
            continue;
        }
        let mut counted = Counted { file: fs::File::open(&model).unwrap(), read: 0 };
        let prefix = read_directory(&mut counted, entry).unwrap();
        let mut index = vec![0; index_len(&prefix).unwrap()];
        let first = Gguf::parse_directory(&prefix, &limits, &mut index).unwrap().data_offset();
        assert_eq!((counted.read, first as u64), (entry.directory, entry.directory));
        assert_eq!(counted.file.stream_position().unwrap(), entry.directory);
        assert!(entry.directory < entry.size);
        // The bytes read hold no tensor: read as a whole file, they miss its data.
        let whole = Gguf::parse(&prefix, &limits, &mut index).err();
        assert_eq!(whole, Some(GgufError::DataOutOfBounds), "{}", entry.name);

        let plan = ["--context", SMALL, "--memory-plan"];
        let counted_plan = run(&model, &plan, "");
        assert_eq!(counted_plan.code, Some(0), "{}: {}", entry.name, counted_plan.log);
        let short = run(&model, &[&plan[..], &["--memory-budget-bytes", "1"]].concat(), "");
        let bound =
            format!("tacosgpu: InsufficientMemory {{ required: {}, budget: 1 }}\n", entry.size + 1);
        assert_eq!((short.code, short.out.as_str(), short.log), (Some(1), "", bound));
        let odd = run(&model, &[&plan[..], &ODD[..]].concat(), "");
        assert_eq!((odd.code, odd.out.as_str(), odd.log.as_str()), (Some(1), "", NO_GROUP));
        println!(
            "directory\t{}\t{} bytes read of {}\tplan {:.2}s\trefusal {:.2}s",
            entry.name, counted.read, entry.size, counted_plan.seconds, short.seconds
        );
        held += 1;
    }
    assert!(held > 0, "no pinned file in {}", models.display());
}
