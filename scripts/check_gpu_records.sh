#!/usr/bin/env bash
# The records of the plan of a graphics card and of its memory, against the scripts that write
# them without any code of the engine, then the tests of these scripts.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 scripts/gpu_plan.py --contexts 512,1024,2048,4096,8192 --steps 8 --lanes 16 \
  --check fixtures/hybrid/gpu_plan.tsv
python3 scripts/tests/test_gpu_plan.py
python3 scripts/gpu_batch.py --batches 2,8,32 --tokens 2,7,8,9,32 --steps 32 \
  --check fixtures/hybrid/gpu_batch.tsv
python3 scripts/tests/test_gpu_batch.py
python3 scripts/gpu_room.py --prompts 1,1000,100000 --steps 8 --lanes 16 \
  --check crates/tacosgpu-gpu/tests/records/room.tsv
python3 scripts/tests/test_gpu_room.py
