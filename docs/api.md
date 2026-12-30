# Local HTTP contract

GET /health returns plain ok. All model endpoints require Authorization with a Bearer key. Set ROUTER_KEYS to a JSON object mapping secret strings to stable opaque tenant labels. Never use personal information as labels. Configure BIND (loopback port 3000 by default) and CONFIG (default config.json) on the server. Use TLS at the perimeter.

GET /v1/models lists concrete model IDs. POST /v1/chat/completions accepts a JSON object up to 64 KiB.

- model is required. Use auto for routing with fallback or pin cheap, premium or a listed ID for retries within one model.
- messages is a nonempty ordered array of role (user, assistant or system) and nonblank content (string).
- stream defaults to false. True returns SSE data frames, stop and [DONE]. A terminal error frame replaces stop and [DONE] on interruption.
- temperature defaults to zero and ranges from zero to two. Mocks produce fixed text at every setting.

Other fields, including tools, tenant, provider URLs and max_tokens, fail validation. No multimodal, batch or streaming usage support. Mock usage counts whitespace words. Model latency and timeout apply per token. Fault options are none, fail, fail_once (first attempt per tier), timeout and mid_stream (second token). Retries apply before the first token. A global deadline caps generation. No detached producer runs after cancellation.
