// What goes online, under Node: the built folder, the workflow that sends it and
// the script that asks GitHub whether Pages is on.
import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { chmod, mkdtemp, open, readdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";

const root = new URL("../..", import.meta.url).pathname;
const site = resolve(process.env.TACOSGPU_SITE ?? join(root, "artifacts/site"));
const run = promisify(execFile);

test("W30 · the folder holds the page and no model", async () => {
  let total = 0;
  for (const entry of await readdir(site, { recursive: true, withFileTypes: true })) {
    if (!entry.isFile()) continue;
    const path = join(entry.parentPath, entry.name);
    const file = await open(path);
    const { buffer } = await file.read(Buffer.alloc(4), 0, 4, 0);
    await file.close();
    assert.notEqual(buffer.toString("latin1"), "GGUF", path);
    total += (await stat(path)).size;
  }
  // The smallest model weighs 237 MiB. The page has to stay far from it.
  assert.ok(total > 0 && total < 2 * 1048576, `${total} bytes`);
  const { files } = await import(pathToFileURL(`${site}/files.mjs`));
  for (const { address } of Object.values(files)) assert.equal(new URL(address).host, "huggingface.co");
});

// GitHub Pages names the type of a file from its extension. Without one, the
// browser saves the file instead of showing it.
test("W33 · the licences open as text", async () => {
  const html = await readFile(join(site, "index.html"), "utf8");
  for (const [name, link] of [["LICENSE", "MIT License"], ["THIRD_PARTY_NOTICES", "Notices"]]) {
    const [, address] = html.match(new RegExp(`href="([^"]+)">${link}<`));
    assert.equal(address, `${name}.txt`);
    assert.equal(await readFile(join(site, address), "utf8"), await readFile(join(root, name), "utf8"));
  }
});

// GitHub Pages makes the address from the owner and the name of the repository.
test("W34 · the README opens the page online", async () => {
  const text = await readFile(join(root, "README.md"), "utf8");
  const [, owner, name] = text.match(/git clone https:\/\/github\.com\/([\w-]+)\/([\w-]+)\.git/);
  const before = text.slice(0, text.indexOf("```sh"));
  const link = before.indexOf(`(https://${owner}.github.io/${name}/)`);
  assert.ok(link > 0, "no link to the page before the first command");
  // The weight said there is the one of the file that the page downloads first.
  const { files } = await import(pathToFileURL(`${site}/files.mjs`));
  const said = before.slice(link, before.indexOf("\n\n", link));
  assert.match(said, new RegExp(`${(files["1.7b"].bytes / 1048576).toFixed(1)} MiB`));
  assert.match(said, /Hugging Face/);
  assert.match(said, /stay on your device/);
});

// The engine of the page is tacosgpu-web and the crates of the workspace that it takes, with the
// versions that Cargo names. The tests also read the files that the command line admits.
test("W106 · a change of the engine builds the page again", async () => {
  const crates = ["tacosgpu-web"];
  for (const crate of crates) {
    const manifest = await readFile(join(root, `crates/${crate}/Cargo.toml`), "utf8");
    for (const [, next] of manifest.matchAll(/path = "\.\.\/([\w-]+)"/g)) if (!crates.includes(next)) crates.push(next);
  }
  const built = [...crates.map((crate) => `crates/${crate}/src/lib.rs`), "Cargo.toml", "Cargo.lock", "crates/tacosgpu-cli/src/admitted.rs",
    "ci/home-page.sh"];
  for (const [name, event] of [["site", "push"], ["site", "pull_request"], ["pages", "push"]]) {
    const workflow = await readFile(join(root, `.github/workflows/${name}.yml`), "utf8");
    const [, list] = workflow.match(new RegExp(`^  ${event}:\n(?:    .+\n)*?    paths:\n((?:      - .+\n)+)`, "m"));
    const paths = list.trim().split("\n").map((line) => line.replace(/^ *- /, ""));
    const starts = (file) => paths.some((path) => (path.endsWith("/**") ? file.startsWith(path.slice(0, -2)) : file === path));
    assert.deepEqual(built.filter((file) => !starts(file)), [], `${name}.yml, ${event}`);
  }
});

test("W30 · only main puts the tested folder online", async () => {
  const text = await readFile(join(root, ".github/workflows/pages.yml"), "utf8");
  const [head, jobs] = text.split(/^jobs:\n/m);
  const [build, deploy] = jobs.split(/^  deploy:\n/m);
  assert.match(head, /push:\n    branches: \[main\]/);
  assert.match(head, /\npermissions:\n  contents: read\n/);
  // Built, tested, then handed over. No step fetches the model.
  const script = await readFile(join(root, "ci/home-page.sh"), "utf8");
  for (const [said, steps] of [[build, ["ci/home-page.sh", "actions/upload-pages-artifact@"]],
    [script, ["scripts/build_web.sh", "npm run build --prefix web/site", "npm test --prefix web/site"]]]) {
    const places = steps.map((step) => said.indexOf(step));
    assert.ok(places.every((place, n) => place > (places[n - 1] ?? 0)), `${steps}: ${places}`);
  }
  assert.match(build, /path: artifacts\/site\n/);
  assert.doesNotMatch(jobs + script, /gguf|huggingface|fetch_pinned_model/i);
  assert.match(deploy, /needs: build\n/);
  assert.match(deploy, /if: github\.ref == 'refs\/heads\/main' && needs\.build\.outputs\.ready == 'true'\n/);
  // The right to write is the one of the last job alone.
  assert.doesNotMatch(head + build, /: write/);
  assert.deepEqual(deploy.match(/[\w-]+: write/g), ["pages: write", "id-token: write"]);
});

test("W30 · Pages off is said, not failed", async (t) => {
  const folder = await mkdtemp(join(tmpdir(), "pages-"));
  t.after(() => rm(folder, { recursive: true }));
  const ask = async (answer) => {
    await writeFile(join(folder, "gh"), `#!/bin/sh\n${answer}\n`);
    await chmod(join(folder, "gh"), 0o755);
    const env = { ...process.env, PATH: `${folder}:${process.env.PATH}`, GITHUB_REPOSITORY: "someone/page" };
    return run("sh", [join(root, "scripts/pages_ready.sh")], { env });
  };
  const on = await ask('[ "$2" = repos/someone/page/pages ] && echo workflow');
  assert.deepEqual([on.stdout, on.stderr], ["ready=true\n", ""]);
  for (const off of ["echo legacy", "echo 'gh: Not Found (HTTP 404)' >&2; exit 1"]) {
    const { stdout, stderr } = await ask(off);
    assert.equal(stdout, "ready=false\n");
    assert.match(stderr, /^::notice::.*Settings, Pages.*GitHub Actions/);
  }
  // Anything else is a real failure, and keeps its message.
  await assert.rejects(ask("echo 'gh: Forbidden (HTTP 403)' >&2; exit 1"), /HTTP 403/);
});
