// Records where the reference runtime cuts ordinary texts into pieces, before
// any merge: the place after each piece of each text, in bytes.
// Built against llama.cpp at the pinned revision (see docs/TOKENIZER.md).
// It is a measuring tool beside the engine, never a part of it.
//
//   reference_pieces < texts > ends
//
// The input holds texts one after the other: the length of a text in bytes,
// as a little-endian 32-bit number, then its bytes, which must be valid
// UTF-8. The output holds, for each text, the count of its pieces and then
// the place after each piece, all little-endian 32-bit numbers.
//
// The rules are the ones that llama.cpp itself gives for the "qwen2"
// pre-tokenizer, with the function that it runs for them. A text under
// 10,000 bytes is also cut by the rules alone, without that function, and
// the two cuts must be the same.
#include "llama-vocab.h"
#include "unicode.h"

#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <string>
#include <vector>

// No text of the records or of the campaign comes near this length.
static const uint32_t LONGEST = 2000000;
static const uint32_t RULES_UNDER = 10000;

[[noreturn]] static void fail(const std::string & why) {
    fprintf(stderr, "reference_pieces: %s\n", why.c_str());
    exit(1);
}

// One number of the input; false at its end.
static bool read_number(uint32_t & number) {
    unsigned char raw[4];
    const size_t got = fread(raw, 1, sizeof(raw), stdin);
    if (got == 0) {
        return false;
    }
    if (got != sizeof(raw)) {
        fail("the input stops inside a length");
    }
    number = raw[0] | (uint32_t) raw[1] << 8 | (uint32_t) raw[2] << 16 | (uint32_t) raw[3] << 24;
    return true;
}

static void write_number(size_t number) {
    const unsigned char raw[4] = {
        (unsigned char) number, (unsigned char) (number >> 8), (unsigned char) (number >> 16), (unsigned char) (number >> 24),
    };
    if (fwrite(raw, 1, sizeof(raw), stdout) != sizeof(raw)) {
        fail("the output cannot be written");
    }
}

int main(int argc, char **) {
    if (argc != 1) {
        fail("usage: reference_pieces < texts > ends");
    }
    const llama_vocab_bpe_pre rules = llama_vocab_get_bpe_pre(LLAMA_VOCAB_PRE_TYPE_QWEN2);
    if (rules.regexes.size() != 1 || !rules.regexes[0].has_fast()) {
        fail("the rules of qwen2 are not one set with its function");
    }
    const llama_vocab_regex & cut = rules.regexes[0];
    size_t texts = 0, ends = 0, by_rules = 0;
    uint32_t length = 0;
    std::string text;
    while (read_number(length)) {
        const std::string which = "text " + std::to_string(texts);
        if (length > LONGEST) {
            fail(which + " is longer than " + std::to_string(LONGEST) + " bytes");
        }
        text.resize(length);
        if (fread(&text[0], 1, length, stdin) != length) {
            fail("the input stops inside " + which);
        }
        // The runtime works on code points and gives the length of each piece.
        const std::vector<uint32_t> points = unicode_cpts_from_utf8(text);
        const std::vector<size_t> pieces = cut.split(points, { points.size() });
        if (length < RULES_UNDER) {
            if (pieces != cut.split_slow(points, { points.size() })) {
                fail("the function and the rules alone cut " + which + " differently");
            }
            by_rules++;
        }
        write_number(pieces.size());
        size_t point = 0, place = 0;
        for (const size_t piece : pieces) {
            if (piece == 0) {
                fail(which + " has an empty piece");
            }
            for (size_t i = 0; i < piece; i++) {
                const uint32_t cpt = points.at(point++);
                place += 1 + (cpt >= 0x80) + (cpt >= 0x800) + (cpt >= 0x10000);
            }
            write_number(place);
        }
        if (place != length) {
            fail("the pieces of " + which + " are not the whole of it");
        }
        texts++;
        ends += pieces.size();
    }
    if (fflush(stdout) != 0) {
        fail("the output cannot be written");
    }
    fprintf(stderr, "reference_pieces: %zu texts, %zu ends, %zu texts cut by the rules alone too\n", texts, ends, by_rules);
    return 0;
}
