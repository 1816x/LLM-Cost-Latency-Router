import { useState, useEffect } from "react";
import { createRoot } from "react-dom/client";
import {
  Waypoints,
  ArrowRight,
  Play,
  LogOut,
  Activity,
  Clock3,
  Layers,
  Database,
  Coins,
  ChevronRight,
  FlaskConical,
} from "lucide-react";
import "./style.css";
type Row = {
  id: string;
  time: number;
  model: string;
  initial: string;
  premium: boolean;
  score: number;
  reason: string;
  threshold: number;
  safe: string;
  uncertainty: number;
  policy: string;
  status: string;
  stream: boolean;
  attempts: number;
  cache: string;
  input: number;
  output: number;
  ms: number;
  provider: number;
  overhead: number;
  cost: number;
  baseline: number;
  saved: number;
};
const dollars = (n: number) => "$" + n.toFixed(6);
const time = (ms: number) => ms.toFixed(ms < 10 ? 2 : 0) + " ms";
function Logo() {
  return (
    <strong className="brand">
      <Waypoints size={26} />
      Relay
    </strong>
  );
}
function App() {
  const [key, login] = useState("");
  const [invalid, setInvalid] = useState(false);
  if (key)
    return (
      <Dashboard
        token={key}
        logout={(expired = false) => {
          login("");
          setInvalid(expired);
        }}
      />
    );
  return (
    <main className="login">
      <section>
        <Logo />
        <h1>Routing lab</h1>
        <p>
          Watch a gateway choose between two simulated AI models. See what each
          request costs and how long it takes.
        </p>
        <form
          onSubmit={(e) => {
            e.preventDefault();
            login(String(new FormData(e.currentTarget).get("key")).trim());
          }}
        >
          <label>
            Sign-in code
            <input
              autoFocus={invalid}
              name="key"
              type="password"
              autoComplete="off"
              required
            />
          </label>
          {invalid && (
            <p role="alert">Invalid code. Enter the current terminal code.</p>
          )}
          <small>Use the code printed by the demo terminal.</small>
          <button>
            Open dashboard <ArrowRight size={17} />
          </button>
        </form>
      </section>
    </main>
  );
}
function Dashboard({
  token,
  logout,
}: {
  token: string;
  logout: (expired?: boolean) => void;
}) {
  const [rows, set] = useState<Row[] | null>(null);
  const [error, fail] = useState("");
  const [sampleError, warn] = useState("");
  const [busy, toggle] = useState(false);
  const [id, select] = useState("");
  const [retry, refresh] = useState(0);
  const [batch] = useState(() => new AbortController());
  useEffect(() => () => batch.abort(), [batch]);
  const authorization = "Bearer " + token;
  useEffect(() => {
    let active = true;
    let timer: number;
    const controller = new AbortController();
    async function poll() {
      try {
        const response = await fetch("/api/recent", {
          headers: { authorization },
          signal: AbortSignal.any([
            controller.signal,
            AbortSignal.timeout(5000),
          ]),
        });
        if (response.status === 401) {
          if (active) {
            active = false;
            logout(true);
          }
          return;
        }
        if (!response.ok) throw Error("Metrics unavailable.");
        const data = await response.json();
        if (active) {
          set(data);
          fail("");
        }
      } catch (e) {
        if (active) fail(e instanceof Error ? e.message : "Connection failed");
      } finally {
        if (active) timer = window.setTimeout(poll, 2000);
      }
    }
    poll();
    return () => {
      active = false;
      clearTimeout(timer);
      controller.abort();
    };
  }, [authorization, retry]);
  async function samples() {
    toggle(true);
    warn("");
    select("");
    try {
      for (const text of [
        "Hi",
        "Explain how to write Python code?",
        "Hi",
        "List three ideas.",
        "How to write Python code?\nExplain 123.",
        "Translate this greeting.",
      ]) {
        const response = await fetch("/v1/chat/completions", {
          method: "POST",
          signal: AbortSignal.any([batch.signal, AbortSignal.timeout(15000)]),
          headers: { authorization, "Content-Type": "application/json" },
          body: JSON.stringify({
            model: "auto",
            messages: [{ role: "user", content: text }],
          }),
        });
        if (!response.ok) throw Error();
        await response.json();
      }
    } catch {
      if (!batch.signal.aborted)
        warn("Sample request failed. Check the gateway and retry.");
    } finally {
      refresh((v) => v + 1);
      toggle(false);
    }
  }
  const current = rows?.find((r) => r.id === id) ?? rows?.[0];
  return (
    <>
      <header>
        <nav>
          <Logo />
          <span className="sub">Routing lab</span>
          <span className="badge">
            <FlaskConical size={14} />
            Simulated
          </span>
          <button
            className="ghost"
            onClick={() => {
              batch.abort();
              logout();
            }}
          >
            <LogOut size={15} />
            Sign out
          </button>
        </nav>
      </header>
      <main>
        <div className="intro">
          <div>
            <h1>Request overview</h1>
            <p>
              Live timings · Simulated models and prices · Latest 100 requests
            </p>
          </div>
          <button onClick={samples} disabled={busy || !rows || !!error}>
            <Play size={16} />
            {busy ? "Sending…" : "Run sample traffic"}
          </button>
        </div>
        <aside className="finding" aria-label="Recorded results">
          <div>
            <strong>No clear win over random routing</strong>
            <p>
              On 159 prompts, learned routing scored slightly higher at equal
              simulated cost. An AI judge rated recorded answers. A loss is
              still plausible.
            </p>
          </div>
          <div>
            <b>+1.74 percentage points</b>
            <small>95% confidence interval from −1.39 to +4.75</small>
          </div>
        </aside>
        {error && (
          <section role="alert">
            {error} {rows && "Showing the last successful update."}{" "}
            <button className="ghost" onClick={() => refresh((v) => v + 1)}>
              Retry
            </button>
          </section>
        )}
        {sampleError && <p role="alert">{sampleError}</p>}
        {!error && !rows && <p role="status">Loading requests…</p>}
        {rows &&
          (!current ? (
            <section className="empty">
              <Activity />
              <h2>No requests yet</h2>
              <p>Run sample traffic to compare routes, costs and cache hits.</p>
            </section>
          ) : (
            <>
              <Summary rows={rows} />
              <div className="panes">
                <section>
                  <h2>
                    Request log <small>{rows.length}</small>
                  </h2>
                  <div className="row labels">
                    <span>Time</span>
                    <span>Model</span>
                    <span>Cache</span>
                    <span>Latency</span>
                    <span>Status</span>
                  </div>
                  <div className="scroll">
                    {rows.map((r) => (
                      <button
                        className="row"
                        key={r.id}
                        aria-pressed={current.id === r.id}
                        aria-controls="decision"
                        onClick={() => {
                          select(r.id);
                          if (window.matchMedia("(max-width: 950px)").matches) {
                            requestAnimationFrame(() => {
                              const heading =
                                document.getElementById("decision");
                              heading?.focus({ preventScroll: true });
                              heading?.scrollIntoView({ block: "start" });
                            });
                          }
                        }}
                      >
                        <span>
                          {new Date(r.time).toLocaleTimeString("en-GB")}
                        </span>
                        <b className={r.premium ? "purple" : "blue"}>
                          {r.model}
                        </b>
                        <span>{r.cache}</span>
                        <span>{time(r.ms)}</span>
                        <span className={r.status === "ok" ? "good" : "bad"}>
                          {r.status}
                        </span>
                        <ChevronRight size={15} />
                      </button>
                    ))}
                  </div>
                </section>
                <Detail row={current} />
              </div>
            </>
          ))}
      </main>
    </>
  );
}
function Summary({ rows }: { rows: Row[] }) {
  const count = (f: (r: Row) => boolean) => rows.filter(f).length;
  const sum = (f: (r: Row) => number) => rows.reduce((v, r) => v + f(r), 0);
  const sorted = rows.map((r) => r.ms).sort((a, b) => a - b);
  const pct = (p: number) => time(sorted[Math.ceil(rows.length * p) - 1]);
  const hits = count((r) => r.cache === "hit");
  const pro = count((r) => r.premium);
  return (
    <>
      <div className="cards">
        <section>
          <label>
            <Coins />
            Estimated cost
          </label>
          <strong>{dollars(sum((r) => r.cost))}</strong>
          <small>{dollars(sum((r) => r.baseline))} if all premium</small>
        </section>
        <section>
          <label>
            <Clock3 />
            Median wait · p50
          </label>
          <strong>{pct(0.5)}</strong>
          <small>95% within {pct(0.95)} · p95</small>
        </section>
        <section>
          <label>
            <Database />
            Cache hit rate
          </label>
          <strong>{Math.round((hits / rows.length) * 100)}%</strong>
          <small>{dollars(sum((r) => r.saved))} saved</small>
        </section>
        <section>
          <label>
            <Layers />
            Model mix
          </label>
          <div className="bar">
            <div style={{ width: (1 - pro / rows.length) * 100 + "%" }} />
          </div>
          <small className="mix">
            <b className="blue">{rows.length - pro} cheap</b>
            <b className="purple">{pro} premium</b>
          </small>
        </section>
      </div>
      <div className="counts">
        <span>
          <Activity size={16} /> {rows.length} requests
        </span>
        <span>{sum((r) => r.input + r.output)} tokens</span>
        <span>{count((r) => r.initial !== r.model)} fallbacks</span>
        <span>{count((r) => r.status === "error")} errors</span>
        <span>{count((r) => r.status === "cancelled")} cancelled</span>
      </div>
    </>
  );
}
function Detail({ row: r }: { row: Row }) {
  const why: Record<string, string> = {
    forced: "Client pinned this route.",
    uncertain: "Score within the uncertainty band. Used the safe model.",
    "classifier-unavailable": "Inference failed. Used the safe model.",
  };
  const compared = r.reason === "length" || r.reason === "classifier";
  return (
    <section className="detail">
      <h2 id="decision" tabIndex={-1}>
        Routing decision
      </h2>
      <article>
        <b className={r.premium ? "purple" : "blue"}>{r.model}</b>
        <p>
          {compared && (
            <>
              The {r.reason === "length" ? "length" : "routing"} score was{" "}
              {r.score >= r.threshold ? "at or above" : "below"} the threshold,
              so the router chose {r.initial}.{" "}
            </>
          )}
          {!compared && why[r.reason]}{" "}
          {r.initial !== r.model && "Fell back from " + r.initial + "."}
        </p>
        {r.cache === "hit" && (
          <p className="good">
            Cache hit. Reused the answer without calling a model.
          </p>
        )}
        <dl>
          {Object.entries({
            Request: r.id.slice(-10),
            Policy: r.policy,
            "Routing score":
              r.reason === "forced" || r.reason === "classifier-unavailable"
                ? "—"
                : r.score.toFixed(4),
            Threshold: r.threshold.toFixed(4),
            Attempts: r.attempts,
            "Provider (simulated)": time(r.provider),
            "Gateway overhead": time(r.overhead),
            "Input / output tokens": r.input + " / " + r.output,
            "Estimated cost": dollars(r.cost),
          }).map(([k, v]) => (
            <div key={k}>
              <dt>{k}</dt>
              <dd>{v}</dd>
            </div>
          ))}
        </dl>
      </article>
    </section>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
