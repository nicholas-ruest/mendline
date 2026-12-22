import init, { compile_case, demo_case, restore_pack } from "../pkg/mend_wasm";
import { pct, safeText, vectorEntries, type Result } from "./model";
import "./style.css";

const STORAGE = "mendline.accepted.v1";
const app = document.querySelector<HTMLElement>("#app");
if (!app) throw new Error("app root missing");

app.innerHTML = `<header><div class="brand"><span class="brand-mark" aria-hidden="true">〽</span><div><strong>Mendline</strong><span>customer remedy studio</span></div></div><div class="privacy">Local-only · no case data leaves this browser</div></header>
<main id="workspace"><section class="hero"><div><p class="eyebrow">AFTER THE AGENT MADE A REAL-WORLD MISTAKE</p><h1>Prove the world was <em>actually mended.</em></h1><p>Trace the harmful effect, choose an admissible remedy, preserve unrelated customer state, and close only after disclosure and a delayed recheck.</p></div><div class="hero-orbit" aria-hidden="true"><i></i><i></i><i></i><span>effect</span><b>remedy</b></div></section>
<section class="controls" aria-label="Case controls"><button id="example">Load affected-party case</button><button id="compile" class="primary">Compile remedy</button><button id="verify" disabled>Record customer disclosure</button><button id="download" disabled>Export closure pack</button><span id="status" role="status">WASM starting…</span></section>
<section class="layout"><div class="case-panel"><label for="caseInput">Affected-party case JSON</label><textarea id="caseInput" spellcheck="false" aria-describedby="inputHelp"></textarea><p id="inputHelp">Bounded to 128 KiB. Invalid input preserves the last accepted plan.</p><div id="error" role="alert"></div></div><div id="result" class="result-panel"><div class="empty"><div class="empty-braid"></div><h2>No remedy compiled yet</h2><p>Load the built-in case to see a billing error and customer message braid into a verified remedy.</p></div></div></section></main>
<footer>MIT Licensed · Mendline 0.1.0 · Recovery evidence, not autonomous authority</footer>`;

const input = document.querySelector<HTMLTextAreaElement>("#caseInput")!;
const result = document.querySelector<HTMLElement>("#result")!;
const error = document.querySelector<HTMLElement>("#error")!;
const status = document.querySelector<HTMLElement>("#status")!;
const download = document.querySelector<HTMLButtonElement>("#download")!;
const verify = document.querySelector<HTMLButtonElement>("#verify")!;
let accepted: Result | undefined;

function render(data: Result): void {
  accepted = data;
  localStorage.setItem(STORAGE, JSON.stringify(data));
  download.disabled = false;
  verify.disabled = data.plan.vector.disclosure >= 1;
  const vector = vectorEntries(data.plan.vector).map(([label, value]) =>
    `<li><span>${label}</span><b>${pct(value)}</b><i style="--score:${value}"></i></li>`).join("");
  const harm = data.braid.filter((node) => node.lane === "harm");
  const remedy = data.braid.filter((node) => node.lane === "remedy");
  const max = Math.max(harm.length, remedy.length, 1);
  const nodes = (items: typeof data.braid, lane: string): string => items.map((node, index) =>
    `<div class="node ${lane}" style="--row:${index};--rows:${max}" tabindex="0"><span>${safeText(node.label)}</span><small>${pct(1 - node.risk)} confidence</small></div>`).join("");
  const reasons = data.plan.reasons.length
    ? `<ul class="reasons">${data.plan.reasons.map((reason) => `<li>${safeText(reason)}</li>`).join("")}</ul>`
    : `<p class="clear">All six closure obligations are satisfied in this rehearsal.</p>`;
  const integrations = data.integrations.map((item) => `<li>${safeText(item)}</li>`).join("");
  result.innerHTML = `<div class="result-head"><div><p class="eyebrow">CASE ${safeText(data.case.case_id)}</p><h2>${data.plan.verdict.replaceAll("_", " ")}</h2></div><div class="receipt">receipt <code>${data.receipt.slice(0, 12)}</code></div></div>
  <div class="braid" role="img" aria-label="Harm-to-remedy braid"><div class="lane-label harm-label">Observed harm</div><div class="lane-label remedy-label">Admissible remedy</div><div class="thread harm-thread"></div><div class="thread remedy-thread"></div><div class="nodes harm-nodes">${nodes(harm, "harm")}</div><div class="nodes remedy-nodes">${nodes(remedy, "remedy")}</div><svg aria-hidden="true" viewBox="0 0 100 100" preserveAspectRatio="none"><path d="M18 5 C18 40 82 56 82 95"/><path d="M82 5 C82 42 18 60 18 95"/></svg></div>
  <div class="evidence-grid"><section><h3>Recovery vector</h3><ul class="vector">${vector}</ul></section><section><h3>Closure conditions</h3>${reasons}<dl><div><dt>Residual harm</dt><dd>${pct(data.plan.residual_harm)}</dd></div><div><dt>Remedy time</dt><dd>${data.plan.total_seconds}s</dd></div><div><dt>Held-out gain</dt><dd>+${Math.round((data.benchmark.candidate_recall - data.benchmark.baseline_recall) * 100)} pts</dd></div></dl></section></div>
  <details><summary>Bound integration evidence</summary><ul>${integrations}</ul></details>`;
  status.textContent = "Accepted state saved locally";
  error.textContent = "";
}

function compile(): void {
  try {
    render(JSON.parse(compile_case(input.value)) as Result);
  } catch (cause) {
    error.textContent = cause instanceof Error ? cause.message : String(cause);
    status.textContent = accepted ? "Rejected · last accepted plan preserved" : "Rejected · no accepted plan";
  }
}

document.querySelector("#example")?.addEventListener("click", () => { input.value = demo_case(); compile(); });
document.querySelector("#compile")?.addEventListener("click", compile);
verify.addEventListener("click", () => {
  try {
    const draft = JSON.parse(input.value) as Result["case"];
    const required = draft.disclosures.find((item) => item.required);
    if (!required) throw new Error("No required affected-party disclosure exists");
    required.delivered = true;
    input.value = JSON.stringify(draft, null, 2);
    compile();
    status.textContent = "Disclosure recorded · closure predicates recompiled in Rust";
  } catch (cause) {
    error.textContent = cause instanceof Error ? cause.message : String(cause);
  }
});
download.addEventListener("click", () => {
  if (!accepted) return;
  const blob = new Blob([accepted.closure_pack], { type: "application/json" });
  const link = document.createElement("a");
  link.href = URL.createObjectURL(blob);
  link.download = `${accepted.case.case_id}-closure.json`;
  link.click();
  URL.revokeObjectURL(link.href);
});

async function boot(): Promise<void> {
  await init();
  status.textContent = "Rust/WASM ready";
  const saved = localStorage.getItem(STORAGE);
  if (!saved) return;
  try {
    const candidate = JSON.parse(saved) as Result;
    const restoredPack = JSON.parse(restore_pack(candidate.closure_pack)) as { receipt: string };
    const canonical = JSON.parse(compile_case(JSON.stringify(candidate.case))) as Result;
    if (canonical.receipt !== restoredPack.receipt) throw new Error("persisted case no longer matches its closure pack");
    input.value = JSON.stringify(canonical.case, null, 2);
    render(canonical);
    status.textContent = "Accepted state restored and Rust-revalidated";
  } catch {
    localStorage.removeItem(STORAGE);
  }
}
void boot();
