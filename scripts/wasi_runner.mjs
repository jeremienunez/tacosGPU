// Run a wasm32-wasip1 program, such as a Rust test binary, with Node's WASI.
// Cargo calls it through CARGO_TARGET_WASM32_WASIP1_RUNNER (see docs/DEVELOPMENT.md),
// with --no-incremental-marking: without it Node 22 stops with SIGSEGV on a program
// that holds more than about 32 MB.
// The program gets its arguments and nothing else: no directory, no environment.
import { readFile } from 'node:fs/promises';
import process from 'node:process';
import { WASI } from 'node:wasi';

const [file, ...args] = process.argv.slice(2);
if (!file) {
  console.error('usage: node scripts/wasi_runner.mjs <file.wasm> [arguments...]');
  process.exit(2);
}
const wasi = new WASI({ version: 'preview1', args: [file, ...args], env: {}, returnOnExit: true });
const module = await WebAssembly.compile(await readFile(file));
const instance = await WebAssembly.instantiate(module, { wasi_snapshot_preview1: wasi.wasiImport });
// A Rust panic aborts on this target: start() then throws and Node exits with a failure.
process.exitCode = wasi.start(instance);
