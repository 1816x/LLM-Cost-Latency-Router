import json
import unittest
from pathlib import Path

import numpy as np
from onnx.reference import ReferenceEvaluator
from train import MARGIN, features, groups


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
        self.assertEqual(cfg["threshold"], report["threshold"])
        self.assertEqual(cfg["safe"], "premium")
        self.assertEqual(cfg["uncertainty"], MARGIN)
