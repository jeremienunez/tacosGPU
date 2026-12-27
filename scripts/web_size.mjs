// Report transferred bytes for each path. Compress each served file separately.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { brotliCompressSync, gzipSync } from "node:zlib";

const dir = resolve(process.argv[2] ?? "artifacts/web");
for (const backend of ["scalar", "simd"]) {
  const total = { backend, raw: 0, gzip: 0, brotli: 0 };
  for (const file of ["index.mjs", "worker.mjs", backend + ".wasm"]) {
    const bytes = readFileSync(dir + "/" + file);
    total.raw += bytes.length;
    total.gzip += gzipSync(bytes, { level: 9 }).length;
    total.brotli += brotliCompressSync(bytes).length;
  }
  console.log(JSON.stringify(total));
}
