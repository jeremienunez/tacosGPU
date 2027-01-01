// The place of the text after a batch: one step for each of its tokens, all known ones. Nothing
// else of the words moves.

struct Tokens { place: u32 }

@group(0) @binding(0) var<storage, read_write> tokens: Tokens;
// The tokens of the batch.
@group(0) @binding(1) var<storage, read> count: u32;

@compute @workgroup_size(1)
fn batch_next() {
  tokens.place += count;
}
