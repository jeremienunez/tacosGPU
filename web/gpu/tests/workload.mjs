// Fixed public workloads only. Hashes cover space-separated native output IDs.
import { readFileSync } from "node:fs";

export function workload(length = "15") {
  if (length === "128" || length === "384") {
    // At 384 positions the fixture ends inside a number on purpose.
    const prompt = Array.from({ length: 120 }, (_, i) => 2 * (i + 1)).join(", ").slice(0,Number(length));
    // Verified for this exact string and tokenizer. Each ASCII digit is
    // separate and each space before a digit (or at the end) is ID 220.
    const input = [...prompt].map(c => c === " " ? 220 : c === "," ? 11 : 15 + Number(c));
    return {
      prompt, input, suffix: "-" + length,
      digest: length === "384" ? "783bd63e80a6058809cbc7015e85703efd92c9c297ae907decc825ab30b2b831" :
        "6479eba993626ad96bab60f4d2217808a30d34fa4fc00af5c47309296c72bbde",
    };
  }
  if (length !== "15") throw new Error("INPUT_TOKENS must be 15, 128 or 384");
  const dir = new URL("../../../fixtures/bonsai-1.7b/", import.meta.url);
  const { prompts } = JSON.parse(readFileSync(new URL("prompts.json", dir)));
  const prompt = prompts.find(p => p.name === "even-numbers").text;
  const input = readFileSync(new URL("reference_outputs.tsv", dir), "utf8")
    .split("\n")
    .find(x => x.startsWith("tokens\teven-numbers\t"))
    .split("\t")[4]
    .split(" ")
    .map(Number);
  return {
    prompt, input, suffix: "",
    digest: "d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4",
  };
}
