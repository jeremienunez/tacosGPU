"""Split texts into parts and batches for the embedding requests."""
import hashlib

MODEL = "voyage-context-4"
DIMENSION = 1024
PART_TOKENS = 12_000  # the service allows 32,000 real tokens; the estimate undercounts tables
PART_CHUNKS = 1_000
BATCH_LISTS = 200
BATCH_CHUNKS = 8_000
BATCH_TOKENS = 40_000  # the service allows 120,000 real tokens in one request


def tokens(text):
    """Return the estimated token count of one text."""
    return len(text) // 3 + 1


def parts(texts):
    """Return the texts cut into parts that respect the part limits."""
    result, part, count, total = [], [], 0, 0
    for text in texts:
        size = tokens(text)
        if part and (count >= PART_CHUNKS or total + size > PART_TOKENS):
            result.append(part)
            part, count, total = [], 0, 0
        if not part and size > PART_TOKENS:
            raise ValueError(f"one chunk is longer than {PART_TOKENS} estimated tokens")
        part.append(text)
        count += 1
        total += size
    if part:
        result.append(part)
    return result


def batches(parts):
    """Return the parts grouped into batches that respect the batch limits."""
    result, batch, count, total = [], [], 0, 0
    for part in parts:
        chunks = len(part)
        size = sum(tokens(text) for text in part)
        full = len(batch) >= BATCH_LISTS or count + chunks > BATCH_CHUNKS or total + size > BATCH_TOKENS
        if batch and full:
            result.append(batch)
            batch, count, total = [], 0, 0
        batch.append(part)
        count += chunks
        total += size
    if batch:
        result.append(batch)
    return result


def name_of(part, input_type):
    """Return the cache name of one part for one input type."""
    fields = [MODEL, str(DIMENSION), input_type, *part]
    return hashlib.sha256("\x1f".join(fields).encode("utf-8")).hexdigest()[:16]
