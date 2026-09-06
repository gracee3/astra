import unittest

from workflow_assertions import approximately, circularly_approximately, normalize_parity


class WorkflowAssertionsTest(unittest.TestCase):
    def test_approximate_and_circular_boundaries(self) -> None:
        approximately(2.28193, 2.28, 0.01)
        circularly_approximately(359.99, 0.01, 0.03)
        with self.assertRaises(AssertionError):
            circularly_approximately(359.0, 1.0, 1.5)

    def test_normalization_removes_generated_identity_and_trace_noise(self) -> None:
        left = {"projection": 4, "resource_id": "a", "points": [{"id": "sun", "x": 1}]}
        right = {"projection": 99, "resource_id": "b", "points": [{"x": 1, "id": "sun"}]}
        self.assertEqual(normalize_parity(left), normalize_parity(right))

    def test_normalization_preserves_alias_relationships_and_order(self) -> None:
        source = {"charts": [{"instance_id": "a", "name": "Inner"}, {"instance_id": "b", "name": "Outer"}], "slots": [{"chart": "a"}, {"chart": "b"}], "revision": 2}
        renamed = {"charts": [{"instance_id": "x", "name": "Inner"}, {"instance_id": "y", "name": "Outer"}], "slots": [{"chart": "x"}, {"chart": "y"}], "revision": 2}
        self.assertEqual(normalize_parity(source), normalize_parity(renamed))
        renamed["slots"].reverse()
        self.assertNotEqual(normalize_parity(source), normalize_parity(renamed))
        renamed["slots"].reverse()
        renamed["revision"] = 3
        self.assertNotEqual(normalize_parity(source), normalize_parity(renamed))


if __name__ == "__main__":
    unittest.main()
