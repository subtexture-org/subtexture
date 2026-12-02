#!/usr/bin/env python3
"""Canonical reference implementation of Dyadic Conversational Graph Topology.

Provides a deterministic, single-file specification for porting `spectral-spo`
into Rust inside `ravel`. Covers:
  1. Offset-preserving in-place space masking (fenced blocks, URLs, filesystem
     paths, quoted/table/tool output lines) over Unicode scalar offsets.
  2. Two interchangeable mention/relation backends behind one contract:
       - `pattern`: zero-dependency deterministic span + intra-sentence verb linker
       - `gliner`: HTTP client for Iris `POST /gliner2-extract` (`batch_extract_long`
         on `fastino/gliner2.5-base-v1`), with optional local `AutoExtractor` mode.
  3. Turn-by-turn SPO graph trajectory, explicit retraction withdrawal with
     5-field `supersedes` provenance, normalized Laplacian non-trivial eigenmode
     phase angles, and per-turn scores (`delta_s`, `f_open`, `delta_h`,
     `bridges`, `retractions`, `max_span`, `fiedler`).
  4. Deterministic regime classification and JSONL emission satisfying all seven
     ingest checks (`entity`, `relation`, `regime`).
  5. Permutation null gate (`dyadic_permutation_gate`) and within-conversation
     switch-window summary (`summarize_dyadic_by_author`).

Usage:
  python3 dyadic_topology_reference.py \\
      --input fixtures/synthetic_switch_turns.json \\
      --output fixtures/synthetic_switch_expected.jsonl \\
      --backend pattern
"""
from __future__ import annotations

import argparse
import json
import math
import re
import urllib.request
from collections import Counter, defaultdict, deque
from pathlib import Path
from typing import Any

import numpy as np

READER_NAME = "spectral-spo"

STOPWORDS = frozenset({
    "the", "a", "an", "and", "or", "but", "if", "then", "else", "when", "where", "how", "what",
    "why", "who", "which", "this", "that", "these", "those", "it", "its", "is", "are", "was",
    "were", "be", "been", "being", "have", "has", "had", "do", "does", "did", "will", "would",
    "can", "could", "should", "may", "might", "must", "to", "of", "in", "on", "at", "by", "for",
    "with", "from", "into", "onto", "over", "under", "about", "as", "up", "out", "so", "just",
    "very", "too", "also", "only", "even", "still", "already", "now", "here", "there", "all",
    "any", "some", "more", "most", "other", "such", "than", "like", "well", "yeah", "yes", "ok",
    "okay", "hey", "oh", "um", "uh", "right", "let", "lets", "make", "get", "got", "put", "see",
    "think", "know", "want", "need", "way", "thing", "things", "stuff", "one", "two", "three",
    "first", "second", "next", "last", "new", "good", "great", "nice", "sure", "really", "actually",
    "maybe", "going", "work", "working", "used", "using", "use", "each", "every", "both", "your",
})

NEGATION_TOKENS = frozenset({
    "not", "no", "never", "neither", "without", "drop", "remove", "revert", "wrong", "instead",
})

POLITE_NEGATION_RE = re.compile(
    r"\b(no worries|no problem|no need|not bad|no kidding)\b",
    re.IGNORECASE,
)

VERB_RE = re.compile(
    r"\b(is|are|was|were|has|have|uses|used|reads|writes|emits|stores|tracks|links|bridges|"
    r"replaces|removes|adds|builds|runs|calls|returns|needs|requires|causes|fixes|breaks|"
    r"subclasses|extends|queries|scores|measures|maps|separates|resolves|retracts)\b",
    re.IGNORECASE,
)

CONCEPT_SPAN_RE = re.compile(
    r"(?:`[A-Za-z0-9_.:/-]{2,40}`"
    r"|\b[a-z][a-z0-9-]*:[A-Za-z][A-Za-z0-9_-]*\b"
    r"|\b[A-Z][A-Za-z0-9_-]{2,30}(?:\s+[A-Z][A-Za-z0-9_-]{2,30}){0,2}\b"
    r"|\b[a-z][a-z0-9_-]{3,28}(?:-[a-z0-9_]{2,20})+\b"
    r"|\b(?:ontology|epiplexity|laplacian|eigenvalue|eigenvalues|eigenvector|flux|resonance|"
    r"wavefunction|graph|subgraph|clique|retraction|sparql|shacl|oxigraph|probe|embedding|"
    r"axis|axes|trial|trials|queue|scenario|shotlist|brief|transcript|memory|provenance|"
    r"model|harness|schema|router|daemon|extractor|selector|annotation)\b)"
)

PATH_URL_RE = re.compile(
    r"(?:(?:https?|file)://[^\s<>\"')`\]]+"
    r"|(?<![A-Za-z0-9_])/(?:Users|Volumes|private|tmp|var|etc|opt|usr|Library|home)/[^\s<>\"')`\]]+"
    r"|(?<![A-Za-z0-9_])~/[^\s<>\"')`\]]+)"
)

GLINER_SCHEMAS: dict[str, Any] = {
    "entities": {
        "system_or_service": "software tool, daemon, service, CLI, repository, or library",
        "ontology_term": "ontology class, property, namespace, query language, or data format",
        "concept": "technical concept, algorithm, metric, architecture, or design pattern",
        "model_or_agent": "AI model, substrate, or named agent",
    },
    "relations": [
        {"uses_or_calls": {"head": "", "tail": ""}},
        {"defines_or_models": {"head": "", "tail": ""}},
        {"connects_or_maps_to": {"head": "", "tail": ""}},
        {"replaces_or_removes": {"head": "", "tail": ""}},
    ],
}


def filter_and_classify_turns(
    raw_turns: list[dict[str, Any]],
    human_author: str | None = None,
) -> list[dict[str, Any]]:
    """Keep authored dialogue turns only, normalize role dialects, and tag assistant/human/peer.

    Rules:
      1. Drop turns lacking `author` or `text` (excludes tool results and harness notices).
      2. Normalize dialect roles (`assistant`/`MODEL` -> `assistant`; `user`/`USER_EXPLICIT` -> `user`;
         any other role such as `SYSTEM` is dropped).
      3. Tag `speaker_kind` as `assistant`, `human`, or `peer`:
         - `peer` turns (carrying `claimed_sender`/`claimed_sender_pane`, `-on-`, or a different
           username than the conversation's human) stay in `run_trajectory` so `G_t` includes
           peer-introduced concepts, while never counting as `h_{t+1}` in dyadic human pairs.
    """
    preliminary: list[dict[str, Any]] = []
    for t in raw_turns:
        txt = t.get("text") or ""
        auth = (t.get("author") or "").strip()
        if not txt.strip() or not auth:
            continue
        role_low = (t.get("role") or "").strip().lower()
        if role_low in ("assistant", "model"):
            norm_role = "assistant"
        elif role_low in ("user", "user_explicit"):
            norm_role = "user"
        else:
            continue
        rec = dict(t)
        rec["author"] = auth
        rec["norm_role"] = norm_role
        preliminary.append(rec)

    resolved_human = (human_author or "").strip() or None
    if resolved_human is None:
        counts: Counter[str] = Counter()
        for rec in preliminary:
            if (
                rec["norm_role"] == "user"
                and "-on-" not in rec["author"]
                and not (rec.get("claimed_sender") or "").strip()
                and not (rec.get("claimed_sender_pane") or "").strip()
            ):
                counts[rec["author"]] += 1
        if counts:
            resolved_human = sorted(counts.items(), key=lambda kv: (-kv[1], kv[0]))[0][0]

    out: list[dict[str, Any]] = []
    for rec in preliminary:
        if rec["norm_role"] == "assistant":
            rec["speaker_kind"] = "assistant"
        elif (
            "-on-" not in rec["author"]
            and not (rec.get("claimed_sender") or "").strip()
            and not (rec.get("claimed_sender_pane") or "").strip()
            and (resolved_human is None or rec["author"] == resolved_human)
        ):
            rec["speaker_kind"] = "human"
        else:
            rec["speaker_kind"] = "peer"
        out.append(rec)
    return out


def mask_preserving_offsets(text: str) -> str:
    """Blank non-prose spans in place with spaces so Unicode code point offsets stay exact."""
    masked = re.sub(r"```.*?```", lambda m: " " * len(m.group(0)), text, flags=re.DOTALL)
    masked = PATH_URL_RE.sub(lambda m: " " * len(m.group(0)), masked)
    out_lines: list[str] = []
    for line in masked.splitlines(keepends=True):
        stripped = line.lstrip()
        if stripped.startswith((">", "|", "Created At:", "Completed At:", "Command exited")):
            if line.endswith("\r\n"):
                nl = "\r\n"
            elif line.endswith(("\n", "\r")):
                nl = line[-1]
            else:
                nl = ""
            out_lines.append(" " * (len(line) - len(nl)) + nl)
        else:
            out_lines.append(line)
    result = "".join(out_lines)
    if len(result) != len(text):
        raise ValueError("in-place masking changed code point length")
    return result


def canonical_node(raw: str) -> str:
    """Normalize a surface mention to its canonical per-reader entityId."""
    cleaned = raw.strip("`'\".,:;!?()[]{}").lower()
    return re.sub(r"\s+", "_", cleaned)


def link_sentence_mentions(
    masked_text: str,
    mentions: list[dict[str, Any]],
    preset_arcs: list[dict[str, Any]] | None = None,
) -> tuple[list[dict[str, Any]], list[dict[str, Any]], set[str]]:
    """Link ordered mentions inside sentences into candidate assertions, retractions, and open nodes."""
    assertions: list[dict[str, Any]] = []
    retractions: list[dict[str, Any]] = []
    open_nodes: set[str] = set()
    seen_span_pairs: set[tuple[tuple[int, int], tuple[int, int]]] = set()
    valid_spans = {(m["start"], m["end"]) for m in mentions}

    for arc in preset_arcs or []:
        u_sp, v_sp = arc["u_span"], arc["v_span"]
        if u_sp not in valid_spans or v_sp not in valid_spans or arc["u"] == arc["v"]:
            continue
        lo = max(0, min(u_sp[0], v_sp[0]) - 40)
        hi = min(len(masked_text), max(u_sp[1], v_sp[1]) + 40)
        ctx = masked_text[lo:hi]
        is_q = "?" in ctx
        ctx_words = set(re.findall(r"[a-z']+", ctx.lower()))
        has_neg = bool(ctx_words & NEGATION_TOKENS) and not POLITE_NEGATION_RE.search(ctx)
        rec = {
            "u": arc["u"],
            "p": arc["p"],
            "v": arc["v"],
            "u_span": u_sp,
            "v_span": v_sp,
            "question": is_q,
            "score": arc.get("score"),
        }
        seen_span_pairs.add((u_sp, v_sp))
        if arc.get("retract_pred") or has_neg:
            retractions.append(rec)
        else:
            assertions.append(rec)

    for sent_m in re.finditer(r"[^.!?\n]+[.!?]?", masked_text):
        s_start, s_end = sent_m.start(), sent_m.end()
        sent_txt = sent_m.group(0)
        s_mentions = [m for m in mentions if m["start"] >= s_start and m["end"] <= s_end]
        if not s_mentions:
            continue
        words_lower = set(re.findall(r"[a-z']+", sent_txt.lower()))
        is_question = "?" in sent_txt
        has_neg = bool(words_lower & NEGATION_TOKENS) and not POLITE_NEGATION_RE.search(sent_txt)
        if is_question:
            for m in s_mentions:
                open_nodes.add(m["node"])

        for idx in range(len(s_mentions) - 1):
            m1, m2 = s_mentions[idx], s_mentions[idx + 1]
            if m1["node"] == m2["node"]:
                continue
            sp1 = (m1["start"], m1["end"])
            sp2 = (m2["start"], m2["end"])
            if (sp1, sp2) in seen_span_pairs or (sp2, sp1) in seen_span_pairs:
                continue
            between = masked_text[m1["end"]:m2["start"]]
            if len(between) > 140:
                continue
            vm = VERB_RE.search(between)
            pred = vm.group(1).lower() if vm else ("questions_link" if is_question else "relates_to")
            between_words = set(re.findall(r"[a-z']+", between.lower()))
            edge_neg = has_neg and bool((between_words & NEGATION_TOKENS) or idx == 0)
            rec = {
                "u": m1["node"],
                "p": pred,
                "v": m2["node"],
                "u_span": sp1,
                "v_span": sp2,
                "question": is_question,
                "score": None,
            }
            if edge_neg:
                retractions.append(rec)
            else:
                assertions.append(rec)

    return assertions, retractions, open_nodes


def extract_pattern_turns(turns: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """Deterministic zero-model pattern extractor."""
    extracted: list[dict[str, Any]] = []
    for t in turns:
        raw_text = t["text"]
        masked = mask_preserving_offsets(raw_text)
        mentions: list[dict[str, Any]] = []
        occupied: list[tuple[int, int]] = []
        for m in CONCEPT_SPAN_RE.finditer(masked):
            st, en = m.start(), m.end()
            surf = raw_text[st:en]
            norm = canonical_node(surf)
            if len(norm) < 3 or norm in STOPWORDS or norm.isdigit():
                continue
            if any(not (en <= a or st >= b) for a, b in occupied):
                continue
            occupied.append((st, en))
            mentions.append({
                "surface": surf,
                "node": norm,
                "event_type": "entity/concept",
                "start": st,
                "end": en,
                "score": None,
            })
        assertions, retractions, open_nodes = link_sentence_mentions(masked, mentions)
        extracted.append({
            "masked": masked,
            "mentions": mentions,
            "assertions": assertions,
            "retractions": retractions,
            "open_nodes": open_nodes,
        })
    return extracted


def _parse_gliner_payload(
    turns: list[dict[str, Any]],
    masked_texts: list[str],
    batch_results: list[dict[str, Any]],
) -> list[dict[str, Any]]:
    """Convert gliner2 batch_extract_long results into unified turn mention + relation structures."""
    extracted: list[dict[str, Any]] = []
    for t, masked, g_res in zip(turns, masked_texts, batch_results):
        raw_txt = t["text"]
        by_span: dict[tuple[int, int], dict[str, Any]] = {}
        for etype, items in g_res.get("entities", {}).items():
            for item in items:
                s, e = int(item["start"]), int(item["end"])
                surf = raw_txt[s:e]
                if surf != item["text"]:
                    raise ValueError(f"GLiNER span mismatch: {surf!r} != {item['text']!r}")
                norm = canonical_node(surf)
                if len(norm) < 2 or norm in STOPWORDS or norm.isdigit():
                    continue
                conf = round(float(item["confidence"]), 4)
                prev = by_span.get((s, e))
                if prev is None or conf > prev["score"]:
                    by_span[(s, e)] = {
                        "surface": surf,
                        "node": norm,
                        "event_type": f"entity/{etype}",
                        "start": s,
                        "end": e,
                        "score": conf,
                    }

        preset_arcs: list[dict[str, Any]] = []
        for rname, rels in g_res.get("relation_extraction", {}).items():
            for rel in rels:
                h, tl = rel["head"], rel["tail"]
                hs, he = int(h["start"]), int(h["end"])
                ts_s, ts_e = int(tl["start"]), int(tl["end"])
                hu = canonical_node(raw_txt[hs:he])
                tv = canonical_node(raw_txt[ts_s:ts_e])
                if len(hu) < 2 or len(tv) < 2 or hu == tv:
                    continue
                if hu in STOPWORDS or tv in STOPWORDS:
                    continue
                for (sp_s, sp_e), canon, sc in [
                    ((hs, he), hu, h.get("confidence", 0.5)),
                    ((ts_s, ts_e), tv, tl.get("confidence", 0.5)),
                ]:
                    if (sp_s, sp_e) not in by_span:
                        by_span[(sp_s, sp_e)] = {
                            "surface": raw_txt[sp_s:sp_e],
                            "node": canon,
                            "event_type": "entity/concept",
                            "start": sp_s,
                            "end": sp_e,
                            "score": round(float(sc), 4),
                        }
                preset_arcs.append({
                    "u": hu,
                    "p": rname,
                    "v": tv,
                    "u_span": (hs, he),
                    "v_span": (ts_s, ts_e),
                    "score": round(float(rel.get("confidence", 0.5)), 4),
                    "retract_pred": rname == "replaces_or_removes",
                })

        ordered = sorted(by_span.values(), key=lambda m: (m["start"], -(m["end"] - m["start"])))
        mentions: list[dict[str, Any]] = []
        occupied: list[tuple[int, int]] = []
        for m in ordered:
            s, e = m["start"], m["end"]
            if any(not (e <= a or s >= b) for a, b in occupied):
                continue
            occupied.append((s, e))
            mentions.append(m)

        assertions, retractions, open_nodes = link_sentence_mentions(masked, mentions, preset_arcs)
        extracted.append({
            "masked": masked,
            "mentions": mentions,
            "assertions": assertions,
            "retractions": retractions,
            "open_nodes": open_nodes,
        })
    return extracted


def extract_gliner_iris_turns(
    turns: list[dict[str, Any]],
    iris_url: str = "http://127.0.0.1:1215/gliner2-extract",
    threshold: float = 0.48,
    batch_size: int = 16,
) -> list[dict[str, Any]]:
    """Query Iris POST /gliner2-extract (wrapping gliner2 batch_extract_long on CPU)."""
    masked_texts = [mask_preserving_offsets(t["text"]) for t in turns]
    all_results: list[dict[str, Any]] = []
    for offset in range(0, len(masked_texts), batch_size):
        chunk = masked_texts[offset:offset + batch_size]
        payload = json.dumps({
            "texts": chunk,
            "schemas": GLINER_SCHEMAS,
            "threshold": threshold,
            "include_spans": True,
            "include_confidence": True,
            "chunk_size": 384,
            "chunk_overlap": 64,
        }).encode("utf-8")
        req = urllib.request.Request(
            iris_url,
            data=payload,
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        with urllib.request.urlopen(req, timeout=300) as resp:
            body = json.loads(resp.read().decode("utf-8"))
        all_results.extend(body["results"])
    return _parse_gliner_payload(turns, masked_texts, all_results)


def extract_gliner_local_turns(
    turns: list[dict[str, Any]],
    model_name: str = "fastino/gliner2.5-base-v1",
    threshold: float = 0.48,
) -> list[dict[str, Any]]:
    """Run fastino/gliner2.5-base-v1 directly via gliner2 AutoExtractor.batch_extract_long."""
    from gliner2 import AutoExtractor

    extractor = AutoExtractor.from_pretrained(model_name, local_files_only=True)
    extractor.eval()
    masked_texts = [mask_preserving_offsets(t["text"]) for t in turns]
    batch_results = extractor.batch_extract_long(
        masked_texts,
        GLINER_SCHEMAS,
        batch_size=8,
        threshold=threshold,
        include_spans=True,
        include_confidence=True,
        chunk_size=384,
        chunk_overlap=64,
    )
    return _parse_gliner_payload(turns, masked_texts, batch_results)


def shortest_path_or_inf(adj: dict[str, dict[str, float]], src: str, dst: str, cap: int = 5) -> int:
    """Breadth-first hop distance in unweighted projection of adj, capped at `cap`."""
    if src not in adj or dst not in adj:
        return 999
    if src == dst:
        return 0
    q: deque[tuple[str, int]] = deque([(src, 0)])
    visited = {src}
    while q:
        cur, dist = q.popleft()
        if dist >= cap:
            continue
        for nxt in sorted(adj[cur].keys()):
            if nxt == dst:
                return dist + 1
            if nxt not in visited:
                visited.add(nxt)
                q.append((nxt, dist + 1))
    return 999


DENSE_COMPONENT_LIMIT = 96
SUBSPACE_BLOCK_SIZE = 16
GOLDEN_RATIO_CONJ = 0.6180339887498949


def _mgs_orthonormalize(v_mat: np.ndarray, z0: np.ndarray) -> np.ndarray:
    """Two-pass Modified Gram-Schmidt orthogonal to analytic zero-mode z0."""
    cols = v_mat.shape[1]
    q_mat = np.zeros_like(v_mat)
    kept = 0
    for j in range(cols):
        v = v_mat[:, j].copy()
        for _ in range(2):
            v -= z0 * float(np.dot(z0, v))
            for i in range(kept):
                v -= q_mat[:, i] * float(np.dot(q_mat[:, i], v))
        nrm = float(np.linalg.norm(v))
        if nrm > 1e-10:
            q_mat[:, kept] = v / nrm
            kept += 1
    return q_mat[:, :kept]


def _sparse_lap_mul(
    m: int,
    edge_rows: np.ndarray,
    edge_cols: np.ndarray,
    norm_weights: np.ndarray,
    x_mat: np.ndarray,
) -> np.ndarray:
    """Compute (I - D^-1/2 A D^-1/2) @ X directly from directed edge arrays."""
    nx = np.zeros_like(x_mat)
    np.add.at(nx, edge_rows, norm_weights[:, None] * x_mat[edge_cols])
    return x_mat - nx


def _chebyshev_filter(
    m: int,
    edge_rows: np.ndarray,
    edge_cols: np.ndarray,
    norm_weights: np.ndarray,
    q_mat: np.ndarray,
    z0: np.ndarray,
    degree: int,
    low_cut: float,
    high_bound: float = 2.0,
) -> np.ndarray:
    """Amplify (0, low_cut) modes and damp [low_cut, high_bound] via 3-term Chebyshev recurrence."""
    center = 0.5 * (high_bound + low_cut)
    radius = 0.5 * (high_bound - low_cut)
    t_prev = q_mat
    lq = _sparse_lap_mul(m, edge_rows, edge_cols, norm_weights, q_mat)
    t_curr = (center * q_mat - lq) / radius
    t_curr -= np.outer(z0, z0 @ t_curr)
    for _ in range(2, degree + 1):
        lt = _sparse_lap_mul(m, edge_rows, edge_cols, norm_weights, t_curr)
        t_next = (2.0 / radius) * (center * t_curr - lt) - t_prev
        t_next -= np.outer(z0, z0 @ t_next)
        t_prev, t_curr = t_curr, t_next
    return _mgs_orthonormalize(t_curr, z0)


def solve_component_spectrum(
    comp_nodes: set[str] | list[str],
    adj: dict[str, dict[str, float]],
    max_modes: int = 12,
) -> tuple[dict[str, int], np.ndarray, np.ndarray]:
    """Solve one connected component's smallest non-trivial normalized Laplacian modes.

    - Components up to `DENSE_COMPONENT_LIMIT` (96) use exact dense symmetric eigensolve.
    - Larger components use stateless 3-pass Chebyshev-filtered subspace Rayleigh-Ritz
      orthogonalized against the exact analytic zero mode `z0_i = sqrt(deg_i) / ||sqrt(deg)||`,
      projecting onto a `16 x 16` symmetric matrix so Python and Rust execute identical
      deterministic steps in O(|E|) per dirty component with no sampling gaps.
    """
    nodes = sorted(comp_nodes)
    m = len(nodes)
    idx = {u: i for i, u in enumerate(nodes)}
    if m < 2:
        return idx, np.zeros(0, dtype=float), np.zeros((m, 0), dtype=float)

    if m <= DENSE_COMPONENT_LIMIT:
        a_mat = np.zeros((m, m), dtype=float)
        for u in nodes:
            iu = idx[u]
            for v, w in adj[u].items():
                if u != v and v in idx:
                    a_mat[iu, idx[v]] += w
        deg = a_mat.sum(axis=1)
        inv_sqrt = np.where(deg > 0.0, 1.0 / np.sqrt(np.maximum(deg, 1e-12)), 0.0)
        lap = np.eye(m) - (inv_sqrt[:, None] * a_mat * inv_sqrt[None, :])
        lap = 0.5 * (lap + lap.T)
        vals, vecs = np.linalg.eigh(lap)
        vals = np.clip(vals, 0.0, 2.0)
        mask = vals > 1e-7
        return idx, vals[mask][:max_modes], vecs[:, mask][:, :max_modes]

    deg = np.zeros(m, dtype=float)
    rows: list[int] = []
    cols: list[int] = []
    weights: list[float] = []
    for u in nodes:
        iu = idx[u]
        for v in sorted(adj[u].keys()):
            if u != v and v in idx:
                w = adj[u][v]
                iv = idx[v]
                rows.append(iu)
                cols.append(iv)
                weights.append(w)
                deg[iu] += w

    edge_rows = np.array(rows, dtype=np.int64)
    edge_cols = np.array(cols, dtype=np.int64)
    inv_sqrt = np.where(deg > 0.0, 1.0 / np.sqrt(np.maximum(deg, 1e-12)), 0.0)
    norm_weights = np.array(weights, dtype=float) * inv_sqrt[edge_rows] * inv_sqrt[edge_cols]

    z0 = np.sqrt(deg)
    z0 /= float(np.linalg.norm(z0))

    k = min(SUBSPACE_BLOCK_SIZE, m - 1)
    ii = np.arange(1, m + 1, dtype=float)[:, None]
    jj = np.arange(1, k + 1, dtype=float)[None, :]
    v0 = np.sin(ii * jj * GOLDEN_RATIO_CONJ)
    q_mat = _mgs_orthonormalize(v0, z0)
    q_mat = _chebyshev_filter(m, edge_rows, edge_cols, norm_weights, q_mat, z0, degree=10, low_cut=0.35)
    q_mat = _chebyshev_filter(m, edge_rows, edge_cols, norm_weights, q_mat, z0, degree=12, low_cut=0.12)
    q_mat = _chebyshev_filter(m, edge_rows, edge_cols, norm_weights, q_mat, z0, degree=12, low_cut=0.12)

    lq = _sparse_lap_mul(m, edge_rows, edge_cols, norm_weights, q_mat)
    h_proj = 0.5 * (q_mat.T @ lq + (q_mat.T @ lq).T)
    r_vals, r_vecs = np.linalg.eigh(h_proj)
    order = np.argsort(r_vals)
    r_vals = np.clip(r_vals[order], 0.0, 2.0)
    u_vecs = q_mat @ r_vecs[:, order]
    mask = r_vals > 1e-7
    return idx, r_vals[mask][:max_modes], u_vecs[:, mask][:, :max_modes]


def classify_regime(
    bridges: int,
    retractions: int,
    f_open: float,
    delta_s: float,
    delta_h: float,
) -> str:
    """Deterministic whole-turn regime label."""
    if bridges >= 2:
        return "regime/muse-bridge"
    if retractions > 0:
        return "regime/structural-retraction"
    if f_open >= 8.0 and delta_s < 2.0:
        return "regime/phase-boundary"
    if delta_h >= 2.1 and delta_s < 1.0:
        return "regime/clique-spin"
    return "regime/steady"


def run_trajectory(
    turns: list[dict[str, Any]],
    extracted_turns: list[dict[str, Any]],
    compute_spectrum: bool = True,
) -> list[dict[str, Any]]:
    """Advance G_t turn by turn and compute SPO claims, retractions, and spectral/flux scores."""
    first_seen: dict[str, int] = {}
    open_volatility: dict[str, float] = {}
    active_claims: dict[tuple[str, str], dict[str, str]] = {}
    adj: dict[str, dict[str, float]] = defaultdict(lambda: defaultdict(float))
    node_comp: dict[str, str] = {}
    comp_cache: dict[str, tuple[dict[str, int], np.ndarray, np.ndarray]] = {}

    results: list[dict[str, Any]] = []

    for t_idx, (t, ext) in enumerate(zip(turns, extracted_turns), 1):
        eid = t["event_id"]
        mentions = ext["mentions"]
        assertions = ext["assertions"]
        raw_retractions = ext["retractions"]
        open_q = ext["open_nodes"]

        prev_volatility = dict(open_volatility)
        turn_nodes = sorted({m["node"] for m in mentions})
        new_nodes: set[str] = set()
        for u in turn_nodes:
            if u not in first_seen:
                first_seen[u] = t_idx
                new_nodes.add(u)
                open_volatility[u] = 0.9 if u in open_q else 0.75
            elif u in open_q:
                open_volatility[u] = min(1.0, open_volatility.get(u, 0.3) + 0.25)

        bridges = 0
        span_bits = 0.0
        clique_edges = 0
        emitted_relations: list[dict[str, Any]] = []
        touched_nodes: set[str] = set()

        for e in assertions:
            u, pred, v = e["u"], e["p"], e["v"]
            dist_before = shortest_path_or_inf(adj, u, v)
            origin_u = first_seen.get(u, t_idx)
            origin_v = first_seen.get(v, t_idx)
            span = max(t_idx - origin_u, t_idx - origin_v)
            is_bridge = (origin_u < t_idx or origin_v < t_idx) and dist_before >= 4
            if is_bridge:
                bridges += 1
            if span >= 2:
                span_bits += math.log2(1.0 + span)
            if dist_before <= 2 and span <= 1:
                clique_edges += 1

            adj[u][v] += 1.0
            adj[v][u] += 1.0
            touched_nodes.add(u)
            touched_nodes.add(v)

            polarity = "question" if e["question"] else "assert"
            pair_key = (u, v) if u <= v else (v, u)
            if polarity == "assert":
                active_claims[pair_key] = {
                    "event_id": eid,
                    "subj": u,
                    "pred": pred,
                    "obj": v,
                    "polarity": "assert",
                }
            channel = "bridge" if (is_bridge or span >= 3) else ("open" if e["question"] or v in new_nodes else "local")
            emitted_relations.append({
                "subj": u,
                "pred": pred,
                "obj": v,
                "polarity": polarity,
                "head_span": e["u_span"],
                "tail_span": e["v_span"],
                "supersedes": None,
                "channel": channel,
                "span_turns": span,
                "score": e.get("score"),
            })

        retracted_hits = 0
        for r in raw_retractions:
            u, pred, v = r["u"], r["p"], r["v"]
            pair_key = (u, v) if u <= v else (v, u)
            prior = active_claims.pop(pair_key, None)
            if prior is None:
                # Targetless negative phrasing with no active asserted relation is not a retraction.
                continue
            retracted_hits += 1
            touched_nodes.add(u)
            touched_nodes.add(v)
            adj.get(u, {}).pop(v, None)
            adj.get(v, {}).pop(u, None)
            if u in adj and not adj[u]:
                del adj[u]
            if v in adj and not adj[v]:
                del adj[v]
            emitted_relations.append({
                "subj": u,
                "pred": pred,
                "obj": v,
                "polarity": "retract",
                "head_span": r["u_span"],
                "tail_span": r["v_span"],
                "supersedes": prior,
                "channel": "retract",
                "span_turns": 0,
                "score": r.get("score"),
            })

        resolved_vol = 0.0
        for u in turn_nodes:
            deg = len(adj[u]) if u in adj else 0
            new_d = 1.0 / (1.0 + 0.8 * deg)
            if u in open_q:
                new_d = min(1.0, new_d + 0.25)
            old_d = prev_volatility.get(u, new_d)
            if old_d > new_d and first_seen[u] < t_idx:
                resolved_vol += old_d - new_d
            open_volatility[u] = new_d

        if compute_spectrum and touched_nodes:
            invalid_roots = {node_comp[u] for u in touched_nodes if u in node_comp}
            recheck_nodes = set(touched_nodes)
            if invalid_roots:
                for w, rk in list(node_comp.items()):
                    if rk in invalid_roots:
                        recheck_nodes.add(w)
                        del node_comp[w]
                for rk in invalid_roots:
                    comp_cache.pop(rk, None)

            visited_comp: set[str] = set()
            for start in sorted(recheck_nodes):
                if start in visited_comp:
                    continue
                if start not in adj:
                    node_comp.pop(start, None)
                    continue
                q: deque[str] = deque([start])
                comp: set[str] = {start}
                visited_comp.add(start)
                while q:
                    cur = q.popleft()
                    for nb in adj[cur]:
                        if nb not in comp:
                            comp.add(nb)
                            visited_comp.add(nb)
                            q.append(nb)
                root_key = min(comp)
                for w in comp:
                    node_comp[w] = root_key
                comp_cache[root_key] = solve_component_spectrum(comp, adj)

        fiedler = 0.0
        if compute_spectrum and comp_cache:
            # Algebraic connectivity of the primary (largest) connected component; tie-break by root_key.
            primary_rk = max(comp_cache.keys(), key=lambda rk: (len(comp_cache[rk][0]), rk))
            primary_vals = comp_cache[primary_rk][1]
            if len(primary_vals) > 0:
                fiedler = float(primary_vals[0])

        im_flux_pos = 0.0
        if compute_spectrum:
            for e in assertions:
                u, v = e["u"], e["v"]
                rk = node_comp.get(u)
                if rk is not None and rk == node_comp.get(v) and rk in comp_cache:
                    c_idx, _, nt_vecs = comp_cache[rk]
                    if nt_vecs.shape[1] > 0:
                        tu = nt_vecs[c_idx[u]]
                        tv = nt_vecs[c_idx[v]]
                        nu = float(np.linalg.norm(tu))
                        nv = float(np.linalg.norm(tv))
                        if nu > 1e-9 and nv > 1e-9:
                            cos_phi = max(-1.0, min(1.0, float(np.dot(tu, tv)) / (nu * nv)))
                            sin_phi = math.sqrt(max(0.0, 1.0 - cos_phi * cos_phi))
                            deg_u = len(adj[u]) if u in adj else 0
                            deg_v = len(adj[v]) if v in adj else 0
                            ru = min(1.0, math.log1p(deg_u) / 2.5 + 0.2)
                            rv = min(1.0, math.log1p(deg_v) / 2.5 + 0.2)
                            du = open_volatility.get(u, 0.5)
                            dv = open_volatility.get(v, 0.5)
                            im_flux_pos += abs(ru * dv - rv * du) * sin_phi

        isolated_new = sum(1 for u in new_nodes if u not in adj or len(adj[u]) == 0)
        delta_s = round(1.5 * bridges + 0.45 * span_bits + 1.2 * resolved_vol, 3)
        f_open = round(0.6 * sum(open_volatility[u] for u in new_nodes) + 0.8 * im_flux_pos, 3)
        delta_h = round(0.7 * clique_edges + 0.4 * isolated_new, 3)
        max_span = max((r["span_turns"] for r in emitted_relations), default=0)
        fiedler_r = round(fiedler, 4)
        regime = classify_regime(bridges, retracted_hits, f_open, delta_s, delta_h)

        results.append({
            "turn_index": t_idx,
            "event_id": eid,
            "role": t.get("norm_role", t["role"]),
            "speaker_kind": t.get("speaker_kind", "human" if t["role"] == "user" else "assistant"),
            "author": t.get("author", ""),
            "text_len": len(t["text"]),
            "mentions": mentions,
            "relations": emitted_relations,
            "regime": regime,
            "delta_s": delta_s,
            "f_open": f_open,
            "delta_h": delta_h,
            "bridges": bridges,
            "retractions": retracted_hits,
            "max_span": max_span,
            "fiedler": fiedler_r,
        })
    return results


def findings_to_jsonl_rows(
    turns: list[dict[str, Any]],
    trajectory: list[dict[str, Any]],
    reader: str = READER_NAME,
) -> list[dict[str, Any]]:
    """Serialize trajectory into JSONL finding dicts and verify all seven door invariants."""
    seen_entities: set[tuple[str, int, int]] = set()
    seen_relations: set[tuple[str, str, str, str, str]] = set()
    rows: list[dict[str, Any]] = []

    for t, r in zip(turns, trajectory):
        raw_txt = t["text"]
        eid = r["event_id"]
        if not raw_txt:
            continue

        for m in r["mentions"]:
            s, e = int(m["start"]), int(m["end"])
            if not (0 <= s < e <= len(raw_txt)):
                raise ValueError(f"invalid mention span {s}..{e} on turn {eid}")
            if raw_txt[s:e] != m["surface"]:
                raise ValueError(f"surface mismatch on turn {eid}: {raw_txt[s:e]!r} != {m['surface']!r}")
            sig: dict[str, Any] = {"surface": m["surface"], "canonical": m["node"]}
            if m.get("score") is not None:
                sig["score"] = float(m["score"])
            seen_entities.add((eid, s, e))
            rows.append({
                "kind": "entity",
                "reader": reader,
                "event_type": m.get("event_type", "entity/concept"),
                "event_id": eid,
                "start": s,
                "end": e,
                "source_kind": "authored",
                "signal": sig,
            })

        for rel in r["relations"]:
            hs, he = rel["head_span"]
            ts_s, ts_e = rel["tail_span"]
            if (eid, hs, he) not in seen_entities or (eid, ts_s, ts_e) not in seen_entities:
                raise ValueError(f"relation endpoint missing from entity set on turn {eid}")
            pol = rel["polarity"]
            sup = rel["supersedes"]
            if pol == "retract" and sup is None:
                raise ValueError(f"retract relation missing supersedes on turn {eid}")
            if pol != "retract" and sup is not None:
                raise ValueError(f"non-retract relation carries supersedes on turn {eid}")
            if sup is not None:
                sup_key = (sup["event_id"], sup["subj"], sup["pred"], sup["obj"], sup["polarity"])
                if sup_key not in seen_relations:
                    raise ValueError(f"supersedes target {sup_key} not previously recorded")
            seen_relations.add((eid, rel["subj"], rel["pred"], rel["obj"], pol))
            rel_sig: dict[str, Any] = {
                "channel": rel["channel"],
                "span_turns": int(rel["span_turns"]),
            }
            if rel.get("score") is not None:
                rel_sig["score"] = float(rel["score"])
            rows.append({
                "kind": "relation",
                "reader": reader,
                "event_id": eid,
                "subj": rel["subj"],
                "pred": rel["pred"],
                "obj": rel["obj"],
                "polarity": pol,
                "head": {"event_id": eid, "start": hs, "end": he},
                "tail": {"event_id": eid, "start": ts_s, "end": ts_e},
                "supersedes": sup,
                "signal": rel_sig,
            })

        rows.append({
            "kind": "regime",
            "reader": reader,
            "event_type": r["regime"],
            "event_id": eid,
            "start": 0,
            "end": len(raw_txt),
            "source_kind": "authored",
            "signal": {
                "delta_s": r["delta_s"],
                "f_open": r["f_open"],
                "delta_h": r["delta_h"],
                "bridges": r["bridges"],
                "retractions": r["retractions"],
                "max_span": r["max_span"],
                "fiedler": r["fiedler"],
            },
        })
    return rows


def dyadic_muse_score(trajectory: list[dict[str, Any]]) -> float:
    """Order-sensitive dyadic synthesis score across adjacent (assistant -> human) turn pairs."""
    total = 0.0
    for i in range(len(trajectory) - 1):
        cur, nxt = trajectory[i], trajectory[i + 1]
        if cur.get("speaker_kind") == "assistant" and nxt.get("speaker_kind") == "human":
            shared = len({m["node"] for m in cur["mentions"]} & {m["node"] for m in nxt["mentions"]})
            total += nxt["delta_s"] * (0.25 + shared)
    return total


MASK64 = 0xFFFFFFFFFFFFFFFF


def splitmix64_next(state: int) -> tuple[int, int]:
    """Portable 64-bit SplitMix64 step (identical in Python u64 mask and Rust wrapping u64)."""
    state = (state + 0x9E3779B97F4A7C15) & MASK64
    z = state
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK64
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK64
    z = (z ^ (z >> 31)) & MASK64
    return state, z


def deterministic_shuffle_indices(n: int, state: int) -> tuple[int, list[int]]:
    """Portable Fisher-Yates shuffle driven by SplitMix64."""
    arr = list(range(n))
    for i in range(n - 1, 0, -1):
        state, rnd = splitmix64_next(state)
        j = rnd % (i + 1)
        arr[i], arr[j] = arr[j], arr[i]
    return state, arr


def dyadic_permutation_gate(
    turns: list[dict[str, Any]],
    extracted_turns: list[dict[str, Any]],
    forward_trajectory: list[dict[str, Any]],
    shuffles: int = 5,
    seed: int = 42,
) -> float:
    """Ratio of true-order dyadic synthesis to mean shuffled-order synthesis."""
    fwd = dyadic_muse_score(forward_trajectory)
    state = seed & MASK64
    null_scores: list[float] = []
    for _ in range(shuffles):
        state, perm = deterministic_shuffle_indices(len(turns), state)
        s_turns = [turns[i] for i in perm]
        s_ext = [extracted_turns[i] for i in perm]
        s_traj = run_trajectory(s_turns, s_ext, compute_spectrum=False)
        null_scores.append(dyadic_muse_score(s_traj))
    mean_null = sum(null_scores) / max(1, len(null_scores))
    return round(fwd / max(mean_null, 1e-6), 3)


def summarize_dyadic_by_author(trajectory: list[dict[str, Any]]) -> dict[str, dict[str, float]]:
    """Aggregate (a_t -> h_{t+1}) open-flux and structural-epiplexity gain by assistant author."""
    # Merge consecutive turns with identical speaker_kind and author; peer turns stay distinct
    # so assistant -> peer -> human does not mispair the peer or jump across the peer turn.
    merged: list[dict[str, Any]] = []
    for r in trajectory:
        if (
            merged
            and merged[-1].get("speaker_kind") == r.get("speaker_kind")
            and merged[-1]["author"] == r["author"]
        ):
            merged[-1]["delta_s"] = round(merged[-1]["delta_s"] + r["delta_s"], 3)
            merged[-1]["f_open"] = round(merged[-1]["f_open"] + r["f_open"], 3)
            merged[-1]["retractions"] += r["retractions"]
        else:
            merged.append(dict(r))

    grouped: dict[str, list[tuple[dict[str, Any], dict[str, Any]]]] = defaultdict(list)
    for i in range(len(merged) - 1):
        a_turn, h_turn = merged[i], merged[i + 1]
        if a_turn.get("speaker_kind") == "assistant" and h_turn.get("speaker_kind") == "human":
            grouped[a_turn["author"] or "unknown"].append((a_turn, h_turn))

    summary: dict[str, dict[str, float]] = {}
    for author, pairs in sorted(grouped.items()):
        n = len(pairs)
        summary[author] = {
            "pairs": n,
            "mean_assistant_f_open": round(sum(a["f_open"] for a, _ in pairs) / n, 3),
            "mean_human_delta_s": round(sum(h["delta_s"] for _, h in pairs) / n, 3),
            "human_retractions": sum(h["retractions"] for _, h in pairs),
        }
    return summary


def main() -> None:
    ap = argparse.ArgumentParser(description="Canonical Dyadic Conversational Graph Topology reference.")
    ap.add_argument("--input", required=True, type=Path, help="Input JSON list of {event_id, role, author, text}.")
    ap.add_argument("--output", required=True, type=Path, help="Output JSONL path for entity/relation/regime findings.")
    ap.add_argument("--summary-out", type=Path, help="Optional JSON summary output path.")
    ap.add_argument("--human-author", default=None, help="Explicit human author username (inferred when omitted).")
    ap.add_argument("--backend", choices=("pattern", "gliner-iris", "gliner-local"), default="pattern")
    ap.add_argument("--iris-url", default="http://127.0.0.1:1215/gliner2-extract")
    ap.add_argument("--threshold", type=float, default=0.48)
    args = ap.parse_args()

    raw_turns = json.loads(args.input.read_text(encoding="utf-8"))
    turns = filter_and_classify_turns(raw_turns, human_author=args.human_author)
    if args.backend == "pattern":
        extracted = extract_pattern_turns(turns)
    elif args.backend == "gliner-iris":
        extracted = extract_gliner_iris_turns(turns, iris_url=args.iris_url, threshold=args.threshold)
    else:
        extracted = extract_gliner_local_turns(turns, threshold=args.threshold)

    trajectory = run_trajectory(turns, extracted, compute_spectrum=True)
    rows = findings_to_jsonl_rows(turns, trajectory)

    args.output.parent.mkdir(parents=True, exist_ok=True)
    with args.output.open("w", encoding="utf-8") as fh:
        for row in rows:
            fh.write(json.dumps(row, ensure_ascii=False) + "\n")

    perm_gate = dyadic_permutation_gate(turns, extracted, trajectory)
    author_summary = summarize_dyadic_by_author(trajectory)
    report = {
        "backend": args.backend,
        "turns": len(turns),
        "jsonl_rows": len(rows),
        "permutation_gate_ratio": perm_gate,
        "by_assistant_author": author_summary,
    }
    if args.summary_out:
        args.summary_out.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
