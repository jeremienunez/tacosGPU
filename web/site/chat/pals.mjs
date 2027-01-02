// The two signs with eyes of the README, at work while the model is: n is a one, u is a zero.
// turn.css gives them their colours and their moves.
const LEG = 19.2;
const SIGNS = {
  n: { body: `M${-LEG} 25V1.5a${LEG} ${LEG} 0 0 1 ${2 * LEG} 0V25`, look: -1 },
  u: { body: `M${-LEG} -25V-1.5a${LEG} ${LEG} 0 0 0 ${2 * LEG} 0V-25`, look: 1 },
};

const eyes = (y) => [-LEG, LEG].map((x) =>
  `<circle class="eye" cx="${x}" cy="${y}" r="5.9"/><circle class="pupil" cx="${x}" cy="${y}" r="2.9"/>`).join("");

// `names` is the signs side by side, such as "nu".
export const pals = (names) => [...names].map((name) =>
  `<svg class="pal ${name}" viewBox="-27 -25 54 50"><path d="${SIGNS[name].body}"/>${eyes(SIGNS[name].look)}</svg>`).join("");
