"""Noncommercial AlpacaEval research. Never print or persist examples outside data/."""

import hashlib
import json
import re
import urllib.request
from pathlib import Path

import numpy as np
import onnx
from onnx import TensorProto, helper, numpy_helper
from scipy.sparse.csgraph import connected_components
from sklearn.feature_extraction.text import TfidfVectorizer
from sklearn.linear_model import LogisticRegression
from sklearn.model_selection import GroupShuffleSplit

REV = "cd543a149df89434d8a54582c0151c0b945c3d20"
FILES = {
    "gpt-4o-mini-2024-07-18": "07951c3b8b530f7364715dd8eda89da137eb5836b7f0ec76b1b82ec275f8fba8",
    "gpt-4o-2024-05-13": "f9db1a0f12d0365b534a0ba6b4741c81bbd016ccde4a7791d525c027883d5a77",
}
JUDGE = "weighted_alpaca_eval_gpt4_turbo"
WORDS = [
    "write",
    "explain",
    "why",
    "how",
    "code",
    "list",
    "summar",
    "compare",
    "what",
    "please",
    "story",
    "translate",
]
MARGIN = 0.005
FIXTURES = [
    "Hi",
    "How to write Python code?\nExplain 123.",
    "é猫" * 60,
    "List, compare and summarize!",
]


def load(name: str) -> dict:
    p = Path("data") / (name + ".json")
    p.parent.mkdir(exist_ok=True)
    if not p.exists():
        url = f"https://raw.githubusercontent.com/tatsu-lab/alpaca_eval/{REV}/results/{name}/{JUDGE}/annotations.json"
        with urllib.request.urlopen(url, timeout=60) as response:
            raw = response.read()
        if hashlib.sha256(raw).hexdigest() != FILES[name]:
            raise ValueError("bad download")
        p.write_bytes(raw)
    raw = p.read_bytes()
    if hashlib.sha256(raw).hexdigest() != FILES[name]:
        raise ValueError("bad checksum")
    rows = json.loads(raw)
    result = {r["instruction"]: r for r in rows}
    assert len(result) == len(rows) == 805
    for r in rows:
        assert (
            r["generator_2"] == name
            and r["generator_1"] == "gpt4_1106_preview"
            and r["annotator"] == JUDGE
        )
        assert 1 <= r["preference"] <= 2 and isinstance(r["output_2"], str)
    return result


def features(prompt: str) -> list[float]:
    b = prompt.encode().lower()
    return [
        min(len(b), 2000) / 200,
        min(b.count(b"?"), 5),
        min(b.count(b"\n"), 10),
        min(sum(48 <= x <= 57 for x in b), 20) / 5,
        *[float(w.encode() in b) for w in WORDS],
    ]


def groups(prompts: list[str]) -> np.ndarray:
    norm = [
        re.sub(r"[\W_]+", " ", re.sub(r"\d+", "0", p.casefold())).strip() or "empty"
        for p in prompts
    ]
    x = TfidfVectorizer(analyzer="char_wb", ngram_range=(3, 5)).fit_transform(norm)
    return connected_components((x @ x.T) >= 0.8, directed=False)[1]


def dataset() -> tuple:
    a, b = map(load, FILES)
    assert a.keys() == b.keys()
    ps = sorted(a)
    assert all(a[p][k] == b[p][k] for p in ps for k in ("output_1", "dataset"))
    g = groups(ps)

    def cut(idx: np.ndarray, size: float) -> tuple:
        left, right = next(
            GroupShuffleSplit(n_splits=1, test_size=size, random_state=42).split(
                idx, groups=g[idx]
            )
        )
        return idx[left], idx[right]

    dev, test = cut(np.arange(len(ps)), 0.2)
    train, val = cut(dev, 0.25)
    y = np.array([[a[p]["preference"] - 1, b[p]["preference"] - 1] for p in ps])
    return ps, g, train, val, test, y


def export(model: LogisticRegression) -> None:
    def tensor(name: str, n: int):
        return helper.make_tensor_value_info(name, TensorProto.FLOAT, [1, n])

    w = model.coef_.T.astype("float32")
    bias = model.intercept_.astype("float32")
    graph = helper.make_graph(
        [
            helper.make_node("Gemm", ["x", "w", "b"], ["z"]),
            helper.make_node("Sigmoid", ["z"], ["p"]),
        ],
        "premium",
        [tensor("x", len(w))],
        [tensor("p", 1)],
        [numpy_helper.from_array(w, "w"), numpy_helper.from_array(bias, "b")],
    )
    m = helper.make_model(
        graph, opset_imports=[helper.make_opsetid("", 13)], ir_version=8
    )
    onnx.checker.check_model(m)
    onnx.save(m, "models/candidate.onnx")


def train() -> tuple:
    ps, g, t, v, test, y = dataset()
    x = np.array(list(map(features, ps)))
    rules = np.minimum(x[:, 0] / 1.2, 1.0)
    delta = y[t, 1] - y[t, 0]
    model = LogisticRegression(C=1, max_iter=500).fit(
        x[t], delta > 0, sample_weight=abs(delta)
    )
    k = int(sum(rules[v] >= 0.5))
    scores = model.predict_proba(x[v])[:, 1]
    ordered = sorted(scores, reverse=True)
    threshold = float((ordered[k - 1] + ordered[k]) / 2 + MARGIN)
    mask = scores >= threshold - MARGIN
    baseline = y[v, (rules[v] >= 0.5).astype(int)].mean()
    candidate = y[v, mask.astype(int)].mean()
    accepted = bool(mask.sum() == k and candidate > baseline)
    report = {
        "train": len(t),
        "validation": len(v),
        "test": len(test),
        "premium": k,
        "rules": float(baseline),
        "classifier": float(candidate),
        "accepted": accepted,
        "threshold": threshold,
    }
    Path("models/validation.json").write_text(json.dumps(report, indent=2) + "\n")
    export(model)
    fixtures = list(
        zip(
            FIXTURES,
            model.predict_proba(list(map(features, FIXTURES)))[:, 1].tolist(),
            strict=True,
        )
    )
    Path("models/parity.json").write_text(json.dumps(fixtures, indent=2) + "\n")
    print(report)
    return ps, g, test, y, rules, model, x, threshold


if __name__ == "__main__":
    train()
