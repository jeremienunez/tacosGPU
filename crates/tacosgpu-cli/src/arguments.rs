//! Read the options into a request for settings. Nothing is opened here: the
//! table of the settings of the engine says what each option takes.
use std::ffi::{OsStr, OsString};
use std::path::Path;
use tacosgpu_core::{setting, Request, SettingKind, SettingRefusal};

pub const USAGE: &str = "\
Usage: tacosgpu --model PATH --context N --max-new-tokens K [--chat [--system-file PATH]] [--prompt-ids] [--ignore-end-of-text] [--activation RULE [--activation-group G]] [--trace-ids] [--trace-settings] [--threads T] [--memory-budget-bytes B]
       tacosgpu --model PATH --context N --memory-plan [--threads T] [--memory-budget-bytes B] [--trace-settings]
Read one UTF-8 prompt from stdin to EOF and write what the model adds to it.
PATH is an admitted file, held to its size and its SHA-256:
  Bonsai-1.7B-Q1_0.gguf
  Ternary-Bonsai-2-2B-PTQ1_0.gguf
  Ternary-Bonsai-2-4B-PTQ1_0.gguf
  Ternary-Bonsai-2-9B-PTQ1_0.gguf
  Ternary-Bonsai-2.5-27B-PTQ1_0.gguf
N is the prompt and output capacity: 1..=2048 for the 1.7B file, 1 to the trained context for a hybrid file.
K is the output quota (0 or more).
--chat formats one user message and an optional system message. 1.7B file only: the template of the hybrid files is not proven yet.
--prompt-ids reads the prompt as token IDs, separated by white space or commas.
--ignore-end-of-text goes on after an end-of-text token, which is then given as any other. Hybrid files only.
--activation selects what a rotated table of a hybrid file receives: float (default) or int8.
--activation-group is the group of the rule int8 (default 32).
--threads selects the CPU threads including the caller.
  1.7B file: 1..=4, 1 uses the scalar reference. Without it, up to 4 threads on supported ARM64 hosts, otherwise the scalar reference.
  Hybrid file: 1 to the threads of the machine, every count gives the same output. Without it, up to 4.
--memory-budget-bytes checks a buffer budget before reading the model weights.
--memory-plan prints the plan as JSON without reading weights or stdin.
--trace-ids reports generated token IDs on stderr before the stop reason.
--trace-settings reports each setting on stderr: its name, where its value comes from, its value.";

/// What stands for a value that is not UTF-8: a path keeps its bytes beside
/// the request, and nothing else takes it.
const OPAQUE: &str = "?";

/// The options of one command: the request, and each path as it was given.
pub struct Asked<'a> {
    pub request: Request<'a>,
    paths: Vec<(&'static str, &'a OsStr)>,
}

impl Asked<'_> {
    /// The path given for a setting that takes one.
    pub fn path(&self, name: &str) -> Option<&Path> {
        self.paths.iter().find(|(given, _)| *given == name).map(|(_, path)| Path::new(path))
    }
}

/// Each option, in the order given. A standalone help flag has no request.
pub fn parse(args: &[OsString]) -> Result<Option<Asked<'_>>, SettingRefusal> {
    if let [only] = args {
        if matches!(only.to_str(), Some("--help" | "-h")) {
            return Ok(None);
        }
    }
    let mut asked = Asked { request: Request::new(), paths: Vec::new() };
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        let name = flag.to_str().and_then(|flag| flag.strip_prefix("--"));
        let found = name.and_then(setting).ok_or(SettingRefusal::Unknown)?;
        match found.kind {
            SettingKind::Switch => asked.request.give(found.name, None)?,
            SettingKind::Text => {
                let path = rest
                    .next()
                    .filter(|path| !path.is_empty() && !path.as_encoded_bytes().starts_with(b"-"));
                let written = path.map(|path| path.to_str().unwrap_or(OPAQUE));
                asked.request.give(found.name, written)?;
                asked.paths.extend(path.map(|path| (found.name, path.as_os_str())));
            }
            SettingKind::Count | SettingKind::Choice(_) => {
                let written = rest.next().map(|value| value.to_str().unwrap_or(OPAQUE));
                asked.request.give(found.name, written)?;
            }
        }
    }
    Ok(Some(asked))
}
