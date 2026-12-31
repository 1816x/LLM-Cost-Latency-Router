# Local HTTP contract

GET /health returns plain ok. All model endpoints require Authorization with a Bearer key. Set ROUTER_KEYS to a JSON object mapping secret strings to stable opaque tenant labels. Never use personal information as labels. Configure BIND (loopback port 3000 by default) and CONFIG (default config.json) on the server. Use TLS at the perimeter.

GET /v1/models lists concrete model IDs. POST /v1/chat/completions accepts a JSON object up to 64 KiB.

- model is required. Use auto for routing with fallback or pin cheap, premium or a listed ID for retries within one model.
- messages is a nonempty ordered array of role (user, assistant or system) and nonblank content (string).
- stream defaults to false. True returns SSE data frames, stop and [DONE]. A terminal error frame replaces stop and [DONE] on interruption.
- temperature defaults to zero and ranges from zero to two. Mocks produce fixed text at every setting.

Other fields, including tools, tenant, provider URLs and max_tokens, fail validation. No multimodal, batch or streaming usage support. Mock usage counts whitespace words. Model latency and timeout apply per token. Fault options are none, fail, fail_once (first attempt per tier), timeout and mid_stream (second token). Retries apply before the first token. A global deadline caps generation. No detached producer runs after cancellation.

Each routed response (including provider failures) exposes X-Route-Initial, X-Route-Model (final attempt), X-Route-Score, X-Route-Reason, X-Route-Threshold, X-Route-Version, X-Fallback and X-Attempts. A forced or unavailable score uses zero as a sentinel. The classifier uses the final message only. Its score estimates the direction of a judge advantage under advantage-weighted training. It is uncalibrated. Within uncertainty of the threshold or on inference failure the safe tier wins. Set classifier to false and threshold to 0.5 to use the validated length baseline.

Set bypass_cache to true to skip both reads and writes. X-Cache is hit, miss or bypass. Only complete, temperature-zero, first-tier successes are inserted. The in-memory FIFO key hashes the authenticated tenant, resolved model ID, ordered typed messages, temperature and stream flag. Parsing normalizes JSON escapes, key order and defaults while preserving content whitespace. No approximate matching. Set cache_entries to zero to disable. Entries expire on lookup and never survive a restart.

GET /api/recent is an authenticated dashboard endpoint. It returns up to 100 routed events for the current key's tenant sorted by completion, including provider failures and cancellations. Validation and admission errors have no model decision. Counts are for this window only. SQLite retains the latest 500 rows per tenant in ROUTER_DB (default router.db). Serve the static shell from web/dist.

All costs here are simulated. Multiply whitespace input words plus generated mock pieces by the final tier's price per million. Hits cost zero. Savings use the same price for the avoided call. The premium comparison reprices the same token counts without cache. Retry fees are excluded. Overhead is handler elapsed time less provider waits, including request parsing and stream scheduling. It excludes SQLite persistence, network round trips and browser rendering.

The demo sets a private file creation mask. Standalone operators should use a private database directory and ensure an existing database and its WAL and shared-memory files are accessible only to the gateway user. The demo does not change permissions on existing files.
