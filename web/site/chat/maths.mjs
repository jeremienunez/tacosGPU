// The little LaTeX that the model writes in an answer: a formula on one line becomes plain
// signs. One that holds a command unknown here stays as typed, whole.
const SIGNS = {
  times: "×", cdot: "·", div: "÷", pm: "±", approx: "≈", ne: "≠", neq: "≠", le: "≤", leq: "≤", ge: "≥", geq: "≥",
  to: "→", rightarrow: "→", Rightarrow: "⇒", infty: "∞", pi: "π", Delta: "Δ", ldots: "…", dots: "…",
  quad: " ", left: "", right: "",
};

// $…$, $$…$$, \(…\) and \[…\]. A dollar opens or closes only against the formula and away from a
// word: $5 and $6 are prices, and $HOME/$USER is code.
const FORMULA = /(?<![\w$\\])(\$\$?)(?=[^\s$])(.+?)(?<=[^\s\\])\1(?![\w$])|\\\((.+?)\\\)|\\\[(.+?)\\\]/g;

// What holds several terms keeps them together once its bar or its root is gone.
const held = (part) => (/^[\w.,]*$/.test(part.trim()) ? part.trim() : `(${part.trim()})`);

function signs(formula) {
  const said = formula
    .replace(/\\(?:text|textbf|mathrm|mathbf|boxed)\{([^{}]*)\}/g, "$1")
    .replace(/\\sqrt\{([^{}]*)\}/g, (_, part) => `√${held(part)}`)
    .replace(/\\[dt]?frac\{([^{}]*)\}\{([^{}]*)\}/g, (_, over, under) => `${held(over)}/${held(under)}`)
    .replace(/\\([A-Za-z]+)/g, (typed, name) => SIGNS[name] ?? typed)
    .replace(/\\[,;: ]/g, " ")
    .replace(/\\([%$&#_])/g, "$1");
  return said.includes("\\") ? null : said.trim();
}

export const plain = (text) => text.replace(FORMULA, (typed, _mark, ...formulas) =>
  signs(formulas.slice(0, 3).find((one) => one !== undefined)) ?? typed);
