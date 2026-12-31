import hashlib
import json
import math
import unittest
from pathlib import Path

import numpy as np
from onnx.reference import ReferenceEvaluator
from train import MARGIN, dataset, features, groups


class Training(unittest.TestCase):
    def test_clusters(self):
        g = groups(
            ["What is 23?", "WHAT is 75!", "another question", "another question."]
        )
        self.assertEqual(g[0], g[1])
        self.assertEqual(g[2], g[3])
        self.assertNotEqual(g[0], g[2])

    def test_export(self):
        model = ReferenceEvaluator("models/candidate.onnx")
        for prompt, expected in json.loads(Path("models/parity.json").read_text()):
            out = model.run(None, {"x": np.array([features(prompt)], dtype=np.float32)})
            assert isinstance(out, list)
            self.assertAlmostEqual(float(out[0][0, 0]), expected, places=6)

    def test_selection(self):
        report = json.loads(Path("models/validation.json").read_text())
        cfg = json.loads(Path("config.json").read_text())
        self.assertEqual(cfg["classifier"], report["accepted"])
        self.assertGreater(report["classifier"], report["rules"])
        self.assertTrue(
            math.isclose(
                cfg["threshold"], report["threshold"], rel_tol=0.0, abs_tol=1e-12
            )
        )
        self.assertEqual(cfg["safe"], "premium")
        self.assertEqual(cfg["uncertainty"], MARGIN)

    def test_deployed_routes_and_budget(self):
        # Sorted-prompt decision mask from the original held-out replay (5a7dc97).
        # Guard every decision, including swaps that preserve the total spend.
        prompts, _, _, val, test, _ = dataset()
        cfg = json.loads(Path("config.json").read_text())
        report = json.loads(Path("models/validation.json").read_text())
        model = ReferenceEvaluator("models/candidate.onnx")
        scores = []
        for prompt in prompts:
            out = model.run(None, {"x": np.array([features(prompt)], dtype=np.float32)})
            assert isinstance(out, list)
            scores.append(float(out[0][0, 0]))
        p = np.asarray(scores)
        deployed = (p > cfg["threshold"]) | (
            abs(p - cfg["threshold"]) <= cfg["uncertainty"]
        )
        np.testing.assert_array_equal(deployed, p >= report["threshold"] - MARGIN)
        self.assertEqual(
            hashlib.sha256(deployed.tobytes()).hexdigest(),
            "a3b695b4766e911e080371100b8718dfa42582bdbb8ed2975e86c5dade41744e",
        )
        self.assertEqual(int(deployed[val].sum()), report["premium"])
        self.assertEqual((len(val), int(deployed[val].sum())), (171, 77))
        self.assertEqual((len(test), int(deployed[test].sum())), (159, 73))
