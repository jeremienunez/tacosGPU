# TG-011 · Resident Bonsai decoder

Replace the per-projection bridge on the generation branch. PO US-09,
NFR-02/06/11, W02/W05/W08 and the desktop part of W03. Preserve the
pinned GGUF check, plain tokenization, CPU fallback, 512 slots, greedy
choice, EOS, cancellation and repeated independent requests. Keep
activations, KV and token selection on GPU. Bound allocations and return
only selected IDs in batches. Measure the same public 15 + 128 case as
the previous path and BitGPU on physical PC adapters. Require 128 matching
IDs for a strict comparison. No ARM or cloud acceptance in this slice.
