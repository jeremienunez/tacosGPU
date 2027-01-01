// Records what the reference runtime makes of a conversation: the text that
// the chat template stored in a model file writes for it, part by part, and
// the tokens of that text, read the two ways that its server reads it.
// Built against llama.cpp at one of its two pinned revisions: the one of the
// 1.7B file, or the one of the hybrid files (see docs/TEXT.md).
// It is a measuring tool beside the engine, never a part of it.
//
//   reference_chat <file.gguf> < conversations > parts
//
// The input holds conversations one after the other: the count of the
// messages; whether the model thinks, 0 if nothing is chosen, 1 if it is
// asked, 2 if it is refused; then for each message its role, its text and its
// thinking, each as its length in bytes followed by its bytes. The output
// holds, for each conversation: the count of the parts; for each part, 0 if
// the template wrote it or 1 if it comes from a message, then its length and
// its bytes, then the count of its tokens and its tokens, the part cut alone;
// and last the count and the tokens of the whole text. A conversation that
// the template refuses has no part: 0, then the length and the bytes of the
// reason. Every number is little-endian, on 32 bits.
//
// A part is cut alone as the server cuts it when it is started with
// --no-chat-input-special: a part that comes from a message without the
// control markers read. The whole text is cut as the server cuts it by
// default: every marker read, wherever it is written. Only the vocabulary of
// the file is loaded.
#include "chat.h"
#include "common.h"
#include "llama.h"

#include <nlohmann/json.hpp>

#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <exception>
#include <string>
#include <vector>

// No conversation of the records comes near these.
static const uint32_t MOST_MESSAGES = 64;
static const uint32_t LONGEST = 1000000;

[[noreturn]] static void fail(const std::string & why) {
    fprintf(stderr, "reference_chat: %s\n", why.c_str());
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
        fail("the input stops inside a number");
    }
    number = raw[0] | (uint32_t) raw[1] << 8 | (uint32_t) raw[2] << 16 | (uint32_t) raw[3] << 24;
    return true;
}

static std::string read_text() {
    uint32_t length = 0;
    if (!read_number(length) || length > LONGEST) {
        fail("a role or a text has no length, or one over 1,000,000 bytes");
    }
    std::string text(length, '\0');
    if (length != 0 && fread(&text[0], 1, length, stdin) != length) {
        fail("the input stops inside a role or a text");
    }
    return text;
}

static void write_number(size_t number) {
    const unsigned char raw[4] = {
        (unsigned char) number, (unsigned char) (number >> 8), (unsigned char) (number >> 16), (unsigned char) (number >> 24),
    };
    if (number > UINT32_MAX || fwrite(raw, 1, sizeof(raw), stdout) != sizeof(raw)) {
        fail("the output cannot be written");
    }
}

static void write_text(const std::string & text) {
    write_number(text.size());
    if (fwrite(text.data(), 1, text.size(), stdout) != text.size()) {
        fail("the output cannot be written");
    }
}

static void write_tokens(const std::vector<llama_token> & tokens) {
    write_number(tokens.size());
    for (const llama_token token : tokens) {
        if (token < 0) {
            fail("the runtime gave a token under zero");
        }
        write_number((size_t) token);
    }
}

// Whether a part comes from a message. One revision says it by a function of
// the part, the other by a flag.
template <typename Part>
static auto of_message(const Part & part, int) -> decltype(part.is_input()) {
    return part.is_input();
}

template <typename Part>
static bool of_message(const Part & part, long) {
    return part.is_input;
}

int main(int argc, char ** argv) {
    if (argc != 2) {
        fail("usage: reference_chat <file.gguf> < conversations > parts");
    }
    llama_backend_init();
    llama_model_params model_params = llama_model_default_params();
    model_params.vocab_only = true;
    llama_model * model = llama_model_load_from_file(argv[1], model_params);
    if (model == nullptr) {
        fail("the file gives no vocabulary");
    }
    const llama_vocab * vocab = llama_model_get_vocab(model);
    // The server puts these two tokens around a prompt when a file asks for them.
    if (llama_vocab_get_add_bos(vocab) || llama_vocab_get_add_eos(vocab)) {
        fail("the file asks for a token before or after every text");
    }
    // No template given from outside: the one that the file stores.
    const common_chat_templates_ptr templates = common_chat_templates_init(model, "");
    if (!common_chat_templates_was_explicit(templates.get())) {
        fail("the file stores no chat template");
    }
    uint32_t count = 0;
    while (read_number(count)) {
        if (count == 0 || count > MOST_MESSAGES) {
            fail("a conversation has no message, or more than 64");
        }
        // Everything else is left as the runtime sets it: the answer is opened, no tool.
        common_chat_templates_inputs inputs;
        uint32_t think = 0;
        if (!read_number(think) || think > 2) {
            fail("a conversation does not say whether the model thinks");
        }
        if (think != 0) {
            inputs.enable_thinking = think == 1;
        }
        // The runtime leaves an empty thinking out of what it gives the template. Each answer has
        // its two fields here: the messages are also given as the template reads them.
        nlohmann::ordered_json messages = nlohmann::ordered_json::array();
        for (uint32_t at = 0; at < count; at++) {
            common_chat_msg message;
            message.role              = read_text();
            message.content           = read_text();
            message.reasoning_content = read_text();
            inputs.messages.push_back(message);
            messages.push_back({ { "role", message.role }, { "content", message.content } });
            if (message.role == "assistant") {
                messages.back()["reasoning_content"] = message.reasoning_content;
            }
        }
        inputs.chat_template_kwargs["messages"] = messages.dump();
        common_chat_prompt prompt;
        try {
            prompt = common_chat_templates_apply(templates.get(), inputs).prompt;
        } catch (const std::exception & error) {
            write_number(0);
            write_text(error.what());
            continue;
        }
        write_number(prompt.parts.size());
        std::string together;
        for (const common_chat_prompt_part & part : prompt.parts) {
            const bool given = of_message(part, 0);
            write_number(given ? 1 : 0);
            write_text(part.text);
            // As tokenize_chat_prompt of the server, without --chat-input-special.
            write_tokens(common_tokenize(vocab, part.text, /* add_special */ false, /* parse_special */ !given));
            together += part.text;
        }
        if (together != prompt.str()) {
            fail("the parts put together are not the whole text");
        }
        // As tokenize_chat_prompt of the server by default: the whole text is one part of the template.
        write_tokens(common_tokenize(vocab, prompt.str(), /* add_special */ false, /* parse_special */ true));
    }
    if (fflush(stdout) != 0) {
        fail("the output cannot be written");
    }
    llama_model_free(model);
    llama_backend_free();
    return 0;
}
