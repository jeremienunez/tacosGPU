"""The places that the keys and values of a text hold on a card, and how they grow.

One place is what one token keeps in one block. The keys and values of a block are a
list of buffers, called pieces here, and the kernels take any list. A piece is never
larger than the binding that the plan asks of the card. When the text reaches the places
held, two steps follow:

1. Room. Every block gets new pieces for as many places again, never past the context.
   All the blocks or none: when the card refuses one, what this step created is given
   back and it asks for half, down to the smallest step of the layout. Refused there,
   the card is full and the text stops.
2. Order. Block after block, the last two pieces become one when they fit in one piece:
   create, copy what the text holds, destroy both. A refusal changes nothing but the
   count of pieces. Never more than one block is held twice.

Shares no code with the engine. Needs Python 3.9 and nothing else.
"""
GROWN, WHOLE, FULL = "grown", "whole", "full"


def rounded(count, step):
    """`count`, or the next multiple of `step` above it."""
    return -(-count // step) * step


def cut(places, piece):
    """`places` as pieces of at most `piece` places, the full ones first."""
    full, rest = divmod(places, piece)
    return [piece] * full + ([rest] if rest else [])


class Card:
    """A card with room for so many bytes: without a figure it refuses nothing."""

    def __init__(self, used=0, room=None):
        self.used, self.peak, self.room = used, used, room

    def grants(self, size):
        if self.room is not None and self.used + size > self.room:
            return False
        self.used += size
        self.peak = max(self.peak, self.used)
        return True

    def takes_back(self, size):
        self.used -= size


class Cache:
    """The keys and values of one text, in every attention block of a model.

    `place` is the bytes of one place, `piece` the places of the largest piece and
    `step` the places that the layout of the kernels keeps together."""

    def __init__(self, card, blocks, context, place, piece, step):
        self.card, self.place, self.step = card, place, step
        self.piece, self.whole = piece // step * step, rounded(context, step)
        self.blocks = [[] for _ in range(blocks)]
        # What was asked, in order: (block, places of each piece, granted).
        self.asks = []

    def held(self):
        """How many places every block holds."""
        return sum(self.blocks[0])

    def granted(self, number, pieces):
        answer = self.card.grants(sum(pieces) * self.place)
        self.asks.append((number, pieces, answer))
        return answer

    def reserve(self, places):
        """New pieces of `places` places in every block, or in none."""
        pieces = cut(places, self.piece)
        for number in range(len(self.blocks)):
            if not self.granted(number, pieces):
                self.card.takes_back(number * places * self.place)
                return False
        for block in self.blocks:
            block.extend(pieces)
        return True

    def join(self, text):
        """One piece for the last two of each block, as long as the card grants it. Gives
        the places copied in the first block, where the text holds `text` places."""
        copied = []
        for number, block in enumerate(self.blocks):
            copied.append(0)
            while len(block) > 1 and sum(block[-2:]) <= self.piece:
                both = sum(block[-2:])
                if not self.granted(number, [both]):
                    return copied[0]
                copied[-1] += min(both, text - sum(block[:-2]))
                self.card.takes_back(both * self.place)
                block[-2:] = [both]
        return copied[0]

    def open(self, prompt):
        """Hold a prompt. False when the card refuses it: nothing is held then."""
        return self.reserve(min(rounded(prompt, self.step), self.whole))

    def grow(self):
        """The next places of a text that fills those held: what came of it, and the
        places copied in the first block."""
        text = self.held()
        more = min(text, self.whole - text)
        if more == 0:
            return WHOLE, 0
        while not self.reserve(more):
            if more == self.step:
                return FULL, 0
            more = rounded(more // 2, self.step)
        return GROWN, self.join(text)
