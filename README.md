# When does learned routing beat random routing at the same cost, and when doesn't it?

**No clear win.** A small classifier chose which questions deserved a more expensive AI model. It gained **1.74 percentage points** over random assignment at the same simulated cost. The **95% confidence interval ran from −1.39 to +4.75 points**, so a loss is plausible. [Held-out results](docs/results.md)

On [159 previously unseen prompts](docs/results.md), both strategies spent exactly 73 premium calls. Random means the average over all assignments with that mix. The learned strategy did worse on the small technical and writing subsets and at a [lower threshold](docs/results.md). Those comparisons are exploratory.

- **Recorded real-model data.** [AlpacaEval](docs/data.md) supplies automated judgments of GPT-4o mini and GPT-4o answers against a shared reference. Quality is mean judge score. The judge may favor style and length. This is not a correctness test.
- **Simulated cost.** The [offline replay](offline/evaluate.py) assigns a fixed price per call and disables caching. It compares a length rule, the classifier, random routing, each tier alone and an oracle that sees the outcomes. The classifier [beat the rule on validation](models/validation.json).
- **Live measurements.** The [local demo](web/demo.spec.ts) times gateway requests with simulated providers and per-token prices. It shows cache savings separately. It cannot measure real provider speed or quality.

## Try it locally

From the repository root on Linux with current stable Rust, a C compiler, Node.js 24 and npm, run

```sh
./demo
```

The first build downloads dependencies and can take several minutes. No provider key is needed. Open the printed loopback URL, enter the temporary sign-in code from the same terminal and click **Run sample traffic**. Select a row marked **hit** to see a reused answer and zero provider attempts. Compare it with a **miss**. Stop with Ctrl+C. [Demo test](web/demo.spec.ts) · [Cache and isolation tests](tests/api.rs)

## Reproduce the result

Install [uv](https://docs.astral.sh/uv/) and run

```sh
./reproduce
```

This downloads checksum-pinned judgments, trains offline, writes ONNX and [validation scores](models/validation.json), then regenerates the [full report](docs/results.md). Read the [noncommercial data terms and split protocol](docs/data.md) first. Keep the demo and research artifacts for noncommercial study. For all checks, install Chromium and run `./verify` after the demo build. [CI](.github/workflows/checks.yml)

## Request path

```text
OpenAI-style client → Axum → tenant check → rule or ONNX → exact cache
                                                             ↓ miss
React dashboard ← SQLite metadata ← JSON or SSE ← mock mini / pro
```

The gateway serves the dashboard. Python stays offline. Use the [API subset and configuration](docs/api.md) to pin a tier, bypass the cache or simulate a failed stream. See [gateway tests](tests/api.rs), [Python/Rust parity](src/policy.rs) and [tradeoffs including LiteLLM and RouteLLM](docs/design-decisions.md). The optional real provider adapter is omitted.
