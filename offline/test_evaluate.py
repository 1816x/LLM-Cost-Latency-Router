import unittest

import numpy as np
from evaluate import estimates, oracle_estimates


class Evaluation(unittest.TestCase):
    def test_mix(self):
        outcomes = np.array([[0.3, 0.5], [0.9, 0.6]])
        row = estimates(outcomes, np.array([True, False]), np.array([[0.5, 0.5]]))
        np.testing.assert_allclose(row[:, 0], [5.5, 0.7, 0.575, 0.125])

    def test_oracle_reallocates_within_each_draw(self):
        outcomes = np.array([[0.1, 0.8], [0.2, 0.5], [0.4, 0.3]])
        route = np.array([False, True, False])
        weights = np.array([[0.25, 0.5, 0.25], [0.75, 0.25, 0], [0.5, 0, 0.5]])
        oracle = oracle_estimates(outcomes, route, weights)
        random = estimates(outcomes, route, weights)
        np.testing.assert_array_equal(oracle[[0, 2]], random[[0, 2]])
        np.testing.assert_allclose(oracle[1], [0.475, 0.3, 0.25])
