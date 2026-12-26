"""A sum of products on whole numbers, for the exact check of the product of a table.

A float is a whole number times a power of two. Products, additions and roundings are
done here on those whole numbers, without the arithmetic of the processor: 32-bit
products, added in order in a 64-bit sum that is rounded once to 32 bits. It is the sum
of products that attention_exact.py checks on fractions, written another way because a
table holds hundreds of thousands of terms. Nothing here imports the Rust code.
"""
import math
from fractions import Fraction

# A 32-bit float: 24 digits, and no step under 2^-149. A 64-bit one: 53, and 2^-1074.
NARROW, WIDE = (24, -149), (53, -1074)
# From 2^128 on, a 32-bit result is infinite.
OVERFLOW = 128
# Stated in docs/ATTENTION.md for a sum of products: within this share of the sum of
# their sizes, plus one smallest 32-bit step per term and one more, of the exact sum.
SUM_SHARE, SMALLEST_STEP = Fraction(3, 1 << 24), Fraction(1, 1 << 149)


def whole(value):
    """A finite float as (mantissa, exponent): mantissa * 2^exponent, exactly."""
    numerator, denominator = value.as_integer_ratio()
    return numerator, 1 - denominator.bit_length()


def nearest(mantissa, exponent, form):
    """The float of this form nearest to mantissa * 2^exponent, ties to the even one."""
    digits, lowest = form
    size = abs(mantissa)
    drop = max(size.bit_length() - digits, lowest - exponent)
    if drop > 0:
        kept, rest, half = size >> drop, size & ((1 << drop) - 1), 1 << (drop - 1)
        if rest > half or (rest == half and kept & 1):
            kept += 1
        size, exponent = kept, exponent + drop
    return (-size if mantissa < 0 else size), exponent


def is_infinite(number):
    """Whether a rounded number has left the 32-bit range."""
    mantissa, exponent = number
    return abs(mantissa).bit_length() + exponent > OVERFLOW


def as_float(number):
    """A rounded number as a Python float. A zero is a positive zero: a sum that starts
    from a positive zero never gives a negative one."""
    mantissa, exponent = number
    return math.ldexp(float(mantissa), exponent)


def sum_of_products(first, second):
    """The word of the sum of products of two rows, each given as whole numbers, and the
    share that it uses of the stated distance to the exact sum. None when a product or
    the sum leaves the 32-bit range."""
    digits, lowest = NARROW
    total, low, exact, sizes = 0, 0, {}, {}
    for (m, e), (n, f) in zip(first, second):
        product, place = m * n, e + f
        # The exact sum and the sum of the sizes, kept apart for each power of two.
        exact[place] = exact.get(place, 0) + product
        size = -product if product < 0 else product
        sizes[place] = sizes.get(place, 0) + size
        # The product, rounded to 32 bits: `nearest`, written out for the inner loop.
        drop = max(size.bit_length() - digits, lowest - place)
        if drop > 0:
            kept, rest, half = size >> drop, size & ((1 << drop) - 1), 1 << (drop - 1)
            size, place = kept + (rest > half or (rest == half and kept & 1)), place + drop
        if size.bit_length() + place > OVERFLOW:
            return None
        if size:
            # Added to the sum, which is rounded to 64 bits at each addition.
            rounded = -size if product < 0 else size
            if place < low:
                total, low = (total << (low - place)) + rounded, place
            else:
                total += rounded << (place - low)
            total, low = nearest(total, low, WIDE)
    word = nearest(total, low, NARROW)
    if is_infinite(word):
        return None
    whole_sum = sum(Fraction(2) ** place * value for place, value in exact.items())
    whole_size = sum(Fraction(2) ** place * value for place, value in sizes.items())
    allowed = SUM_SHARE * whole_size + (len(first) + 1) * SMALLEST_STEP
    used = abs(Fraction(word[0]) * Fraction(2) ** word[1] - whole_sum) / allowed
    return as_float(word), used
