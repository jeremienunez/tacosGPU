// One run of LiteRT-LM through its published C library, for the comparative bench.
//
//   litert_lm <model> <backend> <read> <produce> <context> <threads> <passes>
//
// The library reads exactly <read> tokens and produces exactly <produce> tokens (its
// benchmark mode: the content of the prompt is its own). Each pass is a new session on the
// engine loaded once. For each pass this program prints what the library measured and, in
// milliseconds since the request, when each piece of the answer reached the caller.
// Built outside Git against the library of the release; nothing of it is copied here.
#include <atomic>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <thread>

#include "engine.h"

namespace {

constexpr int kArguments = 8;
constexpr double kMilliseconds = 1000.0;
constexpr auto kWait = std::chrono::milliseconds(1);
const char kPrompt[] = "Hello";

using Clock = std::chrono::steady_clock;

// The library answers from a thread of its own while this one waits. `done` is written last
// and releases what the callback did before it; the wait acquires it.
struct Stream {
  Clock::time_point sent;
  std::atomic<bool> done{false};
  std::atomic<bool> failed{false};
};

double since(Clock::time_point start) {
  return std::chrono::duration<double>(Clock::now() - start).count() * kMilliseconds;
}

void must(LiteRtLmStatusCode status, const char* what) {
  if (status == kLiteRtLmStatusOk) return;
  std::printf("error %s failed with status %d\n", what, static_cast<int>(status));
  std::exit(EXIT_FAILURE);
}

void on_chunk(void* data, const LiteRtLmStreamChunk* chunk) {
  auto* stream = static_cast<Stream*>(data);
  LiteRtLmStatusCode status = kLiteRtLmStatusOk;
  const char* text = nullptr;
  bool final = false;
  litert_lm_stream_chunk_get_status_code(chunk, &status);
  litert_lm_stream_chunk_get_text(chunk, &text);
  litert_lm_stream_chunk_is_final(chunk, &final);
  const bool failed = status != kLiteRtLmStatusOk;
  if (failed) stream->failed.store(true, std::memory_order_relaxed);
  if (text != nullptr && text[0] != '\0') std::printf("piece %.3f\n", since(stream->sent));
  if (final || failed) stream->done.store(true, std::memory_order_release);
}

void report(LiteRtLmSession* session) {
  LiteRtLmBenchmarkInfo* info = nullptr;
  must(litert_lm_session_get_benchmark_info(session, &info), "benchmark info");
  size_t turns = 0, tokens = 0;
  double value = 0;
  int context = 0;
  must(litert_lm_benchmark_info_get_num_prefill_turns(info, &turns), "prefill turns");
  for (size_t turn = 0; turn < turns; ++turn) {
    must(litert_lm_benchmark_info_get_prefill_token_count_at(info, turn, &tokens), "read count");
    must(litert_lm_benchmark_info_get_prefill_tokens_per_sec_at(info, turn, &value), "read rate");
    std::printf("read %zu tokens at %.6f per second\n", tokens, value);
  }
  must(litert_lm_benchmark_info_get_num_decode_turns(info, &turns), "decode turns");
  for (size_t turn = 0; turn < turns; ++turn) {
    must(litert_lm_benchmark_info_get_decode_token_count_at(info, turn, &tokens), "decode count");
    must(litert_lm_benchmark_info_get_decode_tokens_per_sec_at(info, turn, &value), "decode rate");
    std::printf("produced %zu tokens at %.6f per second\n", tokens, value);
  }
  must(litert_lm_benchmark_info_get_time_to_first_token(info, &value), "first token");
  std::printf("first_token_seconds %.6f\n", value);
  must(litert_lm_benchmark_info_get_total_init_time_in_second(info, &value), "init time");
  std::printf("init_seconds %.6f\n", value);
  must(litert_lm_benchmark_info_get_max_num_tokens(info, &context), "context");
  std::printf("context %d\n", context);
  litert_lm_benchmark_info_delete(info);
}

void one_pass(LiteRtLmEngine* engine, int produce, int index) {
  LiteRtLmSessionConfig* config = nullptr;
  LiteRtLmSession* session = nullptr;
  LiteRtLmInputData* input = nullptr;
  must(litert_lm_session_config_create(&config), "session config");
  must(litert_lm_session_config_set_max_output_tokens(config, produce), "output limit");
  must(litert_lm_engine_create_session(engine, config, &session), "session");
  must(litert_lm_input_data_create(kLiteRtLmInputDataTypeText, kPrompt, sizeof(kPrompt) - 1, &input),
       "input");
  const LiteRtLmInputData* inputs[] = {input};
  Stream stream;
  std::printf("pass %d\n", index);
  stream.sent = Clock::now();
  must(litert_lm_session_generate_content_stream(session, inputs, 1, on_chunk, &stream), "generate");
  while (!stream.done.load(std::memory_order_acquire)) std::this_thread::sleep_for(kWait);
  std::printf("finished %.3f\n", since(stream.sent));
  if (stream.failed.load(std::memory_order_relaxed)) {
    std::printf("error the stream reported a failure\n");
    std::exit(EXIT_FAILURE);
  }
  report(session);
  litert_lm_input_data_delete(input);
  litert_lm_session_delete(session);
  litert_lm_session_config_delete(config);
}

}  // namespace

int main(int count, char** arguments) {
  std::setvbuf(stdout, nullptr, _IOLBF, BUFSIZ);  // whole lines, even beside the library's log
  if (count != kArguments) {
    std::printf("error usage: litert_lm <model> <backend> <read> <produce> <context> <threads> <passes>\n");
    return EXIT_FAILURE;
  }
  const char* model = arguments[1];
  const char* backend = arguments[2];
  const int read = std::atoi(arguments[3]), produce = std::atoi(arguments[4]);
  const int context = std::atoi(arguments[5]), threads = std::atoi(arguments[6]);
  const int passes = std::atoi(arguments[7]);
  int major = 0, minor = 0, patch = 0;
  must(litert_lm_get_api_version(&major, &minor, &patch), "library version");
  std::printf("library %d.%d.%d\nasked %s read %d produce %d context %d threads %d\n", major, minor,
              patch, backend, read, produce, context, threads);
  LiteRtLmEngineSettings* settings = nullptr;
  LiteRtLmEngine* engine = nullptr;
  must(litert_lm_engine_settings_create(model, backend, nullptr, nullptr, &settings), "settings");
  must(litert_lm_engine_settings_set_max_num_tokens(settings, context), "context");
  if (threads > 0) must(litert_lm_engine_settings_set_num_threads(settings, threads), "threads");
  must(litert_lm_engine_settings_enable_benchmark(settings), "benchmark mode");
  must(litert_lm_engine_settings_set_num_prefill_tokens(settings, read), "read count");
  must(litert_lm_engine_settings_set_num_decode_tokens(settings, produce), "produce count");
  const auto began = Clock::now();
  must(litert_lm_engine_create(settings, &engine), "engine");
  std::printf("loaded %.3f\n", since(began));
  for (int index = 0; index < passes; ++index) one_pass(engine, produce, index);
  litert_lm_engine_delete(engine);
  litert_lm_engine_settings_delete(settings);
  std::printf("end\n");
  return EXIT_SUCCESS;
}
