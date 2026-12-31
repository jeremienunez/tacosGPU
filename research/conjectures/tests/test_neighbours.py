import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import numpy as np

import corpus
import neighbours


def passage(pid, path, text):
    return corpus.Passage(pid, path, "", text)


class NearestTest(unittest.TestCase):
    def test_orders_by_similarity_and_breaks_ties_by_id(self):
        passages = [
            passage("p_c", "c.md", "c"),
            passage("p_b", "b.md", "b"),
            passage("p_a", "a.md", "a"),
            passage("p_d", "d.md", "d"),
        ]
        vectors = np.array([
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.6, 0.8, 0.0],
        ])
        leaves = [{"id": "leaf-1"}]
        leaf_vectors = np.array([[1.0, 0.0, 0.0]])
        rows = neighbours.nearest(
            leaves, leaf_vectors, passages, vectors, count=4
        )
        self.assertEqual([row[0] for row in rows], ["leaf-1"] * 4)
        self.assertEqual([row[1] for row in rows], [1, 2, 3, 4])
        self.assertEqual(
            [row[3].id for row in rows],
            ["p_a", "p_b", "p_d", "p_c"],
        )
        self.assertEqual([row[2] for row in rows], [1.0, 1.0, 0.6, 0.0])


class UncoveredTest(unittest.TestCase):
    def test_filters_and_puts_farthest_first(self):
        passages = [
            passage("far", "notes/far.md", "latency 9.5 and 10.5 ms"),
            passage("few", "notes/few.md", "only 5.5 ms"),
            passage("whole", "notes/whole.md", "run 51967101021 on 2026-12-27, 24 and 26 ms"),
            passage("no-unit", "notes/no-unit.md", "ratios 1.5 and 2.5"),
            passage("changelog", "CHANGELOG.md", "1.5 ms then 2.5 ms"),
            passage("todo", "TODO.md", "3.5 ms then 4.5 ms"),
            passage("review", "icm/runs/x/03-validation.check.md", "5.5 ms then 6.5 ms"),
            passage("near", "docs/near.md", "latency 11.5 and 12.5 ms"),
        ]
        vectors = np.array([[0.0, 0.0, 1.0]] * 7 + [[1.0, 0.0, 0.0]])
        leaves = [{"id": "leaf-a"}]
        leaf_vectors = np.array([[1.0, 0.0, 0.0]])
        rows = neighbours.uncovered(
            leaves, leaf_vectors, passages, vectors, count=10
        )
        self.assertEqual([row[2].id for row in rows], ["far", "near"])
        self.assertEqual([row[1] for row in rows], ["leaf-a", "leaf-a"])
        self.assertEqual([row[0] for row in rows], [0.0, 1.0])


class TensionsTest(unittest.TestCase):
    def test_keeps_close_pair_with_numbers_on_both_sides(self):
        a = passage("a", "a.md", "1.5 ms and 2.5 ms")
        b = passage("b", "b.md", "2.5 ms and 3.5 ms")
        vectors = np.array([
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        ])
        rows = neighbours.tensions([a, b], vectors, floor=0.80)
        self.assertEqual(len(rows), 1)
        sim, left, right, only_a, only_b = rows[0]
        self.assertEqual(sim, 1.0)
        self.assertEqual((left.id, right.id), ("a", "b"))
        self.assertEqual(only_a, ("1.5",))
        self.assertEqual(only_b, ("3.5",))

    def test_drops_same_page_subset_and_below_floor(self):
        same = [
            passage("c", "same.md", "4.5 ms and 5.5 ms"),
            passage("d", "same.md", "5.5 ms and 6.5 ms"),
        ]
        same_vectors = np.array([
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        ])
        self.assertEqual(
            neighbours.tensions(same, same_vectors, floor=0.80), []
        )

        subset = [
            passage("e", "e.md", "7.5 ms and 8.5 ms"),
            passage("f", "f.md", "7.5 ms, 8.5 ms and 9.5 ms"),
        ]
        subset_vectors = np.array([
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        ])
        self.assertEqual(
            neighbours.tensions(subset, subset_vectors, floor=0.80), []
        )

        far = [
            passage("g", "g.md", "10.5 ms and 11.5 ms"),
            passage("h", "h.md", "11.5 ms and 12.5 ms"),
        ]
        far_vectors = np.array([
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        ])
        self.assertEqual(
            neighbours.tensions(far, far_vectors, floor=0.80), []
        )

        apart = [
            passage("i", "i.md", "13.5 ms and 14.5 ms"),
            passage("j", "j.md", "15.5 ms and 16.5 ms"),
        ]
        self.assertEqual(
            neighbours.tensions(apart, same_vectors, floor=0.80), [],
            "no shared figure: the two passages do not restate one measurement",
        )


class TensionsBlockTest(unittest.TestCase):
    def test_block_size_does_not_change_rows(self):
        passages = [
            passage("q1", "a.md", "1.5 ms and 2.5 ms"),
            passage("q2", "b.md", "2.5 ms and 3.5 ms"),
            passage("q3", "c.md", "3.5 ms and 4.5 ms"),
            passage("q4", "d.md", "4.5 ms and 5.5 ms"),
        ]
        vectors = np.array([
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ])
        one = neighbours.tensions(passages, vectors, floor=0.80, block=1)
        many = neighbours.tensions(passages, vectors, floor=0.80, block=512)
        self.assertEqual(one, many)
        self.assertEqual(len(one), 2)


class ExcerptTest(unittest.TestCase):
    def test_collapses_white_space_and_cuts(self):
        self.assertEqual(
            neighbours.excerpt("  one \n\t two   three  ", 80),
            "one two three",
        )
        self.assertEqual(neighbours.excerpt("one two three", 7), "one two…")
        self.assertEqual(neighbours.excerpt("one two", 7), "one two")


if __name__ == "__main__":
    unittest.main()
