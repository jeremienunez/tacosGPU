"""Embed passages and conjectures with Voyage contextual embeddings and cache the vectors."""
import argparse
import os
import sys
import time
from pathlib import Path

import numpy as np
import requests

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import corpus  # noqa: E402
import records  # noqa: E402
import tree  # noqa: E402
from batching import (BATCH_CHUNKS, BATCH_LISTS, BATCH_TOKENS, DIMENSION, MODEL,  # noqa: E402,F401
                      PART_CHUNKS, PART_TOKENS, batches, name_of, parts, tokens)

URL = "https://api.voyageai.com/v1/contextualizedembeddings"
CACHE = records.REPO / "artifacts" / "conjectures" / "vectors"


def _unit(array):
    array = np.asarray(array, dtype=np.float32)
    norm = np.linalg.norm(array, axis=1, keepdims=True)
    return (array / np.where(norm == 0, 1.0, norm)).astype(np.float32)


def _save(name, array):
    CACHE.mkdir(parents=True, exist_ok=True)
    tmp = CACHE / (name + ".tmp")
    with open(tmp, "wb") as handle:
        np.save(handle, np.asarray(array, dtype=np.float32))
    tmp.replace(CACHE / (name + ".npy"))


def request(inputs, input_type, key, post=requests.post, wait=time.sleep):
    """Return the row arrays and total token count of one embedding request."""
    body = {"inputs": inputs, "model": MODEL, "input_type": input_type,
            "output_dimension": DIMENSION}
    headers = {"Authorization": "Bearer " + key}
    delays = (5, 15, 45)
    for attempt in range(4):
        answer = post(URL, headers=headers, json=body, timeout=120)
        status = answer.status_code
        if status == 200:
            break
        if (status == 429 or status >= 500) and attempt < len(delays):
            wait(delays[attempt])
            continue
        raise RuntimeError(f"the service answered {status}: {getattr(answer, 'text', '')[:300]}")
    data = answer.json()
    outputs = [None] * len(inputs)
    for document in data.get("data") or ():
        rows = [None] * len(inputs[document["index"]])
        for item in document.get("data") or ():
            rows[item["index"]] = item["embedding"]
        if any(row is None for row in rows):
            raise RuntimeError("the answer lacks a document or a chunk")
        outputs[document["index"]] = np.asarray(rows, dtype=np.float32)
    if any(array is None for array in outputs):
        raise RuntimeError("the answer lacks a document or a chunk")
    return outputs, int(data["usage"]["total_tokens"])


def _print_report(number, inner_lists, total_tokens):
    print(f"request {number}: {inner_lists} inner lists, {total_tokens} tokens")


def vectors(documents, input_type, send, key=None, report=_print_report, sender=request):
    """Return one vector array per document, using the cache when a part is known."""
    layout, unique = [], {}
    for document in documents:
        names = []
        for part in parts(document):
            name = name_of(part, input_type)
            names.append(name)
            unique.setdefault(name, part)
        layout.append(names)
    store, missing, missing_parts = {}, [], []
    for name, part in unique.items():
        path = CACHE / (name + ".npy")
        if path.exists():
            store[name] = np.asarray(np.load(path), dtype=np.float32)
        else:
            missing.append(name)
            missing_parts.append(part)
    if missing and not send:
        raise LookupError(f"{len(missing)} parts missing from the cache; "
                          "run python3 research/conjectures/embed.py")
    if missing:
        for number, batch in enumerate(batches(missing_parts), 1):
            arrays, total = sender(batch, input_type, key)
            for part, array in zip(batch, arrays):
                name = name_of(part, input_type)
                array = _unit(array)
                _save(name, array)
                store[name] = array
            report(number, len(batch), total)
    return [_flat([store[name] for name in names]) for names in layout]


def _passage_data(also):
    pages = corpus.read(also)
    passages = [passage for page in pages.values() for passage in page]
    documents = [[passage.text for passage in page] for page in pages.values()]
    return passages, documents


def _flat(arrays):
    return np.vstack(arrays).astype(np.float32) if arrays else np.empty((0, DIMENSION), dtype=np.float32)


def passages_and_vectors(also=(), send=False, key=None):
    """Return the passage list and the flat array of their vectors."""
    passages, documents = _passage_data(also)
    return passages, _flat(vectors(documents, "document", send, key))


def _conjecture_data():
    leaves = [node for node in tree.load() if node["kind"] == "leaf"]
    documents = [[node["statement"] + " " + node["forbids"]] for node in leaves]
    return leaves, documents


def conjectures_and_vectors(send=False, key=None):
    """Return the conjecture leaves and the flat array of their vectors."""
    leaves, documents = _conjecture_data()
    return leaves, _flat(vectors(documents, "query", send, key))


def _survey_docs(docs, kind):
    count = token_count = cached = 0
    missing = {}
    for document in docs:
        for part in parts(document):
            count += 1
            token_count += sum(tokens(text) for text in part)
            name = name_of(part, kind)
            if (CACHE / (name + ".npy")).exists():
                cached += 1
            else:
                missing.setdefault(name, part)
    return count, token_count, cached, len(batches(list(missing.values())))


def survey(also=()):
    """Return the counts of pages, parts, passages, tokens, cached parts and requests."""
    passages, passage_docs = _passage_data(also)
    _, query_docs = _conjecture_data()
    a = _survey_docs(passage_docs, "document")
    b = _survey_docs(query_docs, "query")
    return {"pages": len(passage_docs), "parts": a[0] + b[0], "passages": len(passages),
            "tokens": a[1] + b[1], "cached": a[2] + b[2], "requests": a[3] + b[3]}


class _Tally:
    def __init__(self):
        self.requests = self.tokens = 0

    def __call__(self, number, inner_lists, total_tokens):
        self.requests += 1
        self.tokens += total_tokens
        print(f"request {self.requests}: {inner_lists} inner lists, {total_tokens} tokens")


def main(argv=None):
    """Return the exit status of the embedding command."""
    parser = argparse.ArgumentParser(description="Embed passages and conjectures.")
    parser.add_argument("--also", nargs="+", action="extend", default=[], metavar="DIR")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args(argv)
    if args.dry_run:
        for name, value in survey(tuple(args.also)).items():
            print(f"{name}: {value}")
        return 0
    key = os.environ.get("VOYAGE_API_KEY")
    if not key:
        print("VOYAGE_API_KEY is not set", file=sys.stderr)
        return 2
    tally = _Tally()
    _, passage_docs = _passage_data(tuple(args.also))
    vectors(passage_docs, "document", True, key, report=tally)
    _, query_docs = _conjecture_data()
    vectors(query_docs, "query", True, key, report=tally)
    on_disk = sum(int(np.load(path, mmap_mode="r").shape[0]) for path in sorted(CACHE.glob("*.npy")))
    print(f"requests sent: {tally.requests}")
    print(f"total tokens: {tally.tokens}")
    print(f"vectors on disk: {on_disk}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
