import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import numpy as np
import embed


class FakeResponse:
    def __init__(self, status, payload=None):
        self.status_code = status
        self.payload = payload

    def json(self):
        return self.payload


class EmbedTests(unittest.TestCase):
    def setUp(self):
        self.old_cache = embed.CACHE
        self.tmp = tempfile.TemporaryDirectory()
        embed.CACHE = Path(self.tmp.name)

    def tearDown(self):
        embed.CACHE = self.old_cache
        self.tmp.cleanup()

    def check_batches(self, original):
        grouped = embed.batches(original)
        self.assertEqual([part for batch in grouped for part in batch], original)
        for batch in grouped:
            self.assertLessEqual(len(batch), embed.BATCH_LISTS)
            self.assertLessEqual(sum(len(part) for part in batch), embed.BATCH_CHUNKS)
            self.assertLessEqual(
                sum(embed.tokens(text) for part in batch for text in part),
                embed.BATCH_TOKENS,
            )
        return grouped

    def test_parts_keeps_order_and_cuts(self):
        texts = [f"x{i}" for i in range(2500)]
        cut = embed.parts(texts)
        self.assertEqual(
            [len(part) for part in cut],
            [embed.PART_CHUNKS, embed.PART_CHUNKS, 2500 - 2 * embed.PART_CHUNKS],
        )
        self.assertEqual([text for part in cut for text in part], texts)
        long_text = "a" * 3000
        limit = embed.PART_TOKENS // embed.tokens(long_text)
        cut = embed.parts([long_text] * 50)
        self.assertEqual(
            [len(part) for part in cut],
            [limit] * (50 // limit) + ([50 % limit] if 50 % limit else []),
        )
        for part in cut:
            self.assertLessEqual(
                sum(embed.tokens(text) for text in part),
                embed.PART_TOKENS,
            )

    def test_batches_limits_and_order(self):
        parts = [[f"{i}"] for i in range(401)]
        grouped = self.check_batches(parts)
        self.assertEqual(
            [len(batch) for batch in grouped],
            [embed.BATCH_LISTS, embed.BATCH_LISTS, 401 - 2 * embed.BATCH_LISTS],
        )
        parts = [[f"{i}-{j}" for j in range(100)] for i in range(81)]
        grouped = self.check_batches(parts)
        self.assertEqual(
            [sum(len(part) for part in batch) for batch in grouped],
            [embed.BATCH_CHUNKS, 81 * 100 - embed.BATCH_CHUNKS],
        )
        size = embed.tokens(chr(65) * 30000)
        per_batch = embed.BATCH_TOKENS // size
        parts = [[chr(65 + i) * 30000] for i in range(10)]
        grouped = self.check_batches(parts)
        self.assertEqual(
            [len(batch) for batch in grouped],
            [per_batch] * (10 // per_batch) + ([10 % per_batch] if 10 % per_batch else []),
        )

    def test_name_of_depends_on_content_order_and_type(self):
        part = ["alpha", "beta"]
        base = embed.name_of(part, "document")
        self.assertEqual(base, embed.name_of(["alpha", "beta"], "document"))
        self.assertNotEqual(base, embed.name_of(["alpha", "gamma"], "document"))
        self.assertNotEqual(base, embed.name_of(["beta", "alpha"], "document"))
        self.assertNotEqual(base, embed.name_of(part, "query"))
        self.assertEqual(len(base), 16)

    def test_request_orders_rows_and_waits(self):
        inputs = [["a", "b"], ["c"]]
        answer = {
            "data": [
                {"index": 1, "data": [{"index": 0, "embedding": [3.0, 0.0]}]},
                {
                    "index": 0,
                    "data": [
                        {"index": 1, "embedding": [2.0, 0.0]},
                        {"index": 0, "embedding": [1.0, 0.0]},
                    ],
                },
            ],
            "usage": {"total_tokens": 7},
        }
        responses = [FakeResponse(429), FakeResponse(429), FakeResponse(200, answer)]
        waits = []

        def post(url, headers=None, json=None, timeout=None):
            return responses.pop(0)

        def wait(seconds):
            waits.append(seconds)

        result, total = embed.request(inputs, "document", "SECRET", post=post, wait=wait)
        self.assertEqual(waits, [5, 15])
        self.assertEqual(total, 7)
        self.assertTrue(
            np.array_equal(result[0], np.array([[1.0, 0.0], [2.0, 0.0]], dtype=np.float32))
        )
        self.assertTrue(np.array_equal(result[1], np.array([[3.0, 0.0]], dtype=np.float32)))

    def test_request_error_message(self):
        def post_401(url, headers=None, json=None, timeout=None):
            return FakeResponse(401)

        with self.assertRaises(RuntimeError) as caught:
            embed.request([["a"]], "document", "SECRET", post=post_401, wait=lambda seconds: None)
        self.assertIn("401", str(caught.exception))
        self.assertNotIn("SECRET", str(caught.exception))

        responses = [FakeResponse(503) for _ in range(4)]
        waits = []

        def post_503(url, headers=None, json=None, timeout=None):
            return responses.pop(0)

        with self.assertRaises(RuntimeError) as caught:
            embed.request([["a"]], "document", "SECRET", post=post_503, wait=waits.append)
        self.assertIn("503", str(caught.exception))
        self.assertNotIn("SECRET", str(caught.exception))
        self.assertEqual(waits, [5, 15, 45])

    def test_request_missing_chunk_raises(self):
        answer = {
            "data": [{"index": 0, "data": [{"index": 0, "embedding": [1.0, 0.0]}]}],
            "usage": {"total_tokens": 3},
        }

        def post(url, headers=None, json=None, timeout=None):
            return FakeResponse(200, answer)

        with self.assertRaises(RuntimeError) as caught:
            embed.request([["a", "b"]], "document", "SECRET", post=post, wait=lambda seconds: None)
        self.assertEqual(str(caught.exception), "the answer lacks a document or a chunk")

    def test_vectors_sends_once_and_units(self):
        calls = []
        reports = []

        def sender(inputs, input_type, key):
            calls.append((inputs, input_type, key))
            arrays = []
            for part in inputs:
                rows = np.zeros((len(part), embed.DIMENSION), dtype=np.float32)
                for i in range(len(part)):
                    rows[i, i] = 2.0
                arrays.append(rows)
            return arrays, 42

        def report(number, inner_lists, total_tokens):
            reports.append((number, inner_lists, total_tokens))

        documents = [["one", "two"], ["three"]]
        first = embed.vectors(
            documents, "document", True, key="k", report=report, sender=sender
        )
        self.assertEqual(reports, [(1, 2, 42)])
        self.assertEqual(len(calls), 1)
        self.assertEqual(len(list(embed.CACHE.glob("*.npy"))), 2)
        second = embed.vectors(
            documents, "document", False, report=report, sender=sender
        )
        self.assertEqual(len(calls), 1)
        self.assertEqual(len(first), 2)
        for left, right in zip(first, second):
            self.assertTrue(np.array_equal(left, right))
        for array in first:
            norms = np.linalg.norm(array, axis=1)
            self.assertTrue(np.allclose(norms, 1.0))

    def test_vectors_missing_cache_raises(self):
        with self.assertRaises(LookupError) as caught:
            embed.vectors(
                [["text"]],
                "document",
                False,
                report=lambda number, inner_lists, total_tokens: None,
                sender=lambda inputs, input_type, key: ([], 0),
            )
        self.assertIn("1", str(caught.exception))
        self.assertIn("embed.py", str(caught.exception))


if __name__ == "__main__":
    unittest.main()
