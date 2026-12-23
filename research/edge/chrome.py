"""Run the same Rust microbench in desktop Chrome, with no external web assets."""
from base64 import b64encode
from pathlib import Path
import json
import re
import subprocess
import sys
import tempfile

js = """
const bytes = Uint8Array.from(atob('WASM_BYTES'), v => v.charCodeAt(0));
const wasm = new WebAssembly.Instance(new WebAssembly.Module(bytes), {}).exports;
const shapes = [[16,2048],[1024,2048],[2048,2048],[6144,2048],[2048,6144],[151669,2048]];
let result = [];
for (const [i, [rows,k]] of shapes.entries()) {
  const err = wasm.prepare(i);
  const n = Math.max(1, Math.floor(8388608 / (rows*k)));
  for (let r = 0; r < 15; ++r) {
    let us = [];
    for (let j = 0; j < 6; ++j) {
      const mode = (j+r) % 6;
      const start = performance.now();
      if (!Number.isFinite(wasm.batch(mode, n))) throw Error('nonfinite');
      us[mode] = (performance.now()-start)*1000/n;
    }
    if (r >= 3) result.push([rows,k,r-3,err,us]);
  }
}
document.body.textContent = JSON.stringify(result);
"""
binary = Path(sys.argv[1]).read_bytes()
with tempfile.TemporaryDirectory() as td:
    path = Path(td) / "bench.html"
    script = js.replace("WASM_BYTES", b64encode(binary).decode())
    path.write_text("<body><script>try {" + script +
                    "} catch (e) { document.body.textContent=String(e); }</script>")
    dom = subprocess.check_output([
        "google-chrome", "--headless", "--disable-gpu", "--no-first-run",
        "--user-data-dir=" + td + "/profile", "--dump-dom", path.as_uri(),
    ], text=True, timeout=300)
    body = re.search(r"<body>(.*?)</body>", dom, re.S).group(1)
    if not body.startswith("[["):
        raise ValueError(body[:120])
    result = json.loads(body)
    assert len(result) == 72
    for rows, k, r, error, us in result:
        assert len(us) == 6 and min(us) > 0
        print("SAMPLE", rows, k, r, error, us)
