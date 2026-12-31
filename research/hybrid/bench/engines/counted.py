"""A vocabulary for tools that fill their prompt themselves (a repeated or a random
token): only the number of tokens is asked of them, so one position is one identifier."""


def encode(text):
    return list(range(len(text)))
