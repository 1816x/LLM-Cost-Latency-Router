# Design decisions

## Deployment and cancellation

One Axum process, a startup-only JSON configuration and a bearer map keep the demo reproducible. Treat the process environment as sensitive. Production would need key rotation, rate limits per tenant, TLS and a reverse proxy with header and idle timeouts. A shared semaphore protects generation, so one tenant can exhaust capacity.

A stream owns its permit and polls the provider directly. Dropping the HTTP body drops pending work. Prefetching one token lets retries and fallback finish before committing HTTP headers. Once a model starts generating, even buffered requests fail closed on interruption. Pinned calls never switch tiers. A mock token is a Rust timer with deterministic text. A remote adapter would need a cancellation-aware parser, billing reconciliation and a durable budget reservation across concurrent calls and restarts.

## Model selection

Length is a transparent comparator. The alternative weights logistic training by the size of the historical score difference so that tiny judge disagreements matter less. Using just byte counts and ASCII substrings keeps serving independent of Python and embeddings, at the expense of multilingual and semantic coverage. The ONNX graph is embedded at build time and evaluated by tract. The threshold is a deployment setting. Changing it changes spending. A validation win only decides which model to try. It gives no guarantee about generalization.

LiteLLM offers broad provider integration and operational controls. RouteLLM already studies strong versus weak routing. This experiment narrows the question to a two-tier decision, a reproducible matched-mix comparison and instrumented mock failure paths. It cannot proxy a real workload by default.

## State and observability

Store metadata only. A bounded channel feeds a single SQLite thread in WAL mode, keeping disk IO out of the async handlers. Metrics are best effort. Saturation or crashes can drop events, so the cost panel is unsuitable for billing. A production setup would expose queue depth, dropped events and independent readiness probes. Partition writes by tenant before considering a network database. Single-process FIFO eviction avoids a second service, with bounded memory for fixed-size mock chunks. A distributed deployment would need global capacity limits and explicit decisions about data residency.

The public shell fetches private rows with a bearer token held in React state. The demo prints a fresh local code to the operator. Keep terminal output private. Reload clears browser access. Restarting rotates demo credentials but keeps the same local demo tenant's history. For multi-user use, configure independent keys and stable labels in the server environment. No cross-origin browser access is required.

The optional paid adapter is outside this demo. There are no outbound provider requests. The experiment uses simulated fixed costs per call to avoid confounding selection with output length. The dashboard's per-token illustration answers a different question. Neither estimates actual bills.

The server waits up to three seconds for the metadata thread to finish after HTTP shutdown. A process kill, a longer SQLite write lock or a full queue can still lose metadata. The health endpoint checks HTTP liveness only. The dashboard keeps the last reading during transient errors and labels it stale.
