// Three rings around the console: decode speed, context, memory. The geometry
// comes from the resolved layout (tokens/layout.css), never from numbers here.
const RINGS = 3;
// Room left between the inner ring and the paper, as a share of one ring.
const GAP = 0.2;

const arch = (x, r, width, height) =>
  `M${x} ${height}V${x + r}A${r} ${r} 0 0 1 ${x + r} ${x}H${width - x - r}A${r} ${r} 0 0 1 ${width - x} ${x + r}V${height}`;

export function geometry({ width, height, room, rise }) {
  const step = room / (RINGS + GAP);
  return Array.from({ length: RINGS }, (_, k) => {
    const x = step / 2 + k * step;
    const r = Math.max(0, Math.min(rise + room - x, width / 2 - x, height - x));
    return arch(x, r, width, height);
  });
}

// What is left between the inner ring and the paper: its middle line and width.
export function edge({ width, height, room, rise, ring }) {
  const inner = (room * (RINGS - 1 / 2)) / (RINGS + GAP) + ring / 2;
  const [x, r] = [(room + inner) / 2, rise + (room - inner) / 2];
  return { width: room - inner, d: arch(x, r, width, height) };
}

export class Rings {
  constructor(parent, arch, sheet) {
    Object.assign(this, { parent, arch, sheet, shares: [0, 0, 0] });
    const pair = (_, k) => `<path class="r0"/><path class="r${k + 1}" pathLength="1"/>`;
    parent.innerHTML = `<svg aria-hidden="true">${Array.from({ length: RINGS }, pair).join("")}<path class="edge"/></svg>`;
    new ResizeObserver(() => this.fit()).observe(parent);
    this.fit();
  }

  fit() {
    const { width, height } = this.parent.getBoundingClientRect();
    if (!width || !height) return;
    const room = parseFloat(getComputedStyle(this.arch).paddingLeft);
    const rise = parseFloat(getComputedStyle(this.sheet).borderTopLeftRadius);
    this.parent.firstChild.setAttribute("viewBox", `0 0 ${width} ${height}`);
    geometry({ width, height, room, rise }).forEach((d, k) => {
      for (const path of this.pair(k)) path.setAttribute("d", d);
    });
    const ring = parseFloat(getComputedStyle(this.parent.querySelector(".r1")).strokeWidth);
    const last = edge({ width, height, room, rise, ring });
    this.parent.querySelector(".edge").setAttribute("d", last.d);
    this.parent.querySelector(".edge").setAttribute("stroke-width", last.width);
    this.set(this.shares);
  }

  pair(k) {
    const paths = this.parent.querySelectorAll("path");
    return [paths[2 * k], paths[2 * k + 1]];
  }

  // Shares from 0 to 1. null: this device has no such limit, the ring stays empty.
  set(shares) {
    this.shares = shares;
    shares.forEach((share, k) => {
      const [, value] = this.pair(k);
      value.setAttribute("stroke-dasharray", `${Math.min(share ?? 0, 1)} 2`);
      value.setAttribute("visibility", share ? "visible" : "hidden");
    });
  }
}
