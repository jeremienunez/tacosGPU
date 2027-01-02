//! The text of the help: what the command prints for `--help`, and after a refusal.
pub const USAGE: &str = concat!(
    "\
Usage: tacosgpu --model PATH [--context N] [--max-new-tokens K] [--chat [--system-file PATH | --turns] [--think]] [--prompt-ids] [--ignore-end-of-text] [--activation RULE [--activation-group G]] [--kv-format FORMAT] [--trace-ids] [--trace-settings] [--backend cpu|gpu] [--threads T] [--memory-budget-bytes B] [--set NAME=VALUE]...
       tacosgpu --model PATH [--context N] --memory-plan [--kv-format FORMAT] [--backend cpu|gpu] [--threads T] [--memory-budget-bytes B] [--trace-settings] [--set NAME=VALUE]...
Read one UTF-8 prompt from stdin to EOF and write what the model adds to it.
PATH is an admitted file, held to its size and its SHA-256:
  Bonsai-1.7B-Q1_0.gguf
  Ternary-Bonsai-2-2B-PTQ1_0.gguf
  Ternary-Bonsai-2-4B-PTQ1_0.gguf
  Ternary-Bonsai-2-9B-PTQ1_0.gguf
  Ternary-Bonsai-2.5-27B-PTQ1_0.gguf
--context N is the room of the prompt and the output: 1 to the context length that the file declares. Without it, that whole length.
--max-new-tokens K is the output quota (0 or more). Without it, to the end of the text or of the context.
--chat formats one user message and an optional system message.
--turns reads a whole chat instead, one message a line: system, user, assistant, or thinking before its assistant line, then a tab and the text, where \\n, \\t, \\r and \\\\ stand for a line end, a tab, a carriage return and a backslash.
--think has the model think before it answers the chat; --set think=off has it not. Without either, its chat template decides. The 1.7B has no thinking. What the model thinks goes to stderr, and its answer to stdout.
--prompt-ids reads the prompt as token IDs, separated by white space or commas.
--ignore-end-of-text goes on after an end-of-text token, which is then given as any other. Hybrid files only.
--activation selects what a rotated table of a hybrid file receives: float or int8.
--activation-group is the group of the rule int8.
--kv-format is how the keys and values of the text are kept: f32, exact; f16, in half the room; h4 or h2, in pages of 4 or of 2 bits once 128 tokens are seen, on the processor and, for a hybrid file, on the graphics card. h4 is the comfortable one, judged on one text with the 9B (98.29 % of the same words as f32). h2 is the aggressive one, whose quality without matrices has not been judged.
The defaults of this command line, for what a model file does not say:
",
    include_str!("../default.settings"),
    "\
--backend selects what computes the tokens: cpu, the processor, or gpu, a graphics card. A program built without a graphics card refuses gpu.
--threads selects the CPU threads including the caller.
  1.7B file: 1..=4, 1 uses the scalar reference. Without it, up to 4 threads on supported ARM64 hosts, otherwise the scalar reference.
  Hybrid file: 1 to the threads of the machine, every count gives the same output. Without it, all of them.
--memory-budget-bytes checks a buffer budget before reading the model weights.
--memory-plan prints the plan as JSON without reading weights or stdin.
--trace-ids reports generated token IDs on stderr before the stop reason.
--trace-settings reports each setting on stderr: its name, where its value comes from, its value.
--set NAME=VALUE gives any setting by its name, without the dashes: what its option takes, on or off for a switch.
  A setting is given once, by its option or by --set."
);
