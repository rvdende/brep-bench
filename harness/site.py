#!/usr/bin/env python3
"""Render the results as a static site (site/):

- board.json: every case and every kernel's outcome of it, in one file (its form is `board`'s);
- the board's pages, harness/web/ copied, the addresses of their scripts and of board.json
  versioned: the overview (index.html), the explorer of every case (explore.html) and a kernel's
  page (kernel.html?k=NAME), which read board.json;
- a badge for each kernel with results (badges/NAME.svg), for its own README: how many cases it
  passes and its mean time;
- a page for each case (cases/<case>.html), written here: its description (Markdown with LaTeX
  math, harness/markdown.py), its closed forms, its drawing, a table of every kernel's entry at a
  glance (outcome, errors, time and lines of code), and the entry picked (#k=NAME in the address picks one): its result in 3D, its time, its notes,
  its measures and its STL file, and its implementation, the code highlighted
  (harness/highlight.py).

Kernels are listed in kernels.json's order, everywhere: the board ranks nothing. Run
harness/draw first for the drawings. Standard library only."""
import hashlib
import html
import json
import math
import os
import re
import shutil
import statistics
import sys
import tomllib
import urllib.parse
from decimal import ROUND_HALF_UP, Decimal

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import step  # noqa: E402
from highlight import highlight, loc  # noqa: E402
import likeness  # noqa: E402
import markdown  # noqa: E402
from run import FROM_MESH, STEP_KEPT, STEP_SUFFIX, STL_KEPT, keep_file  # noqa: E402
from suite import ROOT, cases as read_cases, kernels as read_kernels, source  # noqa: E402
SITE = os.path.join(ROOT, "site")
REPO = "https://github.com/bmander/brep-bench"
WEB = os.path.join(ROOT, "harness", "web")
OUTCOMES = ["pass", "built", "refused", "wrong", "crashed", "timeout", "missing"]
# an outcome's letter in board.json
CODES = {"pass": "p", "built": "b", "refused": "r", "wrong": "w", "crashed": "c", "timeout": "t",
         "missing": "."}
THREE = "https://cdn.jsdelivr.net/npm/three@0.161.0"
# Open CASCADE for the browser, which meshes a STEP file's faces for the viewer
OCCT_JS = "https://cdn.jsdelivr.net/npm/occt-import-js@0.0.23/dist"
KATEX = "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist"

def head(title, description, depth, v=""):
    up = "../" * depth
    return [
        "<!doctype html><html lang=en><head><meta charset=utf-8>",
        "<meta name=viewport content='width=device-width, initial-scale=1'>",
        f"<title>{html.escape(title)}</title>",
        f"<meta name=description content='{html.escape(description)}'>",
        f"<link rel=stylesheet href='{up}style.css{v}'>",
        f"<link rel=icon href='{up}favicon.ico' sizes=32x32>",
        f"<link rel=icon href='{up}favicon.svg' type='image/svg+xml'>",
        f"<link rel=apple-touch-icon href='{up}apple-touch-icon.png'></head><body>",
        f"<nav class=top><a href='{up}index.html'>brep-bench</a>"
        f"<a href='{up}explore.html'>Cases</a><a href='{up}performance.html'>Performance</a>"
        f"<a href='{REPO}'>Source</a></nav>",
    ]


def load():
    registry = {k["name"]: k for k in read_kernels()}
    results = []
    rdir = os.path.join(ROOT, "results")
    for name in sorted(os.listdir(rdir)) if os.path.isdir(rdir) else []:
        if name.endswith(".json"):
            with open(os.path.join(rdir, name)) as f:
                r = json.load(f)
            r.setdefault("kernel", r.get("adapter"))
            # a kernel taken out of kernels.json is off the board, whatever results it left
            # (the Actions cache keeps them)
            if r["kernel"] not in registry:
                continue
            # each case's row by id, and what the kernel's implementations work around and which
            # are flagged elegant, read once
            r["rows"] = {c["case"]: c for c in r["cases"]}
            r["workarounds"] = flags(registry[r["kernel"]], WORKAROUNDS)
            r["elegance"] = flags(registry[r["kernel"]], ELEGANCE)
            results.append(r)
    # kernels.json's order: the board ranks nothing
    order = {name: i for i, name in enumerate(registry)}
    results.sort(key=lambda r: order[r["kernel"]])
    faceting(results)
    cases = {c["id"]: c for c in read_cases()}
    drawings = {}
    index = os.path.join(SITE, "drawings", "index.json")
    if os.path.exists(index):
        with open(index) as f:
            drawings = json.load(f)
    return registry, results, cases, drawings


# a kernel's flags of its implementations, beside its runner (SPEC.md): what each works around, and
# what makes each it calls elegant
WORKAROUNDS = "workarounds.toml"
ELEGANCE = "elegance.toml"


# A solid is marked faceted where it has at least FACETED_TIMES as many faces as the median of
# the other kernels' solids of the same case, and at least FACETED_LEAST faces: a mesh stored as
# B-rep faces, a flat face for every triangle or two, where the others bound the same solid by a
# few curved faces. Kernels split faces differently (a cylinder cut in two at its seam, a face
# split where a Boolean crossed it), but by a few times, not tenfold. The counts are the runners'
# own `faces` (SPEC.md), so the mark is the board's reading of them, not a grade.
FACETED_TIMES = 10
FACETED_LEAST = 50


def face_count(row):
    """How many faces a result's solid has: by its STEP file where it wrote one (harness/step.py),
    else by its runner's word; None where it built none or neither says."""
    if not row or row["outcome"] not in ("pass", "built", "wrong"):
        return None
    made = row.get("step") or {}
    if made.get("faces"):
        return made["faces"]
    faces = row.get("faces")
    # (by kind from a runner's reply; a count alone where the harness measured the STEP)
    return (sum(faces.values()) if isinstance(faces, dict) else faces) or None


def faceting(results):
    """Marks each result faceted or not: sets each kernel's `faceted`, by case id, to the median
    of the other kernels' face counts where its own solid is faceted (see FACETED_TIMES)."""
    by_case = {}
    for r in results:
        for cid, row in r["rows"].items():
            n = face_count(row)
            if n is not None:
                by_case.setdefault(cid, []).append((r["kernel"], n))
    for r in results:
        r["faceted"] = {}
        for cid, row in r["rows"].items():
            n = face_count(row)
            others = [m for k, m in by_case.get(cid, []) if k != r["kernel"]]
            if n is None or not others or n < FACETED_LEAST:
                continue
            median = statistics.median(others)
            if n >= FACETED_TIMES * median:
                r["faceted"][cid] = median


def flags(kernel, name):
    """`kernel`'s flags in its file `name` (WORKAROUNDS or ELEGANCE), by case id, or nothing."""
    path = os.path.join(ROOT, "kernels", kernel.get("name", ""), name)
    if not os.path.exists(path):
        return {}
    with open(path, "rb") as f:
        return tomllib.load(f)


def board(registry, results, cases, drawings):
    """Everything the board's pages show, as one JSON object:

    - `kernels`: every kernel in kernels.json, in its order, with what kernels.json says of it
      and, where it has results, its `version` and `run`;
    - `cases`: every case in id order, each `[id, title, [tag], settled, drawn]`, a tag by its
      index in `tags`, `settled` and `drawn` 1 or 0;
    - `results`: by kernel, its outcome of each case in `cases`' order, as a string of one letter
      a case (`codes`), with lists in the same order of what each run cost (null where it has no
      row, or the run was not measured so): its wall-clock `seconds`, its `cpu` seconds, its
      peak memory in megabytes (`mb`) and its wall-clock seconds on one core alone (`one`), and
      the kernel's own of each time, between its runner's pauses (`own`, `ownCpu`, `ownOne`,
      each left out where no run paused, and null where that run did not); and
      of its `why`, its `workaround` and its `elegance` (indices in `reasons`, `workarounds` and
      `elegance`, -1 for none),
      and the lines of code of its implementation of each case (`loc`, null where it has none),
      and the decimal places its times were kept to (`places`: 3, milliseconds, for a row from
      before run.py kept microseconds; null where it has no row), and how many faces its solid
      has by its runner's word (`faces`, null where it built none or did not say) and, where
      that solid is faceted, the median of the other kernels' (`faceted`, else null; see
      FACETED_TIMES); and, for a kernel whose runner writes STEP, its STEP verdict of each case
      as a string of one letter a case (`step`, the letters `stepVerdicts` keys, `-` where it
      built no solid) and why where its writer refused or the run failed (`stepWhy`, indices in
      `stepReasons`, -1 for none). A kernel's `step` is kernels.json's: true where its runner
      writes STEP, why not where its kernel cannot, absent where it has not been set up to.
      A kernel's `host` is the machine its last run was made on, and its `startup` what starting
      its runner cost there, building nothing (`seconds`, `cpu`, `mb`, and `one` on one core);
      its `binary` is the size of its binary (`bytes`, `files`), and `of` what kernels.json counts
      in it. Its `across` is, for each parameterized case it ran at other numbers (SPEC.md, "A
      parameterized case"), by id: its count of each outcome of the probes (`probes`) and of the
      secret set (`secret`, absent where none ran), and, where its public outcome is not wrong,
      each probe it got wrong (`wrong`, each [name, the numbers it moved, why]) and how many
      probes and secret instances it got wrong (`nearby`).
    """
    ids = sorted(cases)
    tags = sorted({t for c in cases.values() for t in c["tags"]})
    tag_ix = {t: i for i, t in enumerate(tags)}
    strings = {"reasons": {}, "workarounds": {}, "elegance": {}, "stepReasons": {}}

    def intern(table, text):
        if not text:
            return -1
        return strings[table].setdefault(text, len(strings[table]))

    kernels = []
    out = {}
    ran = {r["kernel"]: r for r in results}
    for name in registry:
        a = registry[name]
        k = {"name": name}
        for field, key in (("kernel", "home"), ("license", "license"), ("backend", "backend"),
                           ("frontend", "frontend"), ("note", "note"), ("software", "software"),
                           ("reference", "reference"), ("step", "step")):
            if a.get(field):
                k[key] = a[field]
        r = ran.get(name)
        if r:
            k["version"] = r.get("version") or ""
            k["run"] = r.get("run") or ""
            k["measured"] = r.get("measured") or a.get("measured") or "exact"
            if r.get("host"):
                k["host"] = r["host"]
            if r.get("binary"):
                k["binary"] = r["binary"]
            start = r.get("startup")
            if start:
                k["startup"] = {key: start.get(field) for key, field in COSTS.items()}
            codes, why, worked, neat, lines, places = [], [], [], [], [], []
            across = {}
            faces, faceted, steps, step_why = [], [], [], []
            spent = {key: [] for key in RUN_COSTS}
            for cid in ids:
                row = r["rows"].get(cid)
                if row is None:
                    codes.append(CODES["missing"])
                    for key in RUN_COSTS:
                        spent[key].append(None)
                    why.append(-1)
                    worked.append(-1)
                    neat.append(-1)
                    lines.append(None)
                    places.append(None)
                    faces.append(None)
                    faceted.append(None)
                    steps.append("-")
                    step_why.append(-1)
                    continue
                codes.append(CODES[row["outcome"]])
                # a missing case has no run, whatever an older row says of its time
                for key, field in RUN_COSTS.items():
                    spent[key].append(None if row["outcome"] == "missing" else row.get(field))
                why.append(intern("reasons", row.get("why")))
                worked.append(intern("workarounds", r["workarounds"].get(cid)))
                neat.append(intern("elegance", r["elegance"].get(cid)))
                lines.append(lines_of(a, cid))
                places.append(row.get("time_places", 3))
                faces.append(face_count(row))
                faceted.append(r["faceted"].get(cid))
                verdict = step_verdict(row, a.get("step"))
                steps.append(STEP_VERDICTS[verdict][0] if verdict else "-")
                fam = cases[cid].get("family")
                if fam and row.get("probes"):
                    en = {"row": row, "outcome": row["outcome"]}
                    across[cid] = {"probes": tallied(en, "probes")}
                    if row.get("secret"):
                        across[cid]["secret"] = row["secret"]["tally"]
                    if row["outcome"] != "wrong":
                        across[cid]["wrong"] = [[p["name"], moved(p["params"], fam.public),
                                                 p["why"]] for p in row["probes"]
                                                if p["outcome"] == "wrong"]
                        # and the secret instances it got wrong, counted
                        across[cid]["nearby"] = (len(across[cid]["wrong"])
                                                 + across[cid].get("secret", {}).get("wrong", 0))
                made = row.get("step") or {}
                step_why.append(intern("stepReasons", made.get("refused") or made.get("error"))
                                if verdict in ("refused", "failed") else -1)
            # the kernel's own times only where some run paused for them (its warm start)
            for key in OWN_COSTS:
                if all(x is None for x in spent[key]):
                    del spent[key]
            out[name] = {"codes": "".join(codes), **spent, "why": why, "workaround": worked,
                         "elegance": neat, "loc": lines, "places": places, "faces": faces,
                         "faceted": faceted}
            if across:
                out[name]["across"] = across
            if a.get("step") is True:
                out[name]["step"] = "".join(steps)
                out[name]["stepWhy"] = step_why
        elif not a.get("command"):
            k["awaiting"] = True
        kernels.append(k)
    return {
        "repo": REPO,
        "outcomes": {o: CODES[o] for o in OUTCOMES},
        "kernels": kernels,
        "tags": tags,
        "cases": [[cid, cases[cid]["title"], [tag_ix[t] for t in cases[cid]["tags"]],
                   int(cases[cid]["expect"] is not None), int(cid in drawings)] for cid in ids],
        "results": out,
        "reasons": list(strings["reasons"]),
        "workarounds": list(strings["workarounds"]),
        "elegance": list(strings["elegance"]),
        "stepReasons": list(strings["stepReasons"]),
        "stepVerdicts": {v[0]: k for k, v in STEP_VERDICTS.items()},
    }


def lines_of(kernel, cid):
    """The lines of code of `kernel`'s implementation of case `cid`, or None if it has none."""
    src = source(kernel, cid)
    if not src or not os.path.exists(src):
        return None
    with open(src, encoding="utf-8") as f:
        return loc(f.read(), src)


# what a run cost: each measure's name on the board, and the field of a result's row it is read from
COSTS = {"seconds": "seconds", "cpu": "cpu_seconds", "mb": "peak_mb", "one": "one_core_seconds"}
# and the kernel's own, between the runner's pauses (its warm start, SPEC.md "A runner"): none
# where it did not pause, and the board takes the run's less its start-up instead
OWN_COSTS = {"own": "own_seconds", "ownCpu": "own_cpu_seconds", "ownOne": "one_core_own_seconds"}
RUN_COSTS = {**COSTS, **OWN_COSTS}


def half_up(x, places):
    """`x` to `places` decimal places, a tie rounded up, as JavaScript's toFixed, toPrecision and
    Math.round round (Python's round and format round a tie to the even digit)."""
    return Decimal(x).quantize(Decimal(1).scaleb(-places), rounding=ROUND_HALF_UP)


def seconds_text(x):
    """A time in seconds as the board's tables show it (board.js's secondsText): 0, 4.2 µs, 42 µs,
    420 µs, 3.7 ms, 420 ms, 4.21 s, 12.3 s; under a microsecond, 42 ns, 420 ns; above 0 but under
    a nanosecond, <1 ns."""
    if x <= 0:
        return "0"
    if x < 1e-9:
        return "<1 ns"
    if x < 1e-6:
        ns = x * 1e9  # to two figures, as toPrecision(2) and Number() write it
        return f"{half_up(ns, 1 if ns < 10 else 0 if ns < 100 else -1).normalize():f} ns"
    if x < 1e-3:
        us = x * 1e6  # to two figures, as toPrecision(2) and Number() write it
        return f"{half_up(us, 1 if us < 10 else 0 if us < 100 else -1).normalize():f} µs"
    if x < 0.01:
        ms = x * 1000  # to two figures, as toPrecision(2) and Number() write it
        return f"{half_up(ms, 2 if ms < 1 else 1).normalize():f} ms"
    if x < 1:
        return f"{half_up(x * 1000, 0)} ms"
    return f"{half_up(x, 2)} s" if x < 10 else f"{half_up(x, 1)} s"


def megabytes_text(x):
    return f"{x:g} MB"


def spent(en, field, text):
    """An entry's measure of its run for the case page, as `text` writes it: nothing where it has
    not run, a dash where it was not measured."""
    if en["outcome"] in ("missing", "reference"):
        return ""
    x = en["row"].get(field)
    return "<span class=muted>–</span>" if x is None else text(x)


def relative(got, want):
    if got is None:
        return ""
    return f"{abs(got - want) / max(abs(want), 1e-12):.1e}"


def stl_tris(path):
    """The triangles of a kept STL file (harness/stl.py)."""
    from stl import read
    return read(path)


def case_page(c, registry, results, drawing, prev=None, after=None, v=""):
    """`prev` and `after`: the cases before and after this one in its category, or None; `v`
    the version the board's scripts are addressed with (`web`'s)."""
    e = html.escape
    q = urllib.parse.quote
    cid = c["id"]
    category = cid.rpartition("/")[0]
    depth = cid.count("/") + 1
    up = "../" * depth
    out = head(f"{c['title']} · brep-bench", f"The brep-bench case {cid}: its description, its "
               "drawing, and each kernel's entry: its result in 3D, its measures and its code.",
               depth, v)
    steps = [f"<a href='{up}explore.html?cat={q(category)}'>{e(category)}</a>"]
    if prev:
        steps.append(f"<a href='{up}cases/{e(prev)}.html' rel=prev>← "
                     f"{e(prev.rpartition('/')[2])}</a>")
    if after:
        steps.append(f"<a href='{up}cases/{e(after)}.html' rel=next>"
                     f"{e(after.rpartition('/')[2])} →</a>")
    out.append(f"<p class=muted>{' · '.join(steps)}</p>")
    tags = ", ".join(f"<a href='{up}explore.html?tag={q(t)}'>{e(t)}</a>" for t in c["tags"])
    out.append(f"<h1>{e(c['title'])}</h1><p class=muted>{e(cid)} · {tags}</p>")
    # the description is Markdown, its math typeset by KaTeX like the closed forms (TEX)
    description = markdown.render(c["description"])
    out.append(f"<div class=description>{description}</div>")
    exp = c["expect"]
    # a challenge (SPEC.md): open only to the kernels that pass the case it requires
    if c.get("requires"):
        need = c["requires"]
        open_ = [r["kernel"] for r in results
                 if (r["rows"].get(need) or {}).get("outcome") == "pass"]
        who = (f"Open now to {', '.join(e(k) for k in open_)}." if open_
               else "No kernel passes it yet.")
        out.append("<p><strong>A challenge.</strong> This case is open only to a kernel that passes "
                   f"<a href='{up}cases/{e(need)}.html'>{e(need)}</a>, which builds the solid it "
                   f"starts from as it did there; for the rest it is locked. {who}</p>")
    if c.get("timeout"):
        out.append(f"<p><strong>Its own time limit.</strong> A run of this case may take "
                   f"{c['timeout']:g} s.</p>")
    # a reference shape (SPEC.md): each result's likeness to it, shown beside its lines
    ref_path, mesh_path = likeness.reference(c), likeness.reference_mesh(c)
    ref = likeness.triangles(mesh_path) if mesh_path else None
    if ref is not None:
        out.append("<p><strong>A reference shape.</strong> This case's solid is the one in "
                   f"<a href='{REPO}/blob/main/cases/{e(category)}/"
                   f"{e(os.path.basename(ref_path))}'>{e(os.path.basename(ref_path))}</a>: a "
                   "pass is that solid, its measures below. Beside each result is how near it "
                   "came, its <em>likeness</em>, the volume it holds in common with the reference "
                   "over the volume either holds (1 for the same solid), and its lines of "
                   "code.</p>")
    if exp is None and ref is None:
        out.append("<p><strong>Unsettled.</strong> This solid has no closed form, and no two kernels "
                   "yet agree on it to 1e-8, so it has no answer to grade against. Below is what each "
                   "kernel builds: <em>built</em> means a watertight, consistently oriented solid, "
                   "whatever its measures; the table says which kernels agree with which.</p>")
    elif exp is not None:
        out.append("<div class=scroll><table data-nosort><tr><th></th><th>expected</th>"
                   "<th>closed form</th></tr>")
        for key in [k for k in ("volume", "area", "centroid", "inertia") if k in exp]:
            x = exp[key]
            # the closed form typeset by KaTeX, with the case's own words until it loads (and
            # where there is no closed form)
            form = (f"<td class=closed title='{e(x['exact'])}'><span class=tex "
                    f"data-tex='{e(x['tex'])}'>{e(x['exact'])}</span></td>" if x["tex"]
                    else f"<td class='muted why'>{e(x['exact'])}</td>")
            shown = (f"{x['value']:.10g}" if isinstance(x["value"], (int, float)) else
                     "<br>".join(", ".join(f"{v:.8g}" for v in row) for row in x["value"])
                     if isinstance(x["value"][0], list) else
                     ", ".join(f"{v:.8g}" for v in x["value"]))
            out.append(f"<tr><td>{key}</td><td>{shown}</td>{form}</tr>")
        out.append("</table></div>")
        if c.get("tolerance"):
            out.append(f"<p class=muted>A pass is within {c['tolerance']:g} of these, not the "
                       "usual 1e-6: the case says why.</p>")
    if c.get("family"):
        out.append(parameters_section(c["family"]))


    if drawing:
        d = f"{up}drawings/{e(cid)}"
        sz = drawing["sizes"]
        def fig(view, label, cls=""):
            w, h = sz[view]
            if view == "iso":
                # shown as wide as the right view, so the sheet's columns line up
                w, h = sz["right"][0], round(h * sz["right"][0] / w)
            return (f"<figure class='{cls}'><img class=paper src='{d}/{view}.png' width={w} "
                    f"height={h} alt='{label} view'><figcaption>{label}</figcaption></figure>")
        out.append("<h2>Drawing</h2>")
        out.append("<div class=scroll><div class=sheet>" + fig("top", "Top", "up") +
                   fig("iso", "Isometric", "up") + fig("front", "Front") + fig("right", "Right") +
                   "</div></div>")
        out.append(f"<p class=muted>Third-angle projection, the three views at one scale. Drawn "
                   f"from {e(drawing['from'])}'s result, which passed.</p>")

    # an entry for each kernel with results, in kernels.json's order: its result, its triangles and
    # its code
    entries = []
    for r in results:
        name = r["kernel"]
        row = r["rows"].get(cid)
        stl = os.path.join(ROOT, "results", "meshes", name, cid + ".stl")
        has_stl = bool(row) and os.path.exists(stl)
        # its STEP file, what the viewer shows where the run kept it (run.py's STEP_KEPT),
        # gzipped, or unzipped as a run before STEP_SUFFIX kept it
        step_href = step_mb = None
        kept = [x for x in (STEP_SUFFIX, ".step") if os.path.exists(stl[:-len(".stl")] + x)]
        if row and (row.get("step") or {}).get("faces") and kept:
            keep_file(stl[:-len(".stl")] + kept[0],
                      os.path.join(SITE, "meshes", name, cid + kept[0]))
            step_href = versioned(f"{up}meshes/{e(name)}/{e(cid)}{kept[0]}",
                                  stl[:-len(".stl")] + kept[0])
            step_mb = os.path.getsize(stl[:-len(".stl")] + kept[0]) / 1e6
        # its triangles, copied into the site only where it has no STEP file there: GitHub Pages
        # publishes at most 1 GB, and the triangles of every result came to some 6 GB
        href = mb = None
        if has_stl and not step_href:
            keep_file(stl, os.path.join(SITE, "meshes", name, cid + ".stl"))
            href = versioned(f"{up}meshes/{e(name)}/{e(cid)}.stl", stl)
            mb = os.path.getsize(stl) / 1e6
        src = source(registry.get(name, {}), cid)
        code = None
        if src and os.path.exists(src):
            with open(src, encoding="utf-8") as f:
                code = f.read()
        o = row["outcome"] if row else "missing"
        wa = r["workarounds"].get(cid)
        neat = r["elegance"].get(cid)
        facets = r["faceted"].get(cid)
        entries.append({"name": name, "row": row, "outcome": o, "stl": href, "mb": mb,
                        "step": step_href, "step_mb": step_mb,
                        "writes": registry.get(name, {}).get("step"),
                        "wa": wa,
                        "neat": neat, "facets": facets, "src": src, "code": code,
                        "loc": None if code is None else loc(code, src),
                        "label": "–" if o == "missing" else
                                 o + (" †" if wa else "") + (" ✦" if neat else "")
                                 + (" ▦" if facets is not None else "")
                                 + (" ⚠" if wrong_nearby({"row": row, "outcome": o}) else ""),
                        "measures": measures(row),
                        # a parameterized case's public numbers, which its probes move
                        "public": c["family"].public if c.get("family") else None,
                        "likeness": likeness.likeness(stl_tris(stl), ref)["iou"]
                                    if ref is not None and has_stl else None})
    # which other results each agrees with
    for en in entries:
        en["friends"] = [o["name"] for o in entries if o is not en
                         and agree(en["measures"], o["measures"])]
    # whether any entry has a solid to show: its STEP file, or else its triangles
    def solid(en):
        return bool(en["step"] or en["stl"])
    # a reference shape is an entry of its own, first: its solid, to look at beside the
    # kernels' (and over them, in the viewer), graded against nothing
    ref_en = reference_entry(c, ref_path, mesh_path, up) if ref is not None else None
    kernels_shown = entries
    if ref_en:
        entries = [ref_en] + entries
    has_view = any(solid(en) for en in entries)

    out.append("<h2 id=results>Results</h2>")
    if not entries:
        out.append("<p class=muted>No kernel has run it yet.</p>")
    else:
        # the entry shown first: a pass with a solid to show, else any result with one, else
        # any result at all (the first such, in kernels.json's order); #k=NAME picks another
        shown = max(kernels_shown, key=lambda en: (en["outcome"] == "pass" and solid(en),
                                                   solid(en), bool(en["row"])),
                    default=ref_en)
        # where no kernel left a solid to show, the reference's is shown
        if ref_en and not solid(shown):
            shown = ref_en

        # every entry at a glance, a column each; a click on any of its cells picks it
        def value(en, i):
            m = en["measures"]
            if m is None:
                return ""
            return relative(m[i], exp[KEYS[i]]["value"]) if exp else f"{m[i]:.6g}"
        # each row's head, its cells' tag, class and content, and the field of a result's row its
        # cells sort by (sort.js), where their text is in units
        rows = [
            ("<th></th>", "th", lambda en: "k", lambda en: e(en["name"]), None),
            ("<th scope=row>outcome</th>", "td", lambda en: f"cell {en['outcome']}",
             lambda en: e(en["label"]), None),
            ("<th scope=row title='relative error'>volume err.</th>" if exp
             else "<th scope=row>volume</th>", "td", None, lambda en: value(en, 0), None),
            ("<th scope=row title='relative error'>area err.</th>" if exp
             else "<th scope=row>area</th>", "td", None, lambda en: value(en, 1), None),
            ("<th scope=row>time</th>", "td", None, lambda en: spent(en, "seconds", seconds_text),
             "seconds"),
            ("<th scope=row title='user and system time, over every thread'>CPU time</th>", "td",
             None, lambda en: spent(en, "cpu_seconds", seconds_text), "cpu_seconds"),
            ("<th scope=row title='the most memory the runner held resident at once'>memory</th>",
             "td", None, lambda en: spent(en, "peak_mb", megabytes_text), "peak_mb"),
            ("<th scope=row title='lines of code, comments and blank lines left out'>LOC</th>",
             "td", None, lambda en: "" if en["loc"] is None else str(en["loc"]), None),
        ]
        if c.get("family"):
            rows[2:2] = [
                ("<th scope=row title='its probes passed, of those it ran: the case at other "
                 "numbers, public'>probes</th>", "td", lambda en: instance_class(en, "probes"),
                 lambda en: instance_text(en, "probes"), None),
                ("<th scope=row title='its secret instances passed, of those it ran: the case at "
                 "numbers no one sees until they are revealed'>secret</th>", "td",
                 lambda en: instance_class(en, "secret"), lambda en: instance_text(en, "secret"),
                 None),
            ]
        if ref is not None:
            rows.insert(2, ("<th scope=row title='the volume in common with the reference over "
                            "the volume either holds'>likeness</th>", "td", None,
                            lambda en: "" if en["likeness"] is None else f"{en['likeness']:.4f}",
                            None))
        out.append(f"<div class=scroll><table class=entries data-sort=columns "
                   f"data-default='{e(shown['name'])}'>")
        def key(en, field):
            x = en["row"].get(field) if field and en["row"] else None
            return "" if x is None else f" data-v='{x!r}'"
        for head_cell, tag, cls, body, field in rows:
            out.append("<tr>" + head_cell + "".join(
                f"<{tag} class='{cls(en) if cls else ''}' data-k='{e(en['name'])}'"
                f"{key(en, field)}>"
                f"<a href='#k={e(q(en['name']))}'>{body(en)}</a></{tag}>" for en in entries) +
                "</tr>")
        out.append("</table></div>")
        neat = " ✦ an elegant solution." if any(en["neat"] for en in entries) else ""
        facets = (" ▦ a faceted solid: a mesh stored as B-rep faces." if
                  any(en["facets"] is not None for en in entries) else "")
        ref_note = (" <em>reference</em> is the original solid, not a kernel's result; "
                    "<em>Overlay reference</em> under the viewer draws it over whichever entry "
                    "is picked." if ref_en else "")
        nearby = (" ⚠ wrong at some other numbers of this case, where its outcome above is not "
                  "wrong." if any(wrong_nearby(en) for en in entries) else "")
        across = (" <em>probes</em> and <em>secret</em> count the instances of the case at other "
                  "numbers that passed; each cell takes the worst outcome among them. The case's "
                  "grade is its public instance's alone." if c.get("family") else "")
        out.append(f"<p class=muted>† works around a missing feature.{neat}{facets}{nearby}"
                   f"{ref_note}{across} Pick an entry to see its solid, its measures and its "
                   "code.</p>")

        # the entry picked (the page's script shows it): its solid in 3D, its time, its notes,
        # its data and its code
        out.append("<div class=pick role=group aria-label='Whose entry'>" + "".join(
            f"<button type=button data-k='{e(en['name'])}'>{e(en['name'])} "
            f"<span class=muted>{e(en['label'])}</span></button>" for en in entries) + "</div>")
        if has_view:
            # what the viewer draws: the entry's B-rep, its STEP file's faces, each colored by its
            # surface, its edges drawn between them; only where it has no STEP file to show (its
            # kernel wrote none, or it was too large to keep: `unshown` says which), its triangles
            # instead, the only entries whose triangles the site keeps
            out.append("<div id=view hidden" + (f" data-reference='{ref_en['stl']}'" if ref_en
                                                else "") + "><div class=stage><canvas id=viewer></canvas>"
                       # what is being done while the solid is downloaded, read and meshed
                       # (and while the viewer's own script loads), so the canvas is not
                       # left blank: a ring, which the viewer fills as far as the work has
                       # come or leaves turning, and the stage of the work under it
                       "<div class='loading turning' id=loading><span class=gauge "
                       "role=progressbar aria-label='Loading the 3D model'><svg "
                       "viewBox='0 0 44 44' aria-hidden=true><circle cx=22 cy=22 r=19 />"
                       "<circle class=bar cx=22 cy=22 r=19 pathLength=100 /></svg>"
                       "<span class=percent aria-hidden=true></span></span>"
                       "<span class=task role=status>Loading the viewer</span>"
                       "<span class=detail></span></div></div>"
                       "<p class=legend id=kinds hidden></p>"
                       # a B-spline surface's control net, drawn over its faces at a click
                       "<p class=legend id=nets hidden><button type=button class=chip "
                       "title='Draw the control points of each B-spline "
                       "surface, joined in rows along u and along v, faint where the solid "
                       "hides them'>Control nets</button> <span></span></p>"
                       # a reference shape's triangles, drawn over the entry picked
                       "<p class=legend id=overlay hidden><button type=button class=chip "
                       "title=\"Draw the reference's solid over the entry picked, tinted and "
                       "see-through: where the tint shows, the reference stands out of the "
                       "entry's solid\">Overlay reference</button> <span class=muted></span></p>"
                       "<p class=muted id=faces-note hidden>Drag to turn, scroll or pinch to zoom, "
                       "right-drag to move. The solid as its STEP file has it, meshed in the "
                       "browser by Open CASCADE (occt-import-js): each face colored by the kind "
                       "of its surface, and the edges that bound each face drawn between "
                       "them.</p><p class=muted id=meshing hidden></p>"
                       "<p class=muted id=mesh-note hidden><span id=mesh-why></span> "
                       "Drag to turn, scroll or pinch to zoom, right-drag to move. Black lines "
                       "are where the surface turns sharply; red ones, seen through the solid, "
                       "are open edges, where the mesh is not closed.</p></div>")
        out += [reference_section(en, exp) if en is ref_en else entry(en, exp)
                for en in entries]
        out.append(PICK)
        if c.get("family"):
            out.append(probes_section(c["family"], kernels_shown))

    out.append(f"<p class=muted><a href='{REPO}/blob/main/cases/{e(cid)}.md'>{e(cid)}.md</a>, "
               "the case as written.</p>")
    # the viewer's import map before any module script: a browser that takes one map only
    # (Safari, Firefox before 138, Chrome before 133) ignores a map added after a module has
    # begun to load, and three.js cannot then be named
    if has_view:
        out.append(VIEWER.replace("{cdn}", THREE).replace("{occt}", OCCT_JS)
                   .replace("{mesher}", f"{up}mesher.js{v}"))
    if entries:
        # the table of entries sorted by a click on a row's head (the board's sort.js)
        out.append(f"<script type=module>import {{ sortable }} from '{up}sort.js{v}'; "
                   "sortable(document);</script>")
    if (exp and any(exp[k]["tex"] for k in exp)) or "class='math" in description:
        out.append(TEX.replace("{cdn}", KATEX))
    out.append("</body></html>")
    path = os.path.join(SITE, "cases", cid + ".html")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write("\n".join(out))


# a parameterized case (SPEC.md, "A parameterized case"): its numbers, its probes and its secret
# set, on its page

# an outcome as the marks colour it: wrong, crashed and timeout share the red
def mark(o):
    return "failed" if o in ("wrong", "crashed", "timeout") else o


# the order of outcomes from best to worst, for a cell that takes the worst of several
WORST = ("pass", "built", "refused", "missing", "timeout", "crashed", "wrong")


def tallied(en, tier):
    """An entry's count of each outcome of its `tier` ("probes" or "secret"), or None where it ran
    none."""
    row = en["row"] or {}
    if tier == "secret":
        return (row.get("secret") or {}).get("tally")
    probes = row.get("probes")
    if not probes:
        return None
    out = {}
    for p in probes:
        out[p["outcome"]] = out.get(p["outcome"], 0) + 1
    return out


def outcome_words(tally):
    """A count of each outcome in words, best first: "25 pass, 2 refused, 1 wrong"."""
    return ", ".join(f"{tally[o]} {o}" for o in WORST if tally.get(o))


def instance_text(en, tier):
    t = tallied(en, tier)
    if not t:
        return "–" if tier == "probes" else ""
    return f"{t.get('pass', 0)} / {sum(t.values())}"


def instance_class(en, tier):
    t = tallied(en, tier)
    if not t:
        return ""
    return "cell " + max(t, key=WORST.index)


def wrong_nearby(en):
    """Whether an entry is wrong at some probe or secret instance where its public outcome is
    not: the answer a user would not be warned of."""
    if en["outcome"] in ("wrong", "missing"):
        return False
    return any((tallied(en, tier) or {}).get("wrong") for tier in ("probes", "secret"))


def range_text(spec):
    low, high = spec["range"]
    closed = spec.get("closed", "")
    return (("[" if closed in ("low", "both") else "(") + f"{low}, {high}"
            + ("]" if closed in ("high", "both") else ")"))


def parameters_section(fam):
    """The case's numbers, their public values and ranges, and the boundaries its author named."""
    e = html.escape
    out = ["<h2 id=parameters>Parameters</h2>",
           "<p>This case is stated over numbers. Its public instance, graded above as any case "
           "is, is one point of them; the case is also run at its <a href='#probes'>probes</a>, "
           "each end of each range and each boundary below with a nudge either side, and at a "
           "secret set drawn from a seed only the scheduled run holds, each graded against the "
           "closed forms there. An implementation reads them from "
           "<code>BREP_BENCH_PARAMS</code>.</p>",
           "<div class=scroll><table data-nosort><tr><th>name</th><th>public</th><th>range</th>"
           "</tr>"]
    for name, spec in fam.specs.items():
        out.append(f"<tr><td><code>{e(name)}</code></td><td>{fam.public[name]:g}</td>"
                   f"<td><code>{e(range_text(spec))}</code></td></tr>")
    out.append("</table></div>")
    if fam.boundaries:
        named = " · ".join(f"<strong>{e(n)}</strong> <code>{e(b['zero'])} = 0</code>"
                           for n, b in fam.boundaries.items())
        out.append(f"<p class=muted>Where the author expects trouble, each probed on it and a "
                   f"millionth either side: {named}.</p>")
    return "\n".join(out)


def moved(params, public):
    """The numbers an instance moves from the public ones, as text."""
    return ", ".join(f"{k} {v:.10g}" for k, v in params.items()
                     if abs(v - public.get(k, v)) > 1e-12 * max(1.0, abs(v)))


STRIP_W, STRIP_H, STRIP_PAD = 340, 22, 8


def strip(name, probes, public):
    """One number's strip for one kernel: each probe that moves it a dot at its value, on a
    logarithmic axis, coloured by the outcome; the public value a tick."""
    e = html.escape
    mine = [p for p in probes if abs(p["params"][name] - public[name])
            > 1e-12 * max(1.0, abs(public[name]))]
    values = [p["params"][name] for p in mine] + [public[name]]
    positive = [v for v in values if v > 0]
    if not mine or not positive:
        return ""
    floor = min(positive) / 10
    lo, hi = math.log10(floor), math.log10(max(positive))
    span = hi - lo or 1.0

    def x(v):
        return STRIP_PAD + (math.log10(max(v, floor)) - lo) / span * (STRIP_W - 2 * STRIP_PAD)
    dots = "".join(f"<circle class='{mark(p['outcome'])}' cx='{x(p['params'][name]):.1f}' "
                   f"cy='{STRIP_H / 2}' r=5><title>{e(p['name'])}: {e(name)} "
                   f"{p['params'][name]:.6g}, {e(p['outcome'])}</title></circle>" for p in mine)
    tick = (f"<line class=median x1='{x(public[name]):.1f}' x2='{x(public[name]):.1f}' y1=3 "
            f"y2='{STRIP_H - 3}'><title>public: {public[name]:g}</title></line>")
    return (f"<tr><th scope=row><code>{e(name)}</code></th><td class=perf-strip>"
            f"<svg width={STRIP_W} height={STRIP_H} role=img aria-label='{e(name)}'>"
            f"<line class=grid x1={STRIP_PAD} x2={STRIP_W - STRIP_PAD} y1='{STRIP_H / 2}' "
            f"y2='{STRIP_H / 2}'/>{tick}{dots}</svg></td>"
            f"<td class=muted>{min(values):.3g} … {max(values):.3g}</td></tr>")


def across_entry(en):
    """An entry's results across the case's numbers: a strip a number, its probes that did not
    pass with why, and its secret set's counts."""
    e = html.escape
    row, public = en["row"], en["public"]
    probes = row["probes"]
    out = ["<h3>Across its parameters</h3>"]
    out.append(f"<p>Its probes: {outcome_words(tallied(en, 'probes') or {})}. A strip a number: "
               "each dot a probe that moves it, at its value (logarithmic), coloured by its "
               "outcome; the public value a tick.</p>")
    strips = "".join(strip(name, probes, public) for name in public)
    if strips:
        out.append(f"<div class=scroll><table data-nosort>{strips}</table></div>")
    bad = [p for p in probes if p["outcome"] != "pass"]
    if bad:
        out.append("<div class=scroll><table data-nosort><tr><th>probe</th><th>its numbers</th>"
                   "<th>outcome</th><th>why</th></tr>" + "".join(
                       f"<tr><td>{e(p['name'])}</td><td class=muted>"
                       f"{e(moved(p['params'], public))}</td><td class='cell {p['outcome']}'>"
                       f"{e(p['outcome'])}</td><td class=why>{e(p['why'] or '')}</td></tr>"
                       for p in bad) + "</table></div>")
    secret = row.get("secret")
    if secret:
        out.append(f"<p>Its secret set: {outcome_words(secret['tally'])}, of {secret['count']}. Nothing else of them is "
                   "shown until the seed is revealed.</p>")
    return "\n".join(out)


def probes_section(fam, entries):
    """Every kernel's outcome at every probe, a row a probe; and the secret set's counts."""
    e = html.escape
    ran = [en for en in entries if (en["row"] or {}).get("probes")]
    out = ["<h2 id=probes>The probes</h2>"]
    if not ran:
        out.append("<p class=muted>No implementation has run them yet.</p>")
        return "\n".join(out)
    out.append("<p class=muted>Generated from the header: each end of each range, each boundary "
               "and a millionth either side, and where two boundaries meet. Public: they are this "
               "case's regression tests. A cell's title says why; a click picks the kernel.</p>")
    by = {en["name"]: {p["name"]: p for p in en["row"]["probes"]} for en in ran}
    names = []
    for en in ran:
        for p in en["row"]["probes"]:
            if p["name"] not in names:
                names.append(p["name"])
    out.append("<div class=scroll><table class=probes data-nosort><tr><th>probe</th>"
               + "".join(f"<th>{e(en['name'])}</th>" for en in ran) + "</tr>")
    for n in names:
        cells = []
        for en in ran:
            p = by[en["name"]].get(n)
            if p is None:
                cells.append("<td></td>")
                continue
            title = e(p["outcome"] + (": " + p["why"] if p["why"] else ""))
            cells.append(f"<td class='cell {p['outcome']}' data-k='{e(en['name'])}' "
                         f"title='{title}'>{CODES[p['outcome']]}</td>")
        out.append(f"<tr><th scope=row class=why>{e(n)}</th>{''.join(cells)}</tr>")
    out.append("</table></div>")
    secret = [(en, en["row"]["secret"]) for en in ran if en["row"].get("secret")]
    out.append("<h2 id=secret>The secret set</h2>")
    if not secret:
        out.append(f"<p class=muted>{fam.secret_count} instances a kernel, drawn from a seed only "
                   "the scheduled run holds. Not run yet.</p>")
        return "\n".join(out)
    digests = sorted({s["sha256"] for _, s in secret})
    out.append(f"<p class=muted>{fam.secret_count} instances, drawn from a seed only the "
               "scheduled run holds, the same for every kernel. Until the seed is revealed the "
               "board shows how many of each outcome a kernel had, and nothing else. The seed's "
               f"SHA-256: {', '.join(f'<code>{d}</code>' for d in digests)}.</p>")
    out.append("<div class=scroll><table data-nosort><tr><th></th>" + "".join(
        f"<th>{o}</th>" for o in WORST if any(o in s["tally"] for _, s in secret)) + "</tr>")
    shown = [o for o in WORST if any(o in s["tally"] for _, s in secret)]
    for en, s in secret:
        out.append(f"<tr><th scope=row data-k='{e(en['name'])}'>{e(en['name'])}</th>" + "".join(
            f"<td class='{'cell ' + o if s['tally'].get(o) else ''}'>{s['tally'].get(o, '')}</td>"
            for o in shown) + "</tr>")
    out.append("</table></div>")
    return "\n".join(out)


KEYS = ("volume", "area")


def reference_entry(c, ref_path, mesh_path, up):
    """The entry of a case's reference shape (SPEC.md, "A reference shape"): its STEP file and its
    triangles, copied into the site as they are (gzipped: the viewer unzips them), and what its
    STEP file is made of."""
    e = html.escape
    cid = c["id"]
    hrefs = {}
    for kind, path in (("step", ref_path), ("stl", mesh_path)):
        if path and os.path.exists(path):
            name = os.path.basename(path)
            keep_file(path, os.path.join(SITE, "reference", cid, name))
            hrefs[kind] = f"{up}reference/{e(cid)}/{e(name)}"
    made = None
    if ref_path and not ref_path.endswith((".stl", ".stl.gz")) and os.path.exists(ref_path):
        import gzip
        import tempfile
        with tempfile.NamedTemporaryFile(suffix=".step") as f:
            opener = gzip.open if ref_path.endswith(".gz") else open
            with opener(ref_path, "rb") as g:
                shutil.copyfileobj(g, f)
            f.flush()
            try:
                made = step.read(f.name)
            except ValueError:
                made = None
    return {"name": "reference", "row": None, "outcome": "reference",
            "stl": hrefs.get("stl"), "step": hrefs.get("step"), "mb": None,
            "files": [(f"{k.upper()} file", os.path.basename(p), hrefs[k], os.path.getsize(p) / 1e6)
                      for k, p in (("step", ref_path), ("stl", mesh_path)) if k in hrefs],
            "origin": likeness.header(c).get("origin"), "made": made,
            "path": os.path.relpath(ref_path, ROOT), "wa": None, "neat": None, "facets": None,
            "src": None, "code": None, "loc": None, "label": "the answer", "measures": None,
            "likeness": None, "friends": []}


def reference_section(en, exp):
    """The reference shape's entry, as HTML, hidden like a kernel's (`entry`): where its solid
    comes from, its measures (the case's answer), its files and what its STEP file is made of."""
    e = html.escape
    out = [f"<section class=entry data-k='reference' data-src='{en['stl'] or ''}' "
           f"data-step='{en['step'] or ''}' hidden aria-label='reference'>"]
    out.append("<h3>Notes</h3>")
    out.append("<p><span class='badge reference'>reference</span> The original solid this case "
               "asks for, loaded from its STEP file. It is not a kernel's result and is not "
               "graded: a kernel passes by matching it. To compare, pick a kernel's entry and "
               "turn on <em>Overlay reference</em> under the viewer.</p>")
    if en["origin"]:
        out.append(f"<p class=muted>{e(en['origin'])}</p>")
    out.append("<h3>Data</h3>")
    if exp:
        out.append("<div class=scroll><table data-nosort><tr><th></th><th>as the harness reads "
                   "it</th></tr>" + "".join(
                       f"<tr><td>{k}</td><td>{exp[k]['value']:.10g}</td></tr>"
                       for k in KEYS if k in exp) + "</table></div>")
    facts = [(kind, download(href, mb, e(name))) for kind, name, href, mb in en["files"]]
    if en["made"]:
        facts += step_facts({"outcome": "pass", "step": en["made"]}, True, None)
    out.append("<table class=facts>" + "".join(
        f"<tr><th scope=row>{k}</th><td>{v}</td></tr>" for k, v in facts) + "</table>")
    out.append("<h3>Implementation</h3>")
    out.append(f"<p class=muted>None: a file, <a href='{REPO}/blob/main/{e(en['path'])}'>"
               f"{e(en['path'])}</a>, not code.</p>")
    out.append("</section>")
    return "\n".join(out)

# how a STEP file represents its solid (harness/step.py's `form`), in words
FORMS = {"advanced": "advanced faces, each on a surface",
         "faceted": "faceted B-rep: polygons, no surfaces",
         "tessellated": "triangles (AP242 tessellated), no B-rep",
         "surfaces": "faces on surfaces, but no solid",
         "none": "no solid and no faces"}


# a result's STEP verdict (harness/step.py's `verdict`, SPEC.md "STEP"): its letter in
# board.json, its word on the board, what it means, and the outcome whose colour its badge takes
# (as board.js's STEP_VERDICTS).
# `unrun` is a solid built before its kernel's runner was asked for STEP.
STEP_VERDICTS = {
    "brep": ("b", "B-rep", "a solid of advanced faces, each on a surface, its shell closed", "pass"),
    "faceted": ("f", "faceted", "a mesh stored as a B-rep: polygons, or faces that are mostly "
                "flat triangles", "built"),
    "triangles": ("t", "triangles", "tessellated triangles, and no B-rep", "built"),
    "open": ("o", "open", "faces that do not close into a solid", "wrong"),
    "empty": ("e", "empty", "no solid and no faces", "wrong"),
    "refused": ("r", "refused", "its kernel's STEP writer declined the solid", "refused"),
    "failed": ("x", "failed", "the runner failed to write STEP", "crashed"),
    "unrun": ("?", "not yet run", "built before its runner was asked for STEP", "missing"),
}
# outcomes of a run that built a solid, which a kernel that writes STEP is asked to write
BUILT = ("pass", "built", "wrong")


def step_verdict(row, writes):
    """A result's STEP verdict (a key of STEP_VERDICTS), given its kernel's `step` in
    kernels.json; None where it built no solid, or its kernel writes no STEP."""
    if writes is not True or not row or row["outcome"] not in BUILT:
        return None
    made = row.get("step")
    return step.verdict(made) if made else "unrun"


def step_kernel(writes):
    """What a kernel's `step` in kernels.json says of it, in words, for a solid it built: None
    for a kernel that writes STEP."""
    if writes is True:
        return None
    if writes:
        return f"cannot write STEP: {writes}"
    return "not set up: its runner has not been set up to write STEP"


def size_text(mb):
    return f"{mb:.1f} MB" if mb >= 0.1 else f"{mb * 1e3:.0f} kB"


def counted(counts):
    return ", ".join(f"{n} {k}" for k, n in counts.items())


def step_badge(verdict):
    _, word, means, colour = STEP_VERDICTS[verdict]
    return f"<span class='badge {colour}' title='{html.escape(means)}'>{word}</span>"


def step_facts(row, writes, faces):
    """The data rows for a result's STEP (harness/step.py): its verdict and what its file says
    the solid is made of, or why it has none (its kernel's writer refused, the runner failed, its
    kernel cannot write STEP or has not been set up to); `faces` its runner's own count, set
    beside the file's. None where it built no solid."""
    e = html.escape
    if not row or row["outcome"] not in BUILT:
        return []
    if writes is not True:
        return [("STEP", f"<span class='badge missing'>{'cannot' if writes else 'not set up'}"
                         f"</span> <span class=muted>{e(step_kernel(writes))}</span>")]
    verdict = step_verdict(row, writes)
    made = row.get("step") or {}
    if verdict in ("refused", "failed", "unrun"):
        return [("STEP", f"{step_badge(verdict)} <span class=muted>"
                         f"{e(no_step(row, writes))}</span>")]
    form = f"{step_badge(verdict)} {e(FORMS.get(made['form'], made['form']))}"
    if made.get("schema"):
        form += f" <span class=muted>{e(made['schema'])}</span>"
    rows = [("STEP", form)]
    said = (sum(faces.values()) if isinstance(faces, dict) else faces) or None
    surfaces = f"{made['faces']}: {e(counted(made['surfaces']))}" if made["faces"] else "none"
    if made.get("triangles"):
        surfaces += f"; {made['triangles']} flat triangles"
    if said is not None and said != made["faces"]:
        surfaces += f" <span class=muted>(its runner counts {said})</span>"
    rows.append(("STEP faces", surfaces))
    if made["edges"]:
        edges = f"{made['edges']}: {e(counted(made['curves']))}"
        if made.get("unpaired"):
            edges += (f"; {made['unpaired']} not bounding exactly two sides of faces, so the "
                      "shell is open")
        rows.append(("STEP edges", edges))
    rows.append(("STEP topology", f"{made['solids']} solid{'' if made['solids'] == 1 else 's'}, "
                 f"{made['shells']} shell{'' if made['shells'] == 1 else 's'}, "
                 f"{made['faces']} faces, {made['loops']} loops, {made['edges']} edges, "
                 f"{made['vertices']} vertices"))
    if made.get("tessellated"):
        rows.append(("STEP triangles", f"{made['tessellated']} tessellated faces"))
    if made.get("unmeasured"):
        rows.append(("STEP measured", "<span class=muted>not by the harness, which graded the "
                     f"runner's own measures instead: {html.escape(made['unmeasured'])}</span>"))
    return rows


def measures(row):
    """A result's (volume, area, from its mesh), or None where it built no solid to measure."""
    if not row or row["outcome"] not in ("pass", "built", "wrong"):
        return None
    from_mesh = row.get("measured") == "mesh"
    m = row.get("mesh") or {}
    vol = m.get("volume") if from_mesh else row.get("volume")
    area = m.get("area") if from_mesh else row.get("area")
    return None if vol is None or area is None else (vol, area, from_mesh)


def agree(a, b):
    """Whether two results' measures agree: to 1e-8 between exact kernels, to FROM_MESH where
    either was measured from its mesh."""
    if a is None or b is None:
        return False
    tol = FROM_MESH if a[2] or b[2] else 1e-8
    return all(abs(x - y) <= tol * max(abs(x), abs(y), 1e-12) for x, y in zip(a[:2], b[:2]))


# what each outcome means, said where a result gives no reason of its own
MEANS = {
    "pass": "Its volume and area are the expected ones, and its mesh is closed.",
    "built": "A watertight, consistently oriented solid; the case has no settled answer yet to "
             "grade it against.",
    "refused": "The kernel declined to build it.",
    "wrong": "It built a solid, but not the expected one.",
    "crashed": "The runner crashed.",
    "timeout": "The runner ran out of time.",
    "missing": "No result: the kernel has no implementation of this case yet.",
}


def mb_of(size):
    return size_text(size / 1e6)


def versioned(href, path):
    """The address of the file at `path`, with a hash of what is in it: a browser that kept the
    last run's solid under the same name would go on showing that one."""
    with open(path, "rb") as f:
        return f"{href}?v={hashlib.file_digest(f, 'sha256').hexdigest()[:12]}"


def download(href, mb, name="download"):
    """A file to download, and its size."""
    return f"<a href='{href}' download>{name}</a> <span class=muted>{size_text(mb)}</span>"


def dropped(record):
    """A STEP's make-up or a mesh's check (`row["step"]`, `row["mesh"]`) where the run recorded
    its file as too large to keep (run.py's `keep_step` and `keep_mesh`), else None."""
    return record if record and record.get("kept") is False else None


def too_large(record):
    """A file too large to keep (`dropped`), its size and the most the site keeps, in words."""
    if "gzipped" in record:
        return (f"{mb_of(record['bytes'])}, {mb_of(record['gzipped'])} gzipped; the site keeps "
                f"up to {megabytes_text(STEP_KEPT / 1e6)} gzipped")
    return f"{mb_of(record['bytes'])}; the site keeps up to {megabytes_text(STL_KEPT / 1e6)}"


def no_step(row, writes):
    """Why a result that built a solid has no STEP file, as its STEP facts say it: its kernel
    cannot write STEP or has not been set up to, its writer refused, or the runner failed; None
    where it wrote one."""
    if writes is not True:
        return step_kernel(writes)
    verdict = step_verdict(row, writes)
    if verdict in ("refused", "failed", "unrun"):
        made = row.get("step") or {}
        return made.get("refused") or made.get("error") or STEP_VERDICTS[verdict][2]
    return None


def unshown(en):
    """Why the viewer shows an entry's triangles and not its STEP file, or shows no solid at all,
    in a sentence; None where its STEP file is shown, or it built nothing to show, or nothing
    recorded says why."""
    row = en["row"]
    if en["step"] or not row or row["outcome"] not in BUILT:
        return None
    step_gone, stl_gone = dropped(row.get("step")), dropped(row.get("mesh"))
    missing = no_step(row, en["writes"])
    if step_gone:
        reason = f"Its STEP file was too large to keep ({too_large(step_gone)}) and was deleted"
    elif missing:
        reason = f"It has no STEP file ({missing})"
    else:
        return None
    if en["stl"]:
        whose = ("the triangles Open CASCADE made from it" if row.get("measured") == "step"
                 else "its runner's own triangles")
        return f"{reason}, so {whose} are shown instead."
    if stl_gone:
        also = " as well" if step_gone else ""
        return (f"{reason}, and its triangles were too large to keep{also} "
                f"({too_large(stl_gone)}), so no solid is shown.")
    return None


def entry(en, exp):
    """One kernel's entry for a case, as HTML, hidden: the page's script shows the one picked.
    Its solid (its STEP file, else its triangles) is drawn by the page's one viewer, above it,
    which says why where it shows its triangles (`data-why`, `unshown`)."""
    e = html.escape
    name, row, o = en["name"], en["row"], en["outcome"]
    why_shown = unshown(en)
    out = [f"<section class=entry data-k='{e(name)}' data-src='{en['stl'] or ''}' "
           f"data-step='{en['step'] or ''}' data-why='{e(why_shown or '')}' hidden "
           f"aria-label='{e(name)}'>"]
    if not en["stl"] and not en["step"]:
        out.append(f"<div class='muted nomesh'>{e(why_shown or f'{name} left no solid to show.')}"
                   "</div>")

    out.append("<h3>Time</h3>")
    out.append(f"<p>{spent(en, 'seconds', seconds_text)}; CPU time "
               f"{spent(en, 'cpu_seconds', seconds_text)}; "
               f"peak memory {spent(en, 'peak_mb', megabytes_text)}</p>" if o != "missing"
               else "<p class=muted>It has not run.</p>")

    out.append("<h3>Notes</h3>")
    why = row.get("why") if row else ""
    word = "locked" if row and row.get("locked") else o
    out.append(f"<p><span class='badge {o}'>{word}</span> {e(why or MEANS[o])}</p>")
    if en["wa"]:
        out.append(f"<p><strong>Workaround †</strong> {e(en['wa'])}</p>")
    if en["neat"]:
        out.append(f"<p><strong>Elegant ✦</strong> {e(en['neat'])}</p>")
    if en["facets"] is not None:
        out.append(f"<p><strong>Faceted ▦</strong> {face_count(row)} faces, where the other "
                   f"kernels' solids have {en['facets']:g} (the median): a mesh stored as B-rep "
                   "faces.</p>")
    if row and row.get("measured") == "mesh":
        out.append("<p class=muted>It wrote no STEP, and has no exact measures: its volume and "
                   f"area are its triangles', graded to {FROM_MESH:g}.</p>")
    elif row and row.get("measured") == "step":
        out.append("<p class=muted>Its volume and area are its STEP file's, as the harness "
                   "measures them from the file's exact geometry (harness/mass/); its triangles "
                   "are Open CASCADE's mesh of the file, for the pictures.</p>")

    if row and "probes" in row:
        out.append(across_entry(en))

    out.append("<h3>Data</h3>")
    facts = []
    if en["measures"]:
        *got, from_mesh = en["measures"]
        whose = ("its triangles'" if from_mesh else
                 "its STEP's" if row.get("measured") == "step" else "measured")
        table = [f"<tr><th></th><th>{whose}</th>"
                 + ("<th>expected</th><th>rel. error</th>" if exp else "") + "</tr>"]
        for key, x in zip(KEYS, got):
            cells = f"<td>{x:.10g}</td>" if exp else f"<td>{x:.12g}</td>"
            if exp:
                want = exp[key]["value"]
                cells += f"<td>{want:.10g}</td><td>{relative(x, want)}</td>"
            table.append(f"<tr><td>{key}</td>{cells}</tr>")
        out.append("<div class=scroll><table data-nosort>" + "".join(table) + "</table></div>")
        facts.append(("agrees with", e(", ".join(en["friends"])) or
                      "<span class=muted>no other kernel</span>"))
    elif row:
        out.append("<p class=muted>No measures: it built no solid to measure.</p>")
    faces = (row or {}).get("faces")
    if isinstance(faces, dict) and faces:
        # (a row the harness measured from its STEP has the count alone: the STEP's own facts
        # say its faces by surface)
        facts.append(("faces", e(", ".join(f"{n} {k}" for k, n in faces.items()))))
    m = (row or {}).get("mesh")
    if m:
        bits = [f"{m['triangles']} triangles",
                "closed" if m.get("closed") else
                f"open: {m.get('unmatched_edges', 0)} edges unmatched"]
        if m.get("degenerate"):
            bits.append(f"{m['degenerate']} degenerate")
        facts.append(("mesh", ", ".join(bits)))
    g, inertia = (row or {}).get("centroid"), (row or {}).get("inertia")
    if g and inertia:
        of = "its STEP's solid" if row.get("measured") == "step" else "its triangles"
        facts.append(("centre of gravity", f"({', '.join(f'{x:.6g}' for x in g)}) "
                      f"<span class=muted>{of}</span>"))
        facts.append(("inertia", "<span class=muted>about it, of unit density:</span> "
                      + "; ".join(f"I<sub>{a}</sub> {inertia[i][j]:.6g}" for a, i, j in
                                  (("xx", 0, 0), ("yy", 1, 1), ("zz", 2, 2), ("xy", 0, 1),
                                   ("yz", 1, 2), ("zx", 2, 0)))))
    for kind, href, mb, record, gone in (("STL", en["stl"], en["mb"], m, "too large to keep"),
                                         ("STEP file", en["step"], en["step_mb"],
                                          (row or {}).get("step"), "too large to keep, deleted")):
        if href:
            facts.append((kind, download(href, mb)))
        elif dropped(record):
            facts.append((kind, f"<span class=muted>{gone}: {too_large(record)}</span>"))
    facts += step_facts(row, en["writes"], faces)
    if facts:
        out.append("<table class=facts>" + "".join(
            f"<tr><th scope=row>{k}</th><td>{v}</td></tr>" for k, v in facts) + "</table>")
    elif not row:
        out.append("<p class=muted>None.</p>")

    out.append("<h3>Implementation</h3>")
    src, code, n = en["src"], en["code"], en["loc"]
    if code is None:
        out.append("<p class=muted>No implementation yet.</p>")
    else:
        rel = os.path.relpath(src, ROOT)
        out.append(f"<p class=muted><a href='{REPO}/blob/main/{e(rel)}'>{e(rel)}</a> · {n} "
                   f"line{'' if n == 1 else 's'} of code, comments left out</p>"
                   f"<pre class=code>{highlight(code, src)}</pre>")
    out.append("</section>")
    return "\n".join(out)


# shows the entry picked, by a click on the table of entries or the buttons, or the address's
# #k=NAME, else the table's default; marks it picked (aria-current) and tells the viewer its
# triangles and its STEP file (an `entry` event, its detail the entry's data: {k, src, step, why},
# `src` and `step` each a path or '', `why` the sentence saying why its triangles are shown,
# `unshown`'s, or '')
PICK = """<script>
(() => {
  const entries = [...document.querySelectorAll('section.entry')];
  const marks = [...document.querySelectorAll('[data-k]:not(section)')];
  const view = document.getElementById('view');
  function pick(k) {
    const entry = entries.find((x) => x.dataset.k === k);
    if (!entry) return false;
    for (const x of entries) x.hidden = x !== entry;
    for (const m of marks) m.setAttribute('aria-current', String(m.dataset.k === k));
    if (view) view.hidden = !entry.dataset.src && !entry.dataset.step;
    document.dispatchEvent(new CustomEvent('entry', {
      detail: { ...entry.dataset } }));
    return true;
  }
  const asked = () => new URLSearchParams(location.hash.slice(1)).get('k');
  for (const m of marks) {
    m.addEventListener('click', (event) => {
      event.preventDefault();
      history.replaceState(null, '', '#k=' + encodeURIComponent(m.dataset.k));
      pick(m.dataset.k);
    });
  }
  addEventListener('hashchange', () => pick(asked()));
  // arriving for one kernel's result (from the explorer, say): show it, and scroll to it
  if (pick(asked())) document.getElementById('results').scrollIntoView();
  else pick(document.querySelector('table.entries').dataset.default);
})();
</script>"""


TEX = """<link rel=stylesheet href='{cdn}/katex.min.css'>
<script src='{cdn}/katex.min.js'></script>
<script>
if (window.katex) {
  // the closed forms (.tex) stand alone; a description's math (.math) runs in its text, but
  // where it is marked display
  for (const el of document.querySelectorAll('.tex, .math')) {
    const display = !el.classList.contains('math') || el.classList.contains('display');
    katex.render(el.dataset.tex, el, { displayMode: display, throwOnError: false });
  }
}
</script>
"""

VIEWER = """<script type=importmap>
{"imports": {"three": "{cdn}/build/three.module.js", "three/addons/": "{cdn}/examples/jsm/"}}
</script>
<script>
// where the viewer cannot start (three.js unreachable or not named, or the browser gives it no
// WebGL), its ring stops and says why, rather than turning for ever
function viewerFailed(why = 'three.js did not load') {
  const meter = document.getElementById('loading');
  if (!meter || meter.hidden) return;
  meter.hidden = true;
  const note = document.getElementById('faces-note');
  note.textContent = `The 3D viewer could not start: ${why}.`;
  note.hidden = false;
}
addEventListener('error', (event) => {
  if (/three|module specifier/i.test(String(event.message))) viewerFailed();
});
</script>
<script type=module onerror='viewerFailed()'>
import * as THREE from 'three';
import { STLLoader } from 'three/addons/loaders/STLLoader.js';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';

const canvas = document.getElementById('viewer');
// What the viewer is doing, said over the canvas until the solid asked for is drawn: `say`
// {task, detail, fraction, since}, or nothing once it is done. The ring fills to `fraction` (of
// a download, or of a stage of the work that knows how far it has come) and turns where there
// is none; `task` names the stage, and `detail` gives its numbers, with the seconds a stage
// that only turns has taken (from `since`, when it began), once they are a few.
const meter = document.getElementById('loading');
const gauge = meter.querySelector('.gauge');
const bar = meter.querySelector('.bar');
const words = Object.fromEntries(['percent', 'task', 'detail'].map(
  (k) => [k, meter.querySelector('.' + k)]));
let said = null;
function metered() {
  if (!said) return;
  const { task, detail = '', fraction, since } = said;
  const known = fraction !== undefined;
  const percent = known ? 100 * Math.min(1, Math.max(0, fraction)) : 0;
  const seconds = Math.floor((performance.now() - since) / 1000);
  meter.classList.toggle('turning', !known);
  bar.style.strokeDasharray = known ? `${percent} 100` : '';
  if (known) gauge.setAttribute('aria-valuenow', Math.round(percent));
  else gauge.removeAttribute('aria-valuenow');
  const text = { percent: known ? `${Math.round(percent)}%` : '', task,
                 detail: [detail, !known && seconds >= 3 ? `${seconds} s` : '']
                   .filter(Boolean).join(' · ') };
  // each written only where it has changed: the task is a status, read out when it does
  for (const k in text) if (words[k].textContent !== text[k]) words[k].textContent = text[k];
}
function say(now) {
  said = now || null;
  meter.hidden = !said;
  metered();
}
setInterval(metered, 250);
// How far each solid being built has come, by its key in `built`; the meter says it of the one
// the viewer is waiting on (`awaited`), whichever entry asked for it first
const doing = new Map();
let awaited = null;
function tell(key, state) {
  const was = doing.get(key);
  state.since = was && was.task === state.task ? was.since : performance.now();
  doing.set(key, state);
  if (key === awaited) say(state);
}
function wait(key) {
  awaited = key;
  say(key && (doing.get(key) || { task: '', since: performance.now() }));
}
// once the page has drawn what was just said, or would have (a page not looked at draws
// nothing): before work that keeps the page's thread, so that its task is seen while it runs
const drawn = () => new Promise((ok) => {
  requestAnimationFrame(() => setTimeout(ok));
  setTimeout(ok, 200);
});
// a count with its noun (`3 faces`), and a file's size in words
const some = (k, one, many = one + 's') => `${k.toLocaleString()} ${k === 1 ? one : many}`;
const size = (bytes) => (bytes < 1e6 ? `${Math.max(1, Math.round(bytes / 1e3))} kB`
                                     : `${(bytes / 1e6).toFixed(1)} MB`);
let renderer;
try {
  renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true });
} catch (error) {
  // WebGL off in the browser (its graphics acceleration turned off, or its GPU process failed)
  viewerFailed('this browser could not create a WebGL context, so it cannot draw 3D. In Chrome, '
    + 'turn on Settings › System › Use graphics acceleration when available, relaunch it, and '
    + 'see chrome://gpu');
  throw error;
}
renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera(30, 1, 0.01, 1e6);
camera.up.set(0, 0, 1);
const controls = new OrbitControls(camera, canvas);
controls.enableDamping = true;
scene.add(new THREE.HemisphereLight(0xffffff, 0x8890a0, 2.2));
const sun = new THREE.DirectionalLight(0xffffff, 1.6);
scene.add(sun);
const dark = matchMedia('(prefers-color-scheme: dark)');
let shown = null;
const loader = new STLLoader();
const cache = new Map();

function resize() {
  const w = canvas.clientWidth, h = canvas.clientHeight;
  if (!w || !h) return;  // hidden: the entry picked left no triangles
  renderer.setSize(w, h, false);
  camera.aspect = w / h;
  camera.updateProjectionMatrix();
}

// The edges a single triangle uses (vertices joined where their coordinates are equal, as the
// harness joins them): where the mesh is not closed. Drawn red, thick, over everything.
function openEdges(geometry) {
  const p = geometry.attributes.position.array;
  const ids = new Map();
  const id = (k) => {
    const key = p[k] + ',' + p[k + 1] + ',' + p[k + 2];
    let v = ids.get(key);
    if (v === undefined) { v = ids.size; ids.set(key, v); }
    return v;
  };
  const uses = new Map();
  const ends = new Map();
  for (let t = 0; t < p.length; t += 9) {
    const v = [id(t), id(t + 3), id(t + 6)];
    for (let j = 0; j < 3; j++) {
      const a = v[j], b = v[(j + 1) % 3];
      if (a === b) continue;
      const key = a + '>' + b;
      uses.set(key, (uses.get(key) || 0) + 1);
      ends.set(key, [t + 3 * j, t + 3 * ((j + 1) % 3)]);
    }
  }
  const out = [];
  for (const [key, n] of uses) {
    const [a, b] = key.split('>');
    if (n === 1 && uses.get(b + '>' + a) === 1) continue;
    const [i, j] = ends.get(key);
    out.push(p[i], p[i + 1], p[i + 2], p[j], p[j + 1], p[j + 2]);
  }
  if (!out.length) return null;
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.Float32BufferAttribute(out, 3));
  const m = new THREE.LineBasicMaterial({ color: 0xe0362c, depthTest: false });
  const lines = new THREE.LineSegments(g, m);
  lines.renderOrder = 2;
  // and a dot at each, a fixed size on the screen: an open edge is often a sliver too thin to see
  const dots = new THREE.Points(g, new THREE.PointsMaterial({
    color: 0xe0362c, size: 7, sizeAttenuation: false, depthTest: false }));
  dots.renderOrder = 3;
  const both = new THREE.Group();
  both.add(lines, dots);
  return both;
}

// A file's bytes, unzipped where it is gzipped (a reference shape's files and a kernel's STEP
// files are kept so, and a server may or may not have unzipped them on the way). `coming` is
// told how many have come and of how many ({loaded, total}: `total` is 0 where the server does
// not say, or says it of a file it zipped on the way), and when they are `unzipping`; `signal`
// can stop the download.
async function bytesOf(src, coming = () => {}, signal) {
  const r = await fetch(src, { signal });
  if (!r.ok) throw new Error(`${src}: ${r.status}`);
  const total = r.headers.get('content-encoding') ? 0 : +r.headers.get('content-length') || 0;
  const chunks = [];
  let loaded = 0;
  coming({ loaded, total });
  const reader = r.body.getReader();
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    chunks.push(value);
    loaded += value.length;
    coming({ loaded, total });
  }
  const file = new Blob(chunks);
  const head = new Uint8Array(await file.slice(0, 2).arrayBuffer());
  if (head[0] !== 0x1f || head[1] !== 0x8b) return file.arrayBuffer();
  coming({ loaded, total, unzipping: true });
  const stream = file.stream().pipeThrough(new DecompressionStream('gzip'));
  return new Response(stream).arrayBuffer();
}
// what the meter says of a download of `what` (`the STEP file`), for `bytesOf` to tell `key`
const downloading = (key, what) => ({ loaded, total, unzipping }) => tell(key, unzipping
  ? { task: `Unzipping ${what}`, detail: size(loaded) }
  : { task: `Downloading ${what}`, detail: total ? `${size(loaded)} of ${size(total)}`
                                                    : size(loaded),
      fraction: total ? loaded / total : undefined });

// each solid, built once: its surface, its creases and its open edges
const built = new Map();
function build(src) {
  if (!built.has(src)) {
    tell(src, { task: 'Downloading its triangles' });
    built.set(src, bytesOf(src, downloading(src, 'its triangles')).then(async (buffer) => {
      tell(src, { task: 'Reading its triangles', detail: size(buffer.byteLength) });
      await drawn();
      const geometry = loader.parse(buffer);
      geometry.computeVertexNormals();
      geometry.computeBoundingSphere();
      const solid = new THREE.Mesh(geometry, new THREE.MeshStandardMaterial({
        color: 0xdfe3ea, roughness: 0.75, metalness: 0.0, flatShading: false,
        polygonOffset: true, polygonOffsetFactor: 1, polygonOffsetUnits: 1 }));
      tell(src, { task: 'Finding its creases and open edges',
                  detail: some(geometry.attributes.position.count / 3, 'triangle') });
      await drawn();
      const lines = new THREE.LineSegments(new THREE.EdgesGeometry(geometry, 28),
        new THREE.LineBasicMaterial({ color: dark.matches ? 0x0d0d10 : 0x22252a }));
      const group = new THREE.Group();
      group.add(solid, lines);
      const open = openEdges(geometry);
      if (open) group.add(open);
      group.userData.sphere = geometry.boundingSphere;
      return group;
    }).finally(() => doing.delete(src)));
  }
  return built.get(src);
}

// The kinds of surface a face can lie on, as harness/step.py names them, each with its color
// and its entities in a STEP file (which the viewer's worker, mesher.js, tells them by). A face
// on any other surface is `other`.
const KINDS = [
  ['plane', 0xb8bec8, ['PLANE']],
  ['cylinder', 0x4c8ed9, ['CYLINDRICAL_SURFACE']],
  ['cone', 0x2fb5a8, ['CONICAL_SURFACE']],
  ['sphere', 0xe58a3a, ['SPHERICAL_SURFACE']],
  ['torus', 0x9b6bd6, ['TOROIDAL_SURFACE', 'DEGENERATE_TOROIDAL_SURFACE']],
  ['bspline', 0x5fb349, ['B_SPLINE_SURFACE_WITH_KNOTS', 'B_SPLINE_SURFACE', 'BEZIER_SURFACE',
                         'UNIFORM_SURFACE', 'QUASI_UNIFORM_SURFACE']],
  ['revolution', 0xd9c23b, ['SURFACE_OF_REVOLUTION']],
  ['extrusion', 0xd95f87, ['SURFACE_OF_LINEAR_EXTRUSION']],
  ['offset', 0x8a6f4d, ['OFFSET_SURFACE']],
  ['other', 0x6b6b70, []],
];
const COLOR = Object.fromEntries(KINDS.map(([k, c]) => [k, new THREE.Color(c)]));

// The control nets, as the worker's `joined` gives them (`lines`: each row of control points
// joined along u and along v; `dots`: every point; smaller where there are thousands), what the
// solid hides drawn again, faint, through it.
const NETS = 1;  // the layer the nets are drawn on, which the camera sees while they are asked for
function drawNets({ lines, dots }) {
  const color = dark.matches ? 0xff6fae : 0xc2185b;
  const lineGeometry = new THREE.BufferGeometry();
  lineGeometry.setAttribute('position', new THREE.BufferAttribute(lines, 3));
  const dotGeometry = new THREE.BufferGeometry();
  dotGeometry.setAttribute('position', new THREE.BufferAttribute(dots, 3));
  const group = new THREE.Group();
  for (const seen of [true, false]) {
    const look = seen ? {} : { transparent: true, opacity: 0.25, depthTest: false };
    const l = new THREE.LineSegments(lineGeometry, new THREE.LineBasicMaterial({ color, ...look }));
    const d = new THREE.Points(dotGeometry, new THREE.PointsMaterial({
      color, size: dots.length > 9000 ? 3 : 5, sizeAttenuation: false, ...look }));
    l.renderOrder = d.renderOrder = seen ? 1 : 2;
    l.layers.set(NETS);
    d.layers.set(NETS);
    group.add(l, d);
  }
  return group;
}

// What the control nets say of the surfaces: how many, their control points and patches, the
// largest, and whether any is rational
function sizeOf(nets) {
  const count = (n) => n.rows * n.cols;
  const poles = nets.reduce((a, n) => a + count(n), 0);
  const patches = nets.reduce((a, n) => a + n.spans[0] * n.spans[1], 0);
  const big = nets.reduce((a, n) => (count(n) > count(a) ? n : a));
  return `${some(nets.length, 'B-spline surface')}: ${some(poles, 'control point')}, `
    + some(patches, 'patch', 'patches')
    + (nets.length > 1 ? `; the largest ${big.rows}×${big.cols} points`
                       : ` (${big.rows}×${big.cols} points)`)
    + `, degree ${big.degree[0]}×${big.degree[1]}, ${big.spans[0]}×${big.spans[1]} patches`
    + (nets.some((n) => n.rational) ? '; rational' : '');
}

// The viewer's worker (mesher.js), started the first time faces are shown: it reads a STEP file
// and meshes its faces with Open CASCADE compiled for the browser (occt-import-js), which it
// loads as it starts, and says how far it has come, while the page's own thread stays free
const OCCT = '{occt}/';
const MESHER = '{mesher}';
let mesher = null;
function startMesher() {
  const worker = new Worker(MESHER);
  worker.failed = new Promise((_, no) => {
    worker.onerror = () => {
      // a worker that failed is not asked again: Open CASCADE may have stopped for good
      worker.terminate();
      if (mesher === worker) mesher = null;
      no(new Error("the viewer's worker failed"));
    };
  });
  worker.failed.catch(() => {});  // said of the file it was asked for
  worker.postMessage({ occt: OCCT });
  mesher = worker;
}

// what the meter says of a stage of the worker's (its message), on a file of `bytes`
function stage(data, bytes) {
  switch (data.stage) {
    case 'read':
      return { task: 'Reading the STEP file', detail: size(bytes), fraction: data.fraction };
    case 'nets':
      return { task: `Reading its ${some(data.surfaces, 'B-spline surface')}`,
               fraction: data.fraction };
    case 'start':
      return { task: 'Starting Open CASCADE' };
    case 'mesh':
      return { task: data.faces ? `Meshing its ${some(data.faces, 'face')} with Open CASCADE`
                                : 'Meshing its faces with Open CASCADE',
               detail: `${size(bytes)} of STEP` };
    case 'refine':
      return { task: 'Meshing its faces finer', detail: some(data.triangles, 'triangle') };
    default:  // collect
      return { task: 'Finding the edges of its faces',
               detail: some(data.triangles, 'triangle'), fraction: data.fraction };
  }
}

// The STEP file being read, one at a time: {key, drop}. Open CASCADE at work on a file cannot
// be asked to stop, and a large file keeps it a minute; so when another file is wanted, this
// one is dropped (its download stopped, or the worker ended and another started), to be read
// from the start if its entry is picked again; or, where its solid is drawn from its rough mesh
// and only the finer one was to come, kept as it is.
let reading = null;

// a mesh of a solid's faces (the worker's): its triangles and the edges bounding its faces
function geometries({ positions, normals, colors, seams }) {
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3));
  geometry.setAttribute('color', new THREE.BufferAttribute(colors, 3));
  if (normals) geometry.setAttribute('normal', new THREE.BufferAttribute(normals, 3));
  else geometry.computeVertexNormals();
  geometry.computeBoundingSphere();
  const lines = new THREE.BufferGeometry();
  lines.setAttribute('position', new THREE.BufferAttribute(seams, 3));
  return { geometry, lines };
}

// how finely a solid's faces were meshed (a mesh of the worker's), in words: its deflection
// is Open CASCADE's, the most its triangles are to stand off the faces. A rough mesh whose
// finer one was `dropped` stays rough.
function meshedAs({ triangles, sag, final, capped }, dropped = false) {
  const by = `a deflection of about ${sag.toPrecision(2)} mm, ${some(triangles, 'triangle')}`;
  if (!final && dropped) {
    return `Meshed roughly, to ${by}: another entry was picked before it was meshed finer.`;
  }
  if (!final) return `Meshed roughly, to ${by}, while it is meshed finer.`;
  if (!capped) return `Meshed to ${by}.`;
  return `Meshed to ${by}: coarser than the ${capped.fine} of its bounding box's diagonal `
    + `the viewer asks for, which by its rough mesh might make more than `
    + `${some(capped.budget, 'triangle')}.`;
}

// A STEP file's solid, meshed by Open CASCADE in the worker, roughly and then finer: each B-rep
// face colored by its surface's kind, and the edges bounding each face drawn; and, hidden till
// asked for, the control nets of its B-spline surfaces. Where the file's faces and Open
// CASCADE's are not as many, the kinds are not known, and every face is drawn in one color. The
// solid is drawn from the rough mesh, and its finer one, when it comes, put in its place.
function buildFaces(src) {
  const key = 'step:' + src;
  if (built.has(key)) return built.get(key);
  if (reading) reading.drop();
  if (!mesher) startMesher();
  const stop = new AbortController();
  let worker = null;  // the worker, while it has the file
  let group = null;   // the solid, once it is drawn from its rough mesh
  let finer = null;   // its finer mesh, come before the solid was drawn
  let dropped = false;
  const mine = { key, drop() {
    dropped = true;
    stop.abort();
    if (worker) worker.terminate();
    if (worker && worker === mesher) mesher = null;
    if (!group) built.delete(key);
    else if (worker) group.userData.meshed = meshedAs(group.userData.mesh, true);
    doing.delete(key);
    reading = null;
  } };
  // the worker has done with the file, and may be handed the next
  const done = () => {
    worker = null;
    if (reading === mine) reading = null;
  };
  // the solid's finer mesh, in place of its rough one
  const refine = (mesh) => {
    const { geometry, lines } = geometries(mesh);
    const { faces, seams } = group.userData;
    faces.geometry.dispose();
    seams.geometry.dispose();
    faces.geometry = geometry;
    seams.geometry = lines;
    group.userData.mesh = mesh;
    group.userData.meshed = meshedAs(mesh);
    if (group === described) describe(group);
  };
  reading = mine;
  tell(key, { task: 'Downloading the STEP file' });
  const solid = bytesOf(src, downloading(key, 'the STEP file'), stop.signal).then((buffer) => {
    const bytes = buffer.byteLength;
    worker = mesher;
    worker.failed.catch(done);
    const meshed = new Promise((ok, no) => {
      let rough = true;  // its rough mesh is still to come
      worker.onmessage = ({ data }) => {
        if (data.error) {
          if (rough) no(new Error(data.error));
          else done();  // the rough mesh stays
        } else if (data.done) {
          if (rough) ok(data.done);
          else if (group) refine(data.done);
          else finer = data.done;
          rough = false;
          if (data.done.final) done();
        } else if (rough) {
          tell(key, stage(data, bytes));
        }
      };
    });
    worker.postMessage({ step: buffer,
                         kinds: KINDS.map(([k, , names]) => [k, COLOR[k].toArray(), names]) },
                       [buffer]);
    return Promise.race([meshed, worker.failed]);
  }).then(async (mesh) => {
    tell(key, { task: `Drawing ${some(mesh.triangles, 'triangle')}` });
    await drawn();
    const { geometry, lines } = geometries(mesh);
    const faces = new THREE.Mesh(geometry, new THREE.MeshStandardMaterial({
      vertexColors: true, roughness: 0.75, metalness: 0.0, side: THREE.DoubleSide,
      polygonOffset: true, polygonOffsetFactor: 1, polygonOffsetUnits: 1 }));
    const seams = new THREE.LineSegments(lines,
      new THREE.LineBasicMaterial({ color: dark.matches ? 0x0d0d10 : 0x22252a }));
    group = new THREE.Group();
    group.add(faces, seams);
    group.userData = { faces, seams, sphere: geometry.boundingSphere, tally: mesh.tally,
                       known: mesh.known, mesh, meshed: meshedAs(mesh) };
    if (mesh.nets.length) {
      group.add(drawNets(mesh.net));
      group.userData.size = sizeOf(mesh.nets);
    }
    if (finer) refine(finer);
    finer = null;
    return group;
  }).catch((error) => {
    // a worker that failed is not asked again: Open CASCADE may have stopped for good
    if (worker && worker === mesher) { worker.terminate(); mesher = null; }
    done();
    throw error;
  }).finally(() => {
    if (!dropped) doing.delete(key);
  });
  built.set(key, solid);
  return solid;
}

// what the viewer shows: the entry's STEP file, its faces by surface (`faces`), or only where it
// has none (its `why` says why: its kernel wrote none, or it was too large to keep), or Open
// CASCADE cannot read it, its triangles (`mesh`)
const NONE = { src: '', step: '', why: '' };
let entry = NONE;
const legend = document.getElementById('kinds');
const meshNote = document.getElementById('mesh-note');
const meshWhy = document.getElementById('mesh-why');
const facesNote = document.getElementById('faces-note');
const facesNoteText = facesNote.textContent;
const meshing = document.getElementById('meshing');
// the control nets' switch, and what they say of the surfaces; whether they are drawn is kept
// from one entry to the next, and from one page to the next where the browser keeps it
const netsBar = document.getElementById('nets');
const netsButton = netsBar.querySelector('button');
const netsSize = netsBar.querySelector('span');
function showNets(on) {
  camera.layers[on ? 'enable' : 'disable'](NETS);
  netsButton.setAttribute('aria-pressed', String(on));
  try { localStorage.setItem('brep-bench.nets', on ? '1' : '0'); } catch (_) {}
}
try { showNets(localStorage.getItem('brep-bench.nets') === '1'); } catch (_) { showNets(false); }
netsButton.addEventListener('click', () => showNets(!camera.layers.isEnabled(NETS)));

// A reference shape's solid, its triangles drawn over the entry picked: tinted, see-through, and
// a little toward the camera, so that where the two solids' surfaces meet the tint covers the
// entry, where the reference stands out of the entry the tint shows in front of it, and where the
// entry stands out of the reference the entry shows untinted. Hidden while the reference itself
// is picked; whether it is drawn is kept like the control nets'.
const overlayBar = document.getElementById('overlay');
const overlayButton = overlayBar.querySelector('button');
const overlayNote = overlayBar.querySelector('span');
const referenceSrc = document.getElementById('view').dataset.reference || '';
let ghost = null;
function buildGhost() {
  if (!ghost) {
    ghost = bytesOf(referenceSrc).then((buffer) => {
      const geometry = loader.parse(buffer);
      geometry.computeVertexNormals();
      return new THREE.Mesh(geometry, new THREE.MeshStandardMaterial({
        color: dark.matches ? 0xffa54d : 0xe5701a, roughness: 0.6, metalness: 0.0,
        transparent: true, opacity: 0.4, depthWrite: false, side: THREE.DoubleSide,
        polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1 }));
    });
  }
  return ghost;
}
let overlaid = false;
function overlay() {
  const on = overlaid && entry.src !== referenceSrc;
  overlayButton.setAttribute('aria-pressed', String(overlaid));
  overlayBar.hidden = !referenceSrc || entry.src === referenceSrc;
  if (!referenceSrc) return;
  if (!on && !ghost) return;  // not asked for yet: nothing to read
  overlayNote.textContent = on ? 'Reading the reference…' : '';
  buildGhost().then((mesh) => {
    const now = overlaid && entry.src !== referenceSrc;
    if (now) scene.add(mesh); else scene.remove(mesh);
    overlayNote.textContent = now ? 'Orange: the reference, where it is at or outside the '
      + "entry's solid; untinted: where the entry stands out of it." : '';
  }, (error) => { overlayNote.textContent = `The reference could not be shown: ${error.message}.`; });
}
overlayButton.addEventListener('click', () => {
  overlaid = !overlaid;
  try { localStorage.setItem('brep-bench.overlay', overlaid ? '1' : '0'); } catch (_) {}
  overlay();
});
try { overlaid = localStorage.getItem('brep-bench.overlay') === '1'; } catch (_) {}

// the solid the legend and the paragraph on its mesh are of, while they are shown
let described = null;
function marks(showing) {
  described = null;
  meshNote.hidden = showing !== 'mesh';
  facesNote.hidden = showing !== 'faces';
  meshing.hidden = true;
  legend.hidden = true;
  netsBar.hidden = true;
}

function describe(group) {
  described = group;
  const t = group.userData.tally;
  legend.innerHTML = group.userData.known
    ? KINDS.filter(([k]) => t[k]).map(([k, c]) => `<span class=key><span style='background:#${
      c.toString(16).padStart(6, '0')}'></span>${k} ${t[k]}</span>`).join('')
    : `${Object.values(t).reduce((a, b) => a + b, 0)} faces; their surfaces could not be matched to them`;
  legend.hidden = false;
  netsBar.hidden = !group.userData.size;
  netsSize.textContent = group.userData.size || '';
  meshing.textContent = group.userData.meshed;
  meshing.hidden = false;
}

// The camera is fitted to the first solid drawn (not the first asked for: another may be picked
// while that one loads), and stays put as others are, so they can be compared.
let wanted = null;
let fitted = false;
function place(group) {
  if (shown) scene.remove(shown);
  shown = group;
  scene.add(shown);
  if (!fitted) {
    fitted = true;
    const { center, radius } = group.userData.sphere;
    const away = new THREE.Vector3(1, -1, 0.9).normalize()
      .multiplyScalar(radius / Math.sin(THREE.MathUtils.degToRad(15)) * 1.05);
    camera.position.copy(center).add(away);
    camera.near = radius / 100; camera.far = radius * 100;
    camera.updateProjectionMatrix();
    controls.target.copy(center);
  }
}

// the entry's triangles, saying why they are shown and not its STEP file
function showMesh(current, why) {
  marks('mesh');
  meshWhy.textContent = why;
  const solid = build(current.src);
  wait(current.src);
  solid.then((group) => {
    if (current !== wanted) return;  // another entry was picked while this one loaded
    place(group);
    wait(null);
  }, (error) => {
    if (current !== wanted) return;
    meshWhy.textContent = `Its triangles could not be shown: ${error.message}.`;
    wait(null);
  });
}

function show() {
  const current = entry;
  wanted = current;
  if (!current.step) {
    showMesh(current, current.why || 'It has no STEP file, so its triangles are shown.');
    return;
  }
  marks('faces');
  facesNote.textContent = facesNoteText;
  const solid = buildFaces(current.step);
  wait('step:' + current.step);
  solid.then((group) => {
    if (current !== wanted) return;
    place(group);
    wait(null);
    describe(group);
  }, (error) => {
    if (current !== wanted) return;
    if (current.src) {
      showMesh(current, `Open CASCADE could not read its STEP file in the browser `
        + `(${error.message}), so its triangles are shown instead.`);
    } else {
      facesNote.textContent = `Open CASCADE could not read its STEP file in the browser: `
        + `${error.message}.`;
      wait(null);
    }
  });
}

function frame() {
  controls.update();
  sun.position.copy(camera.position);
  renderer.render(scene, camera);
}

// the entry picked (the page's other script's `entry` event, its detail the paths of its
// triangles and its STEP file); nothing is drawn while the viewer is hidden
function picked(detail) {
  entry = detail || NONE;
  const any = entry.src || entry.step;
  renderer.setAnimationLoop(any ? frame : null);
  overlay();
  if (!any) { wait(null); return; }
  show();
}
document.addEventListener('entry', (event) => picked(event.detail));
new ResizeObserver(resize).observe(canvas);
resize();
// this module runs after the other script has picked the first entry
const first = document.querySelector('section.entry:not([hidden])');
picked(first && { ...first.dataset });
</script>"""


def mean_time(result, cases):
    """The geometric mean of a kernel's own time over the cases it passes or builds, as the
    overview has it (overview.js's meanTime); None where its runner was not timed alone."""
    rows = [row for cid, row in result["rows"].items() if cid in cases
            and row["outcome"] in ("pass", "built") and row.get("own_seconds") is not None]
    # no less than the harness tells apart (board.js's timeFloor)
    return statistics.geometric_mean(
        max(row["own_seconds"], 1e-9 if row.get("time_places", 3) >= 9 else 1e-6)
        for row in rows) if rows else None


def badge(result, cases):
    """A kernel's results as a small SVG, for its README: how many of the cases it passes, how many
    failed (wrong, crashed or timed out) if any did, which makes it red, and its mean time."""
    outcomes = [result["rows"].get(cid, {}).get("outcome", "missing") for cid in cases]
    failed = sum(mark(o) == "failed" for o in outcomes)
    time = mean_time(result, cases)
    label = "brep-bench"
    text = " · ".join([f"{outcomes.count('pass')} of {len(cases)} pass"]
                      + ([f"{failed} failed"] if failed else [])
                      + ([seconds_text(time)] if time is not None else []))
    # the widths are reckoned, and textLength holds whatever font there is to them
    a, b = (round(6.1 * len(t)) for t in (label, text))
    said = html.escape(f"{label}: {text}")
    return (f"<svg xmlns='http://www.w3.org/2000/svg' width='{a + b + 24}' height='20' role='img' "
            f"aria-label='{said}'><title>{said}</title>"
            f"<clipPath id='r'><rect width='{a + b + 24}' height='20' rx='3'/></clipPath>"
            f"<g clip-path='url(#r)'><rect width='{a + 12}' height='20' fill='#555'/>"
            f"<rect x='{a + 12}' width='{b + 12}' height='20' "
            f"fill='{'#b93a32' if failed else '#2b7d43'}'/></g>"
            "<g fill='#fff' font-family='Verdana,DejaVu Sans,sans-serif' font-size='11'>"
            f"<text x='6' y='14' textLength='{a}'>{label}</text>"
            f"<text x='{a + 18}' y='14' textLength='{b}'>{html.escape(text)}</text></g></svg>\n")


def web(data):
    """Copy harness/web/ into site/, each address of a script, of the style sheet or of
    board.json given a version (`?v=` and a hash of harness/web/'s files and of `data`,
    board.json's bytes). GitHub Pages lets a browser keep a file for ten minutes, so without it
    a browser can pair a deploy's pages with the last deploy's scripts, style sheet or
    board.json, and draw nothing.  Returns the version, for the case pages' addresses."""
    names = sorted(os.listdir(WEB))
    digest = hashlib.sha256(data)
    for name in names:
        with open(os.path.join(WEB, name), "rb") as f:
            digest.update(name.encode() + b"\0" + f.read())
    v = "?v=" + digest.hexdigest()[:12]
    for name in names:
        src, dest = os.path.join(WEB, name), os.path.join(SITE, name)
        if not name.endswith((".html", ".js")):
            shutil.copyfile(src, dest)
            continue
        with open(src, encoding="utf-8") as f:
            text = f.read()
        text = text.replace("'board.json'", f"'board.json{v}'")
        if name.endswith(".html"):
            text = re.sub(r"src='(\w+\.js)'", rf"src='\1{v}'", text)
            text = text.replace("href='style.css'", f"href='style.css{v}'")
        else:
            text = re.sub(r"from '\./(\w+\.js)'", rf"from './\1{v}'", text)
        with open(dest, "w", encoding="utf-8") as f:
            f.write(text)
    return v


def main():
    registry, results, cases, drawings = load()
    for k in registry.values():
        for name in (WORKAROUNDS, ELEGANCE):
            for cid in sorted(set(flags(k, name)) - set(cases)):
                print(f"kernels/{k['name']}/{name}: no case {cid}", file=sys.stderr)
    # an elegant entry is one that stands: flagged where it neither passes nor builds, it is
    # shown all the same, and said here
    for r in results:
        for cid, note in r["elegance"].items():
            o = r["rows"].get(cid, {}).get("outcome", "missing")
            if cid in cases and o not in ("pass", "built"):
                print(f"kernels/{r['kernel']}/{ELEGANCE}: {cid} is {o}", file=sys.stderr)
    os.makedirs(SITE, exist_ok=True)
    data = json.dumps(board(registry, results, cases, drawings), separators=(",", ":"),
                      ensure_ascii=False).encode()
    with open(os.path.join(SITE, "board.json"), "wb") as f:
        f.write(data)
    v = web(data)
    os.makedirs(os.path.join(SITE, "badges"), exist_ok=True)
    for r in results:
        with open(os.path.join(SITE, "badges", r["kernel"] + ".svg"), "w", encoding="utf-8") as f:
            f.write(badge(r, cases))
    ids = sorted(cases)
    for i, cid in enumerate(ids):
        category = cid.rpartition("/")[0]
        prev = ids[i - 1] if i and ids[i - 1].rpartition("/")[0] == category else None
        after = (ids[i + 1] if i + 1 < len(ids) and ids[i + 1].rpartition("/")[0] == category
                 else None)
        case_page(cases[cid], registry, results, drawings.get(cid), prev, after, v)
    print(f"site/: the board, board.json and {len(cases)} case pages written")


if __name__ == "__main__":
    main()
