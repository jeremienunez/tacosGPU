"""operator_oracle.py reproduces the recorded fixture and refuses what contradicts it.

The oracle judges the Rust operators, so its own parts are tried here: its 32-bit
arithmetic on known cases, its exact checks on wrong values that they must refuse, and
its comparison with a fixture altered in one place. No Rust code is run.
"""
import math
import subprocess
from fractions import Fraction
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import operator_cases as cases  # noqa: E402
import operator_exact as exact  # noqa: E402
import operator_float32 as f32  # noqa: E402
import operator_mirror as mirror  # noqa: E402
import operator_oracle as oracle  # noqa: E402

FIXTURE = SCRIPTS.parent / "fixtures" / "operators" / "row_operators.tsv"
RECORDED = FIXTURE.read_text(encoding="utf-8")
# What the oracle measures on its values. docs/OPERATORS.md quotes these figures.
SUMMARY = ("137 lines. Largest distances: add 0.500, exp 0.500, exp values 272875, "
           "rms_norm 2.397, softmax 0.708, sqrt 0.500, sqrt values 261152, swiglu 2.210.")
E, ROOT_TWO = 0x402DF854, 0x3FB504F3


def word(value):
    return f32.bits(value)


def refuses(check, *arguments):
    """An exact check must stop the oracle on these values."""
    try:
        check(*arguments)
    except SystemExit as stop:
        return "operator oracle" in str(stop)
    return False


def refused_as(function, *arguments):
    try:
        function(*arguments)
    except mirror.Refused as refusal:
        return str(refusal)
    return None


def moved(values, index, words):
    """The same row with one value moved by a number of 32-bit words."""
    result = list(values)
    result[index] = f32.from_bits(word(result[index]) + words)
    return result


# 32-bit arithmetic: ties go to the even neighbour, overflow gives an infinity.
assert f32.to_f32(1 + 2**-24) == 1.0 and f32.to_f32(1 + 2**-24 + 2**-50) == 1 + 2**-23
assert f32.to_f32(1 + 3 * 2**-24) == 1 + 2**-22
assert f32.to_f32(3.5e38) == math.inf and f32.to_f32(-3.5e38) == -math.inf
largest = f32.from_bits(0x7F7FFFFF)
assert f32.to_f32(largest + 2.0**102) == largest and f32.to_f32(largest + 2.0**103) == math.inf
assert word(1.0) == 0x3F800000 and word(-0.0) == 0x80000000 and word(math.nan) == 0x7FC00000
assert f32.div(1.0, 0.0) == math.inf and f32.div(-1.0, 0.0) == -math.inf
assert f32.div(1.0, -0.0) == -math.inf and math.isnan(f32.div(0.0, 0.0))
assert f32.fingerprint([]) == 0xCBF29CE484222325
assert f32.fingerprint([1.0]) == ((0xCBF29CE484222325 ^ 0x3F800000) * 0x100000001B3) % 2**64
assert f32.fingerprint([1.0, 2.0]) != f32.fingerprint([2.0, 1.0])
# The Rust tests draw their wide rows the same way and pin the same four words.
drawn = f32.uniform(4, 0x9E3779B9, -4.0, 4.0)
assert [word(value) for value in drawn] == [0xBFBBCEE8, 0x40405CAA, 0xBE08CE20, 0xC07CF8B0]

# The second writing of the operators, on values known without it.
assert mirror.sqrt_f32(4.0) == 2.0 and word(mirror.sqrt_f32(2.0)) == ROOT_TWO
assert word(mirror.sqrt_f32(-0.0)) == 0x80000000 and math.isnan(mirror.sqrt_f32(-1.0))
assert mirror.exp_f32(0.0) == 1.0 and word(mirror.exp_f32(1.0)) == E
assert mirror.exp_f32(math.inf) == math.inf and mirror.exp_f32(-math.inf) == 0.0
assert mirror.softmax([1.0, 1.0]) == [0.5, 0.5] and mirror.add_rows([1.0], [2.0]) == [3.0]
assert mirror.swiglu([0.0], [5.0]) == [0.0]
for refusal, function, arguments in [
    ("InvalidLength", mirror.rms_norm, ([], [1.0], 0.0)),
    ("InvalidLength", mirror.rms_norm, ([1.0], [], 0.0)),
    ("InvalidLength", mirror.rms_norm, ([1.0, 2.0, 3.0], [1.0, 1.0], 0.0)),
    ("InvalidEpsilon", mirror.rms_norm, ([1.0], [1.0], -1e-6)),
    ("InvalidEpsilon", mirror.rms_norm, ([1.0], [1.0], math.inf)),
    ("InvalidEpsilon", mirror.rms_norm, ([1.0], [1.0], math.nan)),
    ("InvalidScale", mirror.rms_norm, ([1.0], [math.inf], 0.0)),
    ("NonFiniteInput", mirror.rms_norm, ([math.nan], [1.0], 0.0)),
    ("NonFiniteOutput", mirror.rms_norm, ([0.0, 0.0], [1.0, 1.0], 0.0)),
    ("NonFiniteOutput", mirror.rms_norm, ([1e30], [1.0], 1e-6)),
    ("NonFiniteOutput", mirror.rms_norm, ([1.5e19], [1.0], 2e38)),
    ("NonFiniteOutput", mirror.rms_norm, ([2.0, 0.0], [largest, 1.0], 0.0)),
    ("InvalidLength", mirror.swiglu, ([], [])),
    ("InvalidLength", mirror.swiglu, ([1.0], [1.0, 2.0])),
    ("NonFiniteInput", mirror.swiglu, ([math.inf], [1.0])),
    ("NonFiniteInput", mirror.swiglu, ([1.0], [math.nan])),
    ("NonFiniteOutput", mirror.swiglu, ([largest], [2.0])),
    ("InvalidLength", mirror.softmax, ([],)),
    ("NonFiniteInput", mirror.softmax, ([0.0, -math.inf],)),
    ("InvalidLength", mirror.add_rows, ([1.0], [])),
    ("NonFiniteInput", mirror.add_rows, ([1.0], [math.inf])),
    ("NonFiniteOutput", mirror.add_rows, ([largest], [largest])),
]:
    assert refused_as(function, *arguments) == refusal, (refusal, function.__name__, arguments)



def exp_otherwise(x, terms=mirror.TERMS, cut=False):
    """The exponential of the mirror with one choice changed: fewer terms, or k cut."""
    z = x * mirror.INVERSE_LN2
    k = int(z) if cut else int(z + (0.5 if z >= 0.0 else -0.5))
    r = (x - k * mirror.LN2_HIGH) - k * mirror.LN2_LOW
    total = 1.0
    for n in range(terms, 0, -1):
        total = 1.0 + r * total / n
    return f32.to_f32(math.ldexp(total, k))


def rms_norm_otherwise(values, epsilon, wide):
    """One row with a gain of 1, the squares or the mean kept in 64 bits."""
    if wide == "squares":
        level = f32.add(f32.to_f32(sum(x * x for x in values) / len(values)), epsilon)
    else:
        level = f32.to_f32(sum(f32.mul(x, x) for x in values) / len(values) + epsilon)
    scale = f32.div(1.0, mirror.sqrt_f32(level))
    return [f32.mul(x, scale) for x in values]


# Some values are in the cases because one choice of the definition decides their words.
pinned = [f32.from_bits(bits) for bits in cases.EXP_ROUNDING_OF_K + cases.EXP_TWELFTH_TERM]
assert len(pinned) == 9 and all(x in cases.EXP_VALUES for x in pinned)
in_range = [x for x in cases.EXP_VALUES if -104.0 <= x <= 89.0]
assert len(in_range) == 50
assert all(word(exp_otherwise(x)) == word(mirror.exp_f32(x)) for x in in_range)
for bits in cases.EXP_ROUNDING_OF_K:
    x = f32.from_bits(bits)
    assert word(exp_otherwise(x, cut=True)) != word(mirror.exp_f32(x)), hex(bits)
for bits in cases.EXP_TWELFTH_TERM:
    x = f32.from_bits(bits)
    assert word(exp_otherwise(x, terms=11)) != word(mirror.exp_f32(x)), hex(bits)
    assert word(exp_otherwise(x, terms=12)) == word(mirror.exp_f32(x)), hex(bits)
for index, name, wide in ((11, "squares_in_32_bits", "squares"),
                          (13, "mean_rounded_before_epsilon", "mean")):
    recorded_name, epsilon, gain, values = cases.RMS_NORM[index]
    assert recorded_name == name and gain == [1.0, 1.0] and epsilon > 0.0
    ours, theirs = mirror.rms_norm(values, gain, epsilon), rms_norm_otherwise(values, epsilon, wide)
    assert all(word(a) != word(b) for a, b in zip(ours, theirs)), (name, ours, theirs)
    assert rms_norm_otherwise([3.0, 4.0], 0.0, wide) == mirror.rms_norm([3.0, 4.0], gain, 0.0)

# The exact checks accept the right value and refuse a wrong one.
assert exact.check_sqrt(2.0, f32.from_bits(ROOT_TWO)) == 0.5
assert refuses(exact.check_sqrt, 2.0, f32.from_bits(ROOT_TWO + 1))
assert refuses(exact.check_sqrt, 2.0, f32.from_bits(ROOT_TWO - 1))
assert exact.check_exp(1.0, f32.from_bits(E)) < 0.5
# The other float around e is under one step away, the next ones are not.
assert 0.5 < exact.check_exp(1.0, f32.from_bits(E + 1)) < 1
assert refuses(exact.check_exp, 1.0, f32.from_bits(E - 1))
assert refuses(exact.check_exp, 1.0, f32.from_bits(E + 2))
assert refuses(exact.check_exp, 88.0, math.inf)
row, gain = [3.0, 4.0], [1.0, 1.0]
normalized = mirror.rms_norm(row, gain, 0.0)
assert exact.check_rms_norm(row, gain, 0.0, normalized) < 0.5
# The right value is 0.44 step over the exact one: 6 words under is inside, 6 over is not.
assert 5 < exact.check_rms_norm(row, gain, 0.0, moved(normalized, 1, -6)) < 6
assert refuses(exact.check_rms_norm, row, gain, 0.0, moved(normalized, 1, 6))
assert refuses(exact.check_rms_norm, row, gain, 0.0, moved(normalized, 1, -7))
activated = mirror.swiglu([1.0, -2.0], [3.0, 0.5])
assert exact.check_swiglu([1.0, -2.0], [3.0, 0.5], activated) < 2
assert refuses(exact.check_swiglu, [1.0, -2.0], [3.0, 0.5], moved(activated, 0, 6))
shares = mirror.softmax([0.0, 1.0, 2.0])
assert exact.check_softmax([0.0, 1.0, 2.0], shares) < 1
assert refuses(exact.check_softmax, [0.0, 1.0, 2.0], moved(shares, 2, 16))
assert exact.check_add([1.0], [2.0**-24], [1.0]) == 0.5
assert refuses(exact.check_add, [1.0], [2.0**-23], [1.0])

# Review of pull request 14. Where a product or a quotient falls under the smallest
# normal float, its digits are lost before the next product: the smallest value, with
# the largest float as gain or as the other value, gives zero, 16,777,215 steps under
# the exact result. The checks accept that loss, which the page states, and no more.
smallest = f32.from_bits(1)
exact_normalized = Fraction(smallest) * Fraction(largest) / exact.exact_sqrt(Fraction(smallest) ** 2 + 4)
exact_activated = Fraction(smallest) / (1 + exact.exact_exp(-Fraction(smallest))) * Fraction(largest)
assert mirror.rms_norm([smallest], [largest], 4.0) == [0.0]
assert mirror.swiglu([smallest], [largest]) == [0.0]
assert round(exact.steps(0.0, exact_normalized)) == round(exact.steps(0.0, exact_activated)) == 16_777_215
assert exact.check_rms_norm([smallest], [largest], 4.0, [0.0]) is None
assert exact.check_swiglu([smallest], [largest], [0.0]) is None
lost = f32.to_f32(float(exact_normalized))
for wrong in (-lost, f32.to_f32(3 * lost)):
    assert refuses(exact.check_rms_norm, [smallest], [largest], 4.0, [wrong]), wrong
    assert refuses(exact.check_swiglu, [smallest], [largest], [wrong]), wrong


# The six faults of that review: each was accepted by the exact checks.
def nan_at(function, bad):
    return lambda x: math.nan if x == bad else function(x)


# 1. A negative root for a positive value; a zero of the other sign.
assert refuses(exact.check_sqrt, 2.0, -f32.from_bits(ROOT_TWO))
assert refuses(exact.check_sqrt, 0.0, -0.0) and refuses(exact.check_sqrt, -0.0, 0.0)
# 2. A NaN where none is expected and any result for a value without one, through the
#    lines of single values; a NaN in a sweep, on a value that is not compared exactly.
assert refuses(oracle.single_lines, "sqrt", nan_at(mirror.sqrt_f32, 2.0), exact.check_sqrt, [1.0, 2.0], {})
assert refuses(oracle.single_lines, "exp", nan_at(mirror.exp_f32, 1.0), exact.check_exp, [0.0, 1.0], {})
for name, check, bad in (("exp", exact.check_exp, -math.inf), ("exp", exact.check_exp, math.inf),
                         ("exp", exact.check_exp, math.nan), ("sqrt", exact.check_sqrt, math.inf),
                         ("sqrt", exact.check_sqrt, -1.0), ("sqrt", exact.check_sqrt, math.nan)):
    assert refuses(oracle.single_lines, name, lambda x: 5.0, check, [bad], {}), (name, bad)
short = cases.Sweep(0x3F800000, 0x3F800028, 2)
assert "\t21\t" in oracle.sweep_line("sqrt", mirror.sqrt_f32, exact.check_sqrt, short, {})
fifth = nan_at(mirror.sqrt_f32, f32.from_bits(0x3F80000A))
assert refuses(oracle.sweep_line, "sqrt", fifth, exact.check_sqrt, short, {})
assert len(oracle.single_lines("sqrt", mirror.sqrt_f32, exact.check_sqrt, cases.SQRT_VALUES, {})) == 38
assert len(oracle.single_lines("exp", mirror.exp_f32, exact.check_exp, cases.EXP_VALUES, {})) == 59
# 3. RMS normalization: a result that must be zero, a zero of the other sign, a result
#    under the smallest normal float, a missing result.
row, gain = [0.0, 3.0, 4.0], [1.0, 1.0, 1.0]
normalized = mirror.rms_norm(row, gain, 0.0)
assert word(normalized[0]) == 0 and exact.check_rms_norm(row, gain, 0.0, normalized) < 6
for wrong in (5.0, smallest, -0.0):
    assert refuses(exact.check_rms_norm, row, gain, 0.0, [wrong] + normalized[1:]), wrong
assert refuses(exact.check_rms_norm, row, gain, 0.0, normalized[:2])
row, gain = [2.0 ** -100, 3.0], [2.0 ** -33, 1.0]
normalized = mirror.rms_norm(row, gain, 0.0)
assert 0.0 < normalized[0] < 2.0 ** -126 and exact.check_rms_norm(row, gain, 0.0, normalized) < 6
assert refuses(exact.check_rms_norm, row, gain, 0.0, [1.0] + normalized[1:])
assert refuses(exact.check_rms_norm, row, gain, 0.0, moved(normalized, 0, 7))
# 4. Gated activation: the same four.
gate, up = [0.0, 1.0], [5.0, 3.0]
activated = mirror.swiglu(gate, up)
assert word(activated[0]) == 0 and exact.check_swiglu(gate, up, activated) < 5
for wrong in (5.0, smallest, -0.0):
    assert refuses(exact.check_swiglu, gate, up, [wrong] + activated[1:]), wrong
assert refuses(exact.check_swiglu, gate, up, activated[:1])
gate, up = [2.0 ** -100], [2.0 ** -40]
activated = mirror.swiglu(gate, up)
assert 0.0 < activated[0] < 2.0 ** -126 and exact.check_swiglu(gate, up, activated) < 5
assert refuses(exact.check_swiglu, gate, up, [1.0])
assert refuses(exact.check_swiglu, gate, up, moved(activated, 0, 6))
# 5. Softmax: a missing probability, one outside 0 to 1, one that is not a number, and
#    probabilities that are each within their distance but do not add up to 1.
assert refuses(exact.check_softmax, [0.0, 1.0, 2.0], shares[:2])
assert refuses(exact.check_softmax, [0.0, -200.0], [1.0, -smallest])
assert refuses(exact.check_softmax, [0.0, -200.0], [1.0, -0.0])
assert refuses(exact.check_softmax, [0.0, -200.0], [f32.from_bits(0x3F800001), 0.0])
assert refuses(exact.check_softmax, [0.0, 1.0], [math.nan, 0.5])
assert refuses(exact.check_softmax, [0.0, 1.0], [math.inf, 0.5])
quarter_up = f32.to_f32(0.25 + 1.0e-7)
assert exact.check_softmax([1.0] * 4, [quarter_up, quarter_up, 0.25, 0.25]) < 1
assert refuses(exact.check_softmax, [1.0] * 4, [quarter_up] * 4)
# 6. Addition: halfway between two floats, the sum is the one whose last bit is 0; a
#    zero sum has the sign that IEEE 754 gives it; no sum is missing.
one_up = f32.from_bits(0x3F800001)
assert refuses(exact.check_add, [1.0], [2.0 ** -24], [one_up])
assert exact.check_add([one_up], [2.0 ** -24], [f32.from_bits(0x3F800002)]) == 0.5
assert refuses(exact.check_add, [one_up], [2.0 ** -24], [one_up])
assert refuses(exact.check_add, [-0.0], [-0.0], [0.0]) and refuses(exact.check_add, [1.0], [-1.0], [-0.0])
assert exact.check_add([-0.0, 1.0, -0.0], [-0.0, -1.0, 0.0], [-0.0, 0.0, 0.0]) == 0
assert refuses(exact.check_add, [1.0, 2.0], [1.0, 2.0], [2.0])

# Review of pull request 15. Two results that the page fixes exactly were still accepted
# within a distance.
# 1. The exponential of zero is exactly 1. The float just under 1 is half a step away.
under_one = f32.from_bits(0x3F7FFFFF)
for zero in (0.0, -0.0):
    assert exact.check_exp(zero, 1.0) == 0
    assert refuses(exact.check_exp, zero, under_one) and refuses(exact.check_exp, zero, one_up), zero
almost = lambda x: under_one if x == 0.0 else mirror.exp_f32(x)  # noqa: E731
assert refuses(oracle.single_lines, "exp", almost, exact.check_exp, cases.EXP_VALUES, {})
# 2. A gate at -88.73 or under gives a zero: e^-gate is infinite there. A result that is
#    not zero is refused, however close to zero, and so is a zero of the other sign.
low = f32.to_f32(-88.73)
assert low <= -88.73 and word(low) == 0xC2B175C3
for gate, up, wrong in ((-89.0, 1.0, -smallest), (-89.0, 1.0, f32.to_f32(-7e-37)), (low, 1.0, -smallest),
                        (-89.0, -1.0, smallest), (-89.0, 1.0, 0.0),
                        (f32.to_f32(-1e30), f32.to_f32(1e30), f32.to_f32(-1e-7))):
    right = mirror.swiglu([gate], [up])
    assert right[0] == 0.0 and exact.check_swiglu([gate], [up], right) is None, (gate, up)
    assert refuses(exact.check_swiglu, [gate], [up], [wrong]), (gate, up, wrong)
# The last gate whose e^-gate is finite is above -88.73: its result is not zero.
last_finite = f32.from_bits(0xC2B17217)
assert mirror.exp_f32(-last_finite) < math.inf == mirror.exp_f32(-f32.from_bits(0xC2B17218))
assert mirror.swiglu([last_finite], [1.0])[0] < 0.0
assert exact.check_swiglu([last_finite], [1.0], mirror.swiglu([last_finite], [1.0])) is None

# Of the same kind, looked for after that review. Past the ends of its range the
# exponential is exactly infinity or exactly zero, and a probability is exactly zero
# when its score is more than 104 under the largest.
for x in (f32.to_f32(-104.5), -1000.0, f32.to_f32(-1e30), -math.inf):
    assert exact.check_exp(x, 0.0) == 0 and refuses(exact.check_exp, x, smallest), x
for x in (f32.to_f32(89.5), 100.0, f32.to_f32(1e30), math.inf):
    assert exact.check_exp(x, math.inf) == 0 and refuses(exact.check_exp, x, largest), x
assert exact.check_softmax([0.0, -200.0], [1.0, 0.0]) < 1  # the right result is accepted
assert refuses(exact.check_softmax, [0.0, -200.0], [1.0, smallest])
assert refuses(exact.check_softmax, [0.0, -104.5], [1.0, smallest])

# The committed fixture is what the oracle computes, and its measures are the quoted ones.
lines, measured = oracle.build()
recorded = RECORDED.splitlines()
assert oracle.difference(lines, recorded) is None
assert oracle.summary(lines, measured) == SUMMARY, oracle.summary(lines, measured)
assert "line 6 differs" in oracle.difference(lines, recorded[:5] + ["sqrt\t00000001\t1a3504f4"] + recorded[6:])
# The file has three lines of heading over its 137 lines of results.
assert oracle.difference(lines, recorded[:-1]) == "139 lines, computed 140"
assert oracle.difference(lines, recorded + [recorded[-1]]) == "141 lines, computed 140"
assert oracle.difference(lines, []) == "0 lines, computed 140"


def run(*arguments):
    return subprocess.run([sys.executable, str(SCRIPTS / "operator_oracle.py"), *map(str, arguments)],
                          capture_output=True, text=True)


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    assert run().returncode != 0
    # --check and --write together would overwrite the file that is checked.
    copy, other = work / "copy.tsv", work / "other.tsv"
    copy.write_text(RECORDED, encoding="utf-8")
    both = run("--check", copy, "--write", other)
    assert both.returncode != 0 and "not allowed with" in both.stderr, both
    assert copy.read_text(encoding="utf-8") == RECORDED and not other.exists()
    # A file that is too long to be a fixture is refused before anything is computed.
    copy.write_bytes(b"#" * (oracle.LONGEST_FILE + 1))
    long = run("--check", copy)
    assert long.returncode != 0 and "longer than" in long.stderr, long
    # One altered word, through the command line: refused, and the line is named.
    assert RECORDED.count("3f593924") == 1
    copy.write_text(RECORDED.replace("3f593924", "3f593925"), encoding="utf-8")
    altered = run("--check", copy)
    assert altered.returncode != 0 and "line 104 differs" in altered.stderr, altered
    assert "matches" not in altered.stdout

print("Operator oracle: its arithmetic, its exact checks and its comparison refuse what is wrong.")
