import unittest

import numpy as np
from evaluate import estimates


class Evaluation(unittest.TestCase):
    def test_mix(self):
        outcomes = np.array([[0.3, 0.5], [0.9, 0.6]])
        row = estimates(outcomes, np.array([True, False]), np.array([[0.5, 0.5]]))
        np.testing.assert_allclose(row[:, 0], [5.5, 0.7, 0.575, 0.125])
