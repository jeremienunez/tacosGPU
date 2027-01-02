#!/usr/bin/env bash
# What is written apart from the engine, in Python: the committed records, the scripts that write
# them again, and the tests of these scripts. No real model is fetched or computed.
set -euo pipefail
cd "$(dirname "$0")/.."
ci/side-by-side.sh <<'CHECKS'
python3 scripts/tests/test_generation.py
python3 scripts/tests/test_native_generation.py
python3 scripts/tests/test_profile_summary.py
python3 scripts/check_oracle.py
python3 scripts/tests/test_fetch_pinned_model.py
python3 scripts/tests/test_fetch_reference_reader.py
python3 scripts/tests/test_fetch_reference_runtime.py
python3 scripts/tests/test_reference_outputs.py
python3 scripts/tests/test_reference_upstream.py
python3 scripts/model_memory.py --check fixtures/bonsai-1.7b/memory_plan.tsv
python3 scripts/tests/test_model_memory.py
python3 scripts/operator_oracle.py --check fixtures/operators/row_operators.tsv
python3 scripts/tests/test_operator_oracle.py
python3 scripts/position_oracle.py --check fixtures/positions/rotary_positions.tsv
python3 scripts/tests/test_position_oracle.py
python3 scripts/attention_oracle.py --check fixtures/attention/grouped_attention.tsv
python3 scripts/tests/test_attention_oracle.py
python3 scripts/model_configuration.py --check fixtures/bonsai-1.7b/configuration.tsv
python3 scripts/model_configuration.py --manifest fixtures/configuration/small_manifest.tsv --check fixtures/configuration/small_model.tsv
python3 scripts/tests/test_model_configuration.py
python3 scripts/kv_oracle.py --check fixtures/kv
scripts/check_gpu_records.sh
python3 scripts/tests/test_native_requests.py
python3 scripts/model_weights.py --check fixtures/weights/small_weights.tsv
python3 scripts/tests/test_model_weights.py
python3 scripts/tests/test_block_reference.py
python3 scripts/tests/test_session_reference.py
python3 scripts/tests/test_model_text_commands.py
python3 scripts/tokenizer_table.py --check
python3 scripts/tests/test_tokenizer_table.py
python3 scripts/tests/test_reference_classes.py
python3 scripts/tests/test_reference_tokens.py
python3 scripts/tests/test_reference_pieces.py
python3 scripts/tests/test_reference_chat.py
python3 scripts/tests/test_reference_thinking.py
python3 scripts/text_fingerprints.py --check fixtures/text/fingerprints.tsv
python3 scripts/tests/test_text_fingerprints.py
CHECKS
