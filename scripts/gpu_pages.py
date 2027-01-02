"""What a hybrid takes on a card when its keys and values are kept in pages of 4 or of 2 bits.

Computed from the figures of a configuration record alone, by the layout of docs/WEBGPU.md. Shares
no code with the engine. Needs Python 3.9 and nothing else.
"""
from gpu_hybrid import LANES, WORD, rounded

# The tokens of a page, and those of the start of a text that stay in 16 bits.
PAGE, FIRST = 128, 4
# The bits of a word, and those of a code.
BITS = 32
FORMATS = {"h4": 4, "h2": 2}


def page(f, bits):
    """The bytes of one page in one block: for each head of keys, then of values, its mean and the
    scales of its rows in 16 bits, then the codes."""
    words = f["head"] // 2 + PAGE // 2 + PAGE * f["head"] * bits // BITS
    return 2 * f["kv_heads"] * words * WORD


def rows(f, bits):
    """The bytes that the pages add to the buffers of a plan in floats."""
    # The page that fills and the first tokens, in each block that keeps some: a key and a value
    # of 16 bits share a word.
    filling = f["kinds"].count("A") * (PAGE + FIRST) * f["keys"] * WORD
    # The signs of the mix, the queries mixed, the means, and what each head takes, mixed then back.
    heads = 5 * f["heads"] * f["head"] * WORD
    # What each lane keeps from one piece to the next: a sum for each code of a word.
    sums = f["heads"] * LANES * (BITS // bits) * WORD
    return filling + heads + sums


def lines(plan, line):
    """One line for each format, at the context that the file declares."""
    f, context = plan.figures, plan.trained
    for name, bits in FORMATS.items():
        size, fixed = page(f, bits), plan.fixed(context) + rows(f, bits)
        whole = fixed + rounded(context, PAGE) // PAGE * plan.blocks * size
        yield line("pages", plan.name, name, step=PAGE, bytes=size, fixed=fixed, whole=whole)
