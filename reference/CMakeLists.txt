# Builds the reference runtime, llama.cpp at the pinned revision, for the
# processor only, and the programs that record what it does: reference_run its
# tokens and logits, reference_pieces its cut of a text, reference_chat what it
# writes for a conversation. See docs/REFERENCE.md. Nothing here is part of the
# engine.
cmake_minimum_required(VERSION 3.22)
project(tacosgpu_reference LANGUAGES C CXX)

set(LLAMA_SOURCE "" CACHE PATH "directory filled by scripts/fetch_reference_runtime.sh")
if (NOT EXISTS "${LLAMA_SOURCE}/include/llama.h")
    message(FATAL_ERROR "give -DLLAMA_SOURCE=<directory filled by scripts/fetch_reference_runtime.sh>")
endif()

# The same instructions on every machine of one architecture: no tuning for
# the processor that happens to build, no AVX-512, no outside thread library.
set(CMAKE_BUILD_TYPE Release CACHE STRING "" FORCE)
set(BUILD_SHARED_LIBS OFF CACHE BOOL "" FORCE)
set(GGML_NATIVE OFF CACHE BOOL "" FORCE)
set(GGML_OPENMP OFF CACHE BOOL "" FORCE)
set(GGML_CCACHE OFF CACHE BOOL "" FORCE)
set(GGML_CPU_ARM_ARCH "armv8-a" CACHE STRING "" FORCE)

# llama-tokenize and llama-debug, the upstream tools that reference_run is
# checked against, need the common library; nothing else is built.
set(LLAMA_BUILD_COMMON ON CACHE BOOL "" FORCE)
set(LLAMA_BUILD_TOOLS ON CACHE BOOL "" FORCE)
set(LLAMA_BUILD_EXAMPLES ON CACHE BOOL "" FORCE)
set(LLAMA_BUILD_TESTS OFF CACHE BOOL "" FORCE)
set(LLAMA_BUILD_SERVER OFF CACHE BOOL "" FORCE)
set(LLAMA_BUILD_APP OFF CACHE BOOL "" FORCE)
set(LLAMA_OPENSSL OFF CACHE BOOL "" FORCE)

add_subdirectory("${LLAMA_SOURCE}" llama.cpp EXCLUDE_FROM_ALL)

add_executable(reference_run reference_run.cpp)
target_link_libraries(reference_run PRIVATE llama)
target_compile_features(reference_run PRIVATE cxx_std_17)

# reference_pieces records where the runtime cuts a text into pieces. It reads
# two headers that llama.cpp keeps in its source folder.
add_executable(reference_pieces reference_pieces.cpp)
target_link_libraries(reference_pieces PRIVATE llama)
target_include_directories(reference_pieces PRIVATE "${LLAMA_SOURCE}/src")
target_compile_features(reference_pieces PRIVATE cxx_std_17)

# reference_chat records the text that the chat template of a file writes for
# a conversation, and the tokens of that text as the server cuts it. It reads
# the chat library, which llama.cpp builds beside its tools.
add_executable(reference_chat reference_chat.cpp)
target_link_libraries(reference_chat PRIVATE llama-common llama)
target_compile_features(reference_chat PRIVATE cxx_std_17)
