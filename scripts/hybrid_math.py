"""The exponential, the logarithm, the sine, the cosine and a power, the same on every machine.

The functions of `math` come from the C library, whose last bit changes with the machine.
A record of the hybrid reference must be written again byte for byte anywhere, so each
function here is computed in decimal with far more digits than a 64-bit float holds, then
rounded once. Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
import decimal
from decimal import Decimal
from functools import lru_cache

# Digits kept in decimal: a 64-bit float holds 17.
DIGITS = 40
EXACT = decimal.Context(prec=DIGITS, rounding=decimal.ROUND_HALF_EVEN,
                        Emin=-decimal.MAX_EMAX, Emax=decimal.MAX_EMAX, traps=[])
PI = Decimal("3.14159265358979323846264338327950288419716939937510582097494")
HALF_PI = PI / 2
# Past this input the softplus of llama.cpp is its input: a jump of about 2e-9.
SOFTPLUS_LINEAR = 20.0
# Past these inputs the exponential is zero or infinite in 64 bits.
EXP_LOW, EXP_HIGH = -746.0, 710.0
# A term under this, against a sum of the order of one, changes no kept digit.
NEGLIGIBLE = Decimal(10) ** -(DIGITS + 5)


def exp(x):
    """e to the power x."""
    if x < EXP_LOW:
        return 0.0
    if x > EXP_HIGH:
        return float("inf")
    return float(EXACT.exp(Decimal(x)))


def sigmoid(x):
    """1 / (1 + exp(-x))."""
    return 1.0 / (1.0 + exp(-x))


def silu(x):
    """x / (1 + exp(-x))."""
    return x / (1.0 + exp(-x))


def softplus(x):
    """log(1 + exp(x)), or x itself past the threshold of llama.cpp."""
    if x > SOFTPLUS_LINEAR:
        return x
    return float(EXACT.ln(EXACT.add(Decimal(1), EXACT.exp(Decimal(x)))))


def power(base, exponent):
    """base ** exponent for a positive base; the exponent is a fraction (top, bottom)."""
    top, bottom = exponent
    ratio = EXACT.divide(Decimal(top), Decimal(bottom))
    return float(EXACT.exp(EXACT.multiply(ratio, EXACT.ln(Decimal(base)))))


def series(r, first):
    """Sum of r^n / n! with alternating signs, from the term of degree `first`, two by two."""
    square = EXACT.multiply(r, r)
    term = r if first else Decimal(1)
    total, degree = term, first
    while abs(term) > NEGLIGIBLE:
        degree += 2
        term = EXACT.divide(EXACT.multiply(term, -square), Decimal(degree * (degree - 1)))
        total = EXACT.add(total, term)
    return total


@lru_cache(maxsize=None)
def sin_cos(x):
    """(sin x, cos x): the angle is brought within a quarter turn, then summed as a series."""
    angle = Decimal(x)
    turns = EXACT.divide(angle, HALF_PI).to_integral_value(decimal.ROUND_HALF_EVEN)
    rest = EXACT.subtract(angle, EXACT.multiply(turns, HALF_PI))
    sine, cosine = series(rest, 1), series(rest, 0)
    for _ in range(int(turns) % 4):
        sine, cosine = cosine, -sine
    return float(sine), float(cosine)
