"""Cache-free replay. Fixed per-call units isolate mix from response length."""

import re
from pathlib import Path

import numpy as np
from train import MARGIN, train


def category(prompt: str) -> str:
    for label, terms in [
        (
            "technical",
            r"code|program|python|function|algorithm|math|calculate|equation",
        ),
        ("writing", r"write|draft|poem|story|letter|email|rewrite"),
        ("explanation", r"why|how|explain|describe|compare|what"),
    ]:
        if re.search(r"\b(" + terms + r")\b", prompt.lower()):
            return label
    return "other"


def estimates(y: np.ndarray, pick: np.ndarray, weights: np.ndarray) -> np.ndarray:
    cheap = y[:, 0]
    gain = y[:, 1] - cheap
    share = weights @ pick
    quality = weights @ (cheap + pick * gain)
    random = weights @ cheap + share * (weights @ gain)
    return np.array([1 + 9 * share, quality, random, quality - random])


def summary(vals: np.ndarray) -> str:
    lo, hi = np.quantile(vals[1:], [0.025, 0.975])
    return f"{vals[0]:.4f} [{lo:.4f}, {hi:.4f}]"


def replay(y: np.ndarray, g: np.ndarray, policies: dict) -> list[str]:
    _, idx = np.unique(g, return_inverse=True)
    n = int(idx.max() + 1)
    rng = np.random.default_rng(108)
    w = rng.multinomial(n, np.full(n, 1 / n), size=2000)[:, idx]
    weights = np.vstack([np.ones(len(y)), w])
    weights /= weights.sum(axis=1, keepdims=True)
    lines = [
        "Policy | Pro calls | Cost units | Quality | Matched random | Difference",
        "---|---:|---:|---:|---:|---:",
    ]
    for label, pick in policies.items():
        k = int(sum(pick))
        row = estimates(y, pick, weights)
        lines.append(f"{label} | {k} | " + " | ".join(map(summary, row)))
    return lines


def main() -> None:
    prompts, g, t, y, rules, model, x, cut = train()
    scores = model.predict_proba(x[t])[:, 1]
    y = y[t]
    g = g[t]
    cats = np.array([category(prompts[i]) for i in t])
    policies = {
        "cheap": np.zeros(len(t)),
        "premium": np.ones(len(t)),
        "rules": rules[t] >= 0.5,
        "classifier": scores >= cut - MARGIN,
    }
    for th in [0.4, 0.5, 0.6, 0.7, 0.8, 0.9]:
        policies[f"classifier {th:.1f}"] = scores >= th - MARGIN
    gain = y[:, 1] - y[:, 0]
    oracle = np.zeros(len(t))
    oracle[np.argsort(-gain)[: sum(policies["classifier"])]] = 1
    policies.update(
        {"oracle at classifier mix": oracle, "oracle unconstrained": gain > 0}
    )
    lines = [
        "# Held-out replay",
        "",
        "Recorded real-model data from [AlpacaEval](data.md). Quality is mean judge score. Simulated costs are mean units per call (1 mini, 10 pro). No cache. Each random column is the exact expectation over assignments with the same number of pro calls in that row and subset. Differences are policy minus random.",
        "",
        "Intervals are percentile 95% intervals from 2,000 paired cluster bootstrap samples, recomputing the mix each time. They condition on the fitted policy and exclude judge and training uncertainty. Category slices use the first matching task keyword in offline/evaluate.py. They and the threshold sweep are exploratory without multiplicity adjustment. The primary classifier row uses the frozen validation threshold and premium uncertainty band.",
        "",
        f"## All {len(t)} prompts in {len(set(g))} groups",
        "",
        *replay(y, g, policies),
    ]
    for cat in sorted(set(cats)):
        mask = cats == cat
        lines.extend(
            [
                "",
                f"## {cat} ({sum(mask)})",
                "",
                *replay(
                    y[mask],
                    g[mask],
                    {
                        k: v[mask]
                        for k, v in policies.items()
                        if k in ("cheap", "premium", "rules", "classifier")
                    },
                ),
            ]
        )
    Path("docs/results.md").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
