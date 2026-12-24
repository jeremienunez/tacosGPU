// Records what the reference runtime computes for one prompt: its token ids,
// the logits after every token, and the tokens of a greedy continuation.
// Built against llama.cpp at the pinned revision (see docs/REFERENCE.md).
// It is a measuring tool beside the engine, never a part of it.
//
//   reference_run <model.gguf> <prompt file> <plain|special> <output prefix>
//                 [<new tokens> <threads>]
//
// Without the last two arguments only the token ids are written.
// <prefix>.txt holds the ids; <prefix>.logits holds one row of little-endian
// 32-bit floats per token, the size of the vocabulary each.
#include "llama.h"

#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <fstream>
#include <iterator>
#include <string>
#include <vector>

[[noreturn]] static void fail(const std::string & why) {
    fprintf(stderr, "reference_run: %s\n", why.c_str());
    exit(1);
}

static std::string joined(const std::vector<llama_token> & ids) {
    std::string text;
    for (const llama_token id : ids) {
        text += (text.empty() ? "" : " ") + std::to_string(id);
    }
    return text;
}

static std::vector<llama_token> tokenize(const llama_vocab * vocab, const std::string & text, bool special) {
    // A first call without room returns minus the number of tokens.
    const int32_t count = -llama_tokenize(vocab, text.data(), text.size(), nullptr, 0, true, special);
    if (count <= 0) {
        fail("the prompt gives no token");
    }
    std::vector<llama_token> ids(count);
    if (llama_tokenize(vocab, text.data(), text.size(), ids.data(), count, true, special) != count) {
        fail("the two tokenizations of the prompt disagree");
    }
    return ids;
}

// The token with the highest logit; the lowest id wins a tie.
static llama_token highest(const float * row, int32_t vocabulary) {
    int32_t best = 0;
    for (int32_t id = 0; id < vocabulary; ++id) {
        if (!std::isfinite(row[id])) {
            fail("the logit of token " + std::to_string(id) + " is not a finite number");
        }
        if (row[id] > row[best]) {
            best = id;
        }
    }
    return best;
}

struct Run {
    llama_context *   context;
    llama_batch_ext * batch;
    std::ofstream     logits;
    int32_t           vocabulary;

    // Evaluates tokens at consecutive positions, writes one row of logits for
    // each, and returns the row of the last one.
    const float * evaluate(const llama_token * ids, int32_t count, llama_pos first) {
        llama_batch_ext_clear(batch);
        for (int32_t i = 0; i < count; ++i) {
            const int32_t index = llama_batch_ext_add_token(batch, 0, ids[i]);
            const llama_pos position = first + i;
            if (index != i || !llama_batch_ext_set_pos(batch, index, &position) ||
                !llama_batch_ext_set_output_logits(batch, index, true)) {
                fail("the batch refused token " + std::to_string(ids[i]));
            }
        }
        if (llama_process(context, LLAMA_PROCESS_TYPE_DECODE, batch) != 0) {
            fail("the runtime could not evaluate the tokens");
        }
        const float * row = nullptr;
        for (int32_t i = 0; i < count; ++i) {
            row = llama_get_logits_ith(context, i);
            if (row == nullptr) {
                fail("no logits for position " + std::to_string(first + i));
            }
            logits.write(reinterpret_cast<const char *>(row), sizeof(float) * vocabulary);
        }
        return row;
    }
};

int main(int argc, char ** argv) {
    if (argc != 5 && argc != 7) {
        fail("usage: reference_run <model.gguf> <prompt file> <plain|special> <output prefix> [<new tokens> <threads>]");
    }
    const std::string mode = argv[3], prefix = argv[4];
    const bool with_logits = argc == 7;
    const int new_tokens = with_logits ? atoi(argv[5]) : 0;
    const int threads = with_logits ? atoi(argv[6]) : 1;
    const uint16_t one = 1;
    if ((mode != "plain" && mode != "special") || new_tokens < 0 || threads < 1 ||
        *reinterpret_cast<const uint8_t *>(&one) != 1) {
        fail("bad arguments, or a machine that is not little-endian");
    }
    std::ifstream prompt_file(argv[2], std::ios::binary);
    if (!prompt_file) {
        fail(std::string("cannot read ") + argv[2]);
    }
    const std::string prompt((std::istreambuf_iterator<char>(prompt_file)), std::istreambuf_iterator<char>());

    llama_backend_init();
    llama_model_params model_params = llama_model_default_params();
    model_params.n_gpu_layers = 0;
    model_params.vocab_only = !with_logits;
    llama_model * model = llama_model_load_from_file(argv[1], model_params);
    if (model == nullptr) {
        fail(std::string("cannot load ") + argv[1]);
    }
    const llama_vocab * vocab = llama_model_get_vocab(model);
    const int32_t vocabulary = llama_vocab_n_tokens(vocab);
    const std::vector<llama_token> prompt_ids = tokenize(vocab, prompt, mode == "special");
    const int32_t count = prompt_ids.size();

    std::vector<llama_token> added;
    std::string stopped = "not evaluated";
    if (with_logits) {
        llama_context_params context_params = llama_context_default_params();
        context_params.n_ctx = count + new_tokens;
        context_params.n_batch = count;
        context_params.n_ubatch = count;
        context_params.n_threads = threads;
        context_params.n_threads_batch = threads;
        // The attention in 32-bit floats. By default the runtime keeps keys
        // and values as 16-bit floats and uses its fused attention on them.
        // Not every step is exact for all that: before each product with
        // Q1_0 weights the runtime rounds to 8 bits (docs/REFERENCE.md).
        context_params.flash_attn_type = LLAMA_FLASH_ATTN_TYPE_DISABLED;
        context_params.type_k = GGML_TYPE_F32;
        context_params.type_v = GGML_TYPE_F32;
        llama_context * context = llama_init_from_model(model, context_params);
        if (context == nullptr) {
            fail("cannot create the context");
        }
        Run run{context, llama_batch_ext_init(context), std::ofstream(prefix + ".logits", std::ios::binary), vocabulary};
        const float * row = run.evaluate(prompt_ids.data(), count, 0);
        stopped = "limit";
        while (static_cast<int>(added.size()) < new_tokens) {
            const llama_token next = highest(row, vocabulary);
            if (llama_vocab_is_eog(vocab, next)) {
                stopped = "end token " + std::to_string(next);
                break;
            }
            added.push_back(next);
            row = run.evaluate(&next, 1, count + added.size() - 1);
        }
        run.logits.close();
        if (!run.logits) {
            fail("cannot write " + prefix + ".logits");
        }
        llama_batch_ext_free(run.batch);
        llama_free(context);
    }

    std::ofstream report(prefix + ".txt");
    report << "vocabulary\t" << vocabulary << "\n"
           << "prompt\t" << joined(prompt_ids) << "\n"
           << "added\t" << joined(added) << "\n"
           << "stopped\t" << stopped << "\n"
           << "system\t" << llama_print_system_info() << "\n";
    report.close();
    if (!report) {
        fail("cannot write " + prefix + ".txt");
    }
    llama_model_free(model);
    llama_backend_free();
    return 0;
}
