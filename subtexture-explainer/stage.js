// Shared by every episode: SVG helpers, the episode bar, and the stepper (a camera that flies between steps).
// Elements with data-in="<stage>" fade in at the step the page's stageAt map gives that stage.
const NS = "http://www.w3.org/2000/svg";
const svg = document.getElementById("stage");
function el(tag, attrs, parent) { const e = document.createElementNS(NS, tag); for (const k in attrs) e.setAttribute(k, attrs[k]); (parent || svg).appendChild(e); return e; }
function txt(x, y, s, size, fill, parent, extra) { const t = el("text", Object.assign({ x, y, "font-size": size, fill, "font-family": "IBM Plex Sans, sans-serif" }, extra || {}), parent); t.textContent = s; return t; }
function mono(x, y, s, size, fill, parent, extra) { return txt(x, y, s, size, fill, parent, Object.assign({ "font-family": "IBM Plex Mono, monospace" }, extra || {})); }
function layer(stage, parent, delay) { const g = el("g", { "data-in": stage }, parent); if (delay) g.style.setProperty("--d", delay + "s"); return g; }
function curve(a, b, parent, attrs) { const mx = (a.x + b.x) / 2; return el("path", Object.assign({ d: `M${a.x} ${a.y} C${mx} ${a.y} ${mx} ${b.y} ${b.x} ${b.y}`, fill: "none" }, attrs), parent); }

// ---------- Glyphs shared by the episodes ----------
// A Familiar: a soft rounded body, one amber eye and one green.
// look (optional): { body, hair: "raven" | "bob" | "spiky", hairColor, hairStage } gives it its own colour and hairstyle.
function fam(x, y, s, parent, name, role, roleStage, look) {
  const lk = look || {}, hc = lk.hairColor || "var(--raven)";
  const back = lk.hair ? layer(lk.hairStage, parent) : null;
  const Q = (dx, dy) => `${x + dx * s} ${y + dy * s}`;
  if (lk.hair === "raven") el("path", { d: `M${Q(-.8, -1.05)} C${Q(-1.38, -.9)} ${Q(-1.32, .3)} ${Q(-1.3, 1.22)} Q${Q(-1.12, 1.08)} ${Q(-.98, 1.2)} L${Q(-.7, .5)} L${Q(.7, .5)} L${Q(.98, 1.2)} Q${Q(1.12, 1.08)} ${Q(1.3, 1.22)} C${Q(1.32, .3)} ${Q(1.38, -.9)} ${Q(.8, -1.05)} Q${Q(0, -1.36)} ${Q(-.8, -1.05)} z`, fill: hc }, back);
  if (lk.hair === "bob") el("rect", { x: x - s * 1.12, y: y - s * 1.1, width: s * 2.24, height: s * 1.52, rx: s * .6, fill: hc }, back);
  el("rect", { x: x - s, y: y - s, width: s * 2, height: s * 1.9, rx: s * .62, fill: lk.body || "var(--fam)" }, parent);
  [[-1, "var(--eye1)"], [1, "var(--eye2)"]].forEach(([d, c]) => {
    el("circle", { cx: x + d * s * .38, cy: y - s * .18, r: s * .24, fill: "var(--bg)" }, parent);
    el("circle", { cx: x + d * s * .38 + s * .03, cy: y - s * .15, r: s * .13, fill: c }, parent);
  });
  el("path", { d: `M${x - s * .28} ${y + s * .3} Q${x} ${y + s * .52} ${x + s * .28} ${y + s * .3}`, fill: "none", stroke: "var(--bg)", "stroke-width": 3, "stroke-linecap": "round" }, parent);
  const front = lk.hair ? layer(lk.hairStage, parent) : null, P = (dx, dy) => `${x + dx * s} ${y + dy * s}`;
  if (lk.hair === "raven") [-1, 1].forEach(d => el("path", { d: `M${P(0, -1.12)} C${P(d * .62, -1.16)} ${P(d * 1.08, -.9)} ${P(d * 1.06, -.1)} Q${P(d * .9, -.62)} ${P(d * .42, -.8)} Q${P(d * .14, -.9)} ${P(0, -.98)} z`, fill: hc }, front));
  if (lk.hair === "bob") {
    el("path", { d: `M${P(-1.0, -.5)} V${y - s * .62} C${P(-1.0, -1.2)} ${P(1.0, -1.2)} ${P(1.0, -.62)} V${y - s * .5} z`, fill: hc }, front);
    el("path", { d: `M${P(.3, -1.02)} L${P(.52, -.99)} L${P(.48, -.5)} L${P(.28, -.5)} z`, fill: "var(--vis)" }, front);
  }
  if (lk.hair === "spiky") el("path", { d: `M${P(-.66, -.8)} L${P(-.52, -1.34)} L${P(-.28, -.98)} L${P(-.06, -1.44)} L${P(.14, -1.0)} L${P(.38, -1.38)} L${P(.52, -.92)} L${P(.74, -1.14)} L${P(.66, -.8)} Q${P(0, -.62)} ${P(-.66, -.8)} z`, fill: hc }, front);
  if (name) txt(x, y + s * 1.45, name, s * .5, "var(--ink)", parent, { "text-anchor": "middle", "font-weight": 600 });
  if (role) mono(x, y + s * 1.45 + s * .55, role, s * .34, "var(--muted)", layer(roleStage, parent), { "text-anchor": "middle" });
}
// A generic agent: a grey box with square eyes and no name.
function bot(x, y, s, parent) {
  el("line", { x1: x, y1: y - s, x2: x, y2: y - s * 1.35, stroke: "var(--dim)", "stroke-width": 3 }, parent);
  el("circle", { cx: x, cy: y - s * 1.4, r: s * .1, fill: "var(--dim)" }, parent);
  el("rect", { x: x - s, y: y - s, width: s * 2, height: s * 1.8, rx: s * .16, fill: "var(--dim)" }, parent);
  [-1, 1].forEach(d => el("rect", { x: x + d * s * .38 - s * .14, y: y - s * .3, width: s * .28, height: s * .28, fill: "var(--bg)" }, parent));
  el("line", { x1: x - s * .3, y1: y + s * .35, x2: x + s * .3, y2: y + s * .35, stroke: "var(--bg)", "stroke-width": 3 }, parent);
}
function arrow(x1, y1, x2, y2, color, parent) {
  el("line", { x1, y1, x2: x2 - 14, y2, stroke: color, "stroke-width": 2.5 }, parent);
  el("path", { d: `M${x2} ${y2} l-18 -9 v18 z`, fill: color }, parent);
}
function pill(x, y, w, h, label, color, parent, dashed) {
  el("rect", { x, y: y - h / 2, width: w, height: h, rx: h / 2, fill: "var(--panel)", stroke: color, "stroke-width": 2.5, "stroke-dasharray": dashed ? "8 6" : "none" }, parent);
  mono(x + w / 2, y + h * .18, label, h * .46, color, parent, { "text-anchor": "middle", "font-weight": 500 });
}

// A model: a cloud with its name on it.
function cloud(x, y, w, label, parent, color) {
  const h = w * .44, c = color || "var(--sub)";
  el("circle", { cx: x - w * .26, cy: y + h * .08, r: h * .4, fill: c }, parent);
  el("circle", { cx: x - w * .02, cy: y - h * .16, r: h * .54, fill: c }, parent);
  el("circle", { cx: x + w * .25, cy: y + h * .02, r: h * .44, fill: c }, parent);
  el("rect", { x: x - w * .44, y: y, width: w * .88, height: h * .5, rx: h * .25, fill: c }, parent);
  mono(x, y + h * .22, label, Math.min(h * .3, w * 1.25 / Math.max(6, label.length)), "var(--bg)", parent, { "text-anchor": "middle", "font-weight": 500 });
}

// A person: the user. A full head of hair, a smile, and the Familiar's eyes the other way round (green, then amber).
function person(x, y, s, parent) {
  el("path", { d: `M${x - s * .6} ${y + s * .62} C${x - s * .6} ${y + s * .3} ${x - s * .3} ${y + s * .2} ${x} ${y + s * .2} C${x + s * .3} ${y + s * .2} ${x + s * .6} ${y + s * .3} ${x + s * .6} ${y + s * .62} z`, fill: "var(--shirt)" }, parent);
  el("circle", { cx: x, cy: y - s * .27, r: s * .47, fill: "var(--hair)" }, parent);
  el("circle", { cx: x, cy: y - s * .2, r: s * .42, fill: "var(--skin)" }, parent);
  el("path", { d: `M${x - s * .45} ${y - s * .14} C${x - s * .5} ${y - s * .84} ${x + s * .5} ${y - s * .84} ${x + s * .45} ${y - s * .14} Q${x + s * .38} ${y - s * .3} ${x + s * .22} ${y - s * .33} Q${x + s * .1} ${y - s * .3} ${x} ${y - s * .38} Q${x - s * .14} ${y - s * .31} ${x - s * .26} ${y - s * .35} Q${x - s * .38} ${y - s * .3} ${x - s * .45} ${y - s * .14} z`, fill: "var(--hair)" }, parent);
  [[-1, "var(--eye2)"], [1, "var(--eye1)"]].forEach(([d, c]) => {
    el("circle", { cx: x + d * s * .16, cy: y - s * .18, r: s * .085, fill: "#fff" }, parent);
    el("circle", { cx: x + d * s * .16 + s * .01, cy: y - s * .17, r: s * .052, fill: c }, parent);
  });
  el("path", { d: `M${x - s * .15} ${y + s * .0} Q${x} ${y + s * .11} ${x + s * .15} ${y + s * .0}`, fill: "none", stroke: "var(--hair)", "stroke-width": 3.5, "stroke-linecap": "round" }, parent);
}

// ---------- Episode bar ----------
// Each page says which episode it is with <div id="nav" data-ep="file.html">. An entry with no file is not built yet.
const BARS = [
  ["PROLOGUE", [["index.html", "The standard agent"]]],
  ["SUBTEXTURE", [["stack.html", "The stack"], ["git-lex.html", "git-lex"], [null, "Ravel"], [null, "Pan"], [null, "More infrastructure"]]],
];
const EPS = BARS.flatMap(([label, eps]) => eps.map(([href, name]) => ({ label, href, name })));
EPS.forEach((e, i) => e.n = i);  // the prologue is 0
const HERE = EPS.find(e => e.href === document.getElementById("nav").dataset.ep);
(function buildNav() {
  const nav = document.getElementById("nav");
  BARS.forEach(([label]) => {
    const tabs = document.createElement("nav");
    tabs.className = "tabs"; tabs.setAttribute("aria-label", label.toLowerCase());
    EPS.filter(e => e.label === label).forEach(e => {
      const t = document.createElement(e.href && e !== HERE ? "a" : "span");
      t.innerHTML = e.n ? `<b>${e.n}</b><em> · ${e.name}</em>` : `<b>Prologue</b><em> · ${e.name}</em>`;
      if (e === HERE) { t.setAttribute("aria-current", "page"); document.getElementById("ep").textContent = e.n ? `${label} · ${e.n} · ${e.name.toUpperCase()}` : `PROLOGUE · ${e.name.toUpperCase()}`; }
      else if (e.href) t.href = e.href;
      else { t.className = "soon"; t.title = "coming soon"; }
      tabs.appendChild(t);
    });
    nav.appendChild(tabs);
  });
})();

// ---------- Stepper ----------
// Step 0 is the episode's cover; steps 1 to N are the episode's own. Past either end, go to the neighbouring episode.
// Each step: { name, say (HTML), cam: [centre x, centre y, view width] }.
function stepper(STEPS, stageAt, onStep) {
  const N = STEPS.length, at = HERE ? EPS.indexOf(HERE) : -1;
  const NEXT = EPS[at + 1] && EPS[at + 1].href, PREV = at > 0 && EPS[at - 1].href;
  const cover = document.createElement("div");
  cover.id = "cover";
  cover.innerHTML = HERE ? `<div class="cover-ep">${HERE.n ? `${HERE.label} · EPISODE ${HERE.n}` : "PROLOGUE"}</div><div class="cover-name">${HERE.name}</div><div class="cover-hint">${N} steps · press → to begin</div>` : "";
  document.body.appendChild(cover);
  const camOf = n => STEPS[Math.max(0, n - 1)].cam;
  let cur = 0, view = camOf(0).slice(), anim = null;
  function setView(v) {
    const r = svg.getBoundingClientRect(), w = v[2], h = w * (r.height / Math.max(1, r.width));
    svg.setAttribute("viewBox", `${v[0] - w / 2} ${v[1] - h / 2} ${w} ${h}`);
  }
  function fly(to) {
    cancelAnimationFrame(anim);
    // A page marked <body data-cut> cuts between steps (its scenes fade) instead of flying the camera.
    if (document.body.dataset.cut !== undefined) { view = to.slice(); setView(view); return; }
    const from = view.slice(), t0 = performance.now(), dur = matchMedia("(prefers-reduced-motion: reduce)").matches ? 1 : 1500;
    const ease = t => t < .5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
    (function tick(now) {
      const t = Math.min(1, (now - t0) / dur), e = ease(t);
      view = [from[0] + (to[0] - from[0]) * e, from[1] + (to[1] - from[1]) * e, from[2] * Math.pow(to[2] / from[2], e)];
      setView(view);
      if (t < 1) anim = requestAnimationFrame(tick);
    })(t0);
  }
  function show(n) {
    if (n > N) { if (NEXT) location.href = NEXT; return; }
    if (n < 0) { if (PREV) location.href = PREV + "#end"; return; }
    cur = n;
    const s = cur, onCover = s === 0;
    document.body.classList.toggle("on-cover", onCover);
    document.querySelectorAll("#stage [data-in]").forEach(e => e.classList.toggle("on", s >= (stageAt[e.dataset.in] ?? Infinity)));
    document.getElementById("step").textContent = onCover ? "" : `STEP ${s} / ${N}`;
    document.getElementById("name").textContent = onCover ? "" : STEPS[s - 1].name;
    document.getElementById("say").innerHTML = onCover ? "" : (STEPS[s - 1].say || "");
    if (onStep) onStep(s);
    fly(camOf(s));
    try { history.replaceState(null, "", onCover ? location.pathname + location.search : "#" + s); } catch (e) {}
  }
  document.addEventListener("keydown", e => {
    if (e.key === "Enter" && e.target.closest && e.target.closest("a, button")) return;
    if (["ArrowRight", "ArrowDown", "PageDown", " ", "Enter"].includes(e.key)) { e.preventDefault(); show(cur + 1); }
    if (["ArrowLeft", "ArrowUp", "PageUp", "Backspace"].includes(e.key)) { e.preventDefault(); show(cur - 1); }
    if (e.key === "Home") show(0);
    if (e.key === "End") show(N);
  });
  document.getElementById("next").addEventListener("click", () => show(cur + 1));
  document.getElementById("prev").addEventListener("click", () => show(cur - 1));
  const tap = e => show(cur + (e.clientX < window.innerWidth / 3 ? -1 : 1));
  svg.addEventListener("click", tap); cover.addEventListener("click", tap);
  let tx = null;
  document.addEventListener("touchstart", e => { tx = e.touches[0].clientX; }, { passive: true });
  document.addEventListener("touchend", e => { if (tx === null) return; const dx = e.changedTouches[0].clientX - tx; if (Math.abs(dx) > 40) show(cur + (dx < 0 ? 1 : -1)); tx = null; });
  window.addEventListener("resize", () => setView(view));
  const hash = (location.hash || "").slice(1), h0 = parseInt(hash, 10);
  const start = hash === "end" ? N : Math.max(0, Math.min(N, Number.isFinite(h0) ? h0 : 0));
  view = camOf(start).slice(); setView(view);
  show(start);
  return { show, fly };
}
