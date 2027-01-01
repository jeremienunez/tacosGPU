"""A vocabulary for tools that fill their prompt themselves (a repeated or a random
token): only the number of tokens is asked of them, so one position is one identifier. No
text is needed, however long the point is. The identifiers start again at WRAP, which lies
inside every vocabulary of the bench and under its special tokens."""

WRAP = 65536


def positions(length):
    return [index % WRAP for index in range(length)]


def encode(text):
    return positions(len(text))
