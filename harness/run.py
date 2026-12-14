#!/usr/bin/env python3
"""Run every case against every kernel and grade the results.

    python3 harness/run.py                     # every kernel in kernels.json, every case
    python3 harness/run.py --kernel arris --case boolean/
    python3 harness/run.py --timeout 120
    python3 harness/run.py --plan plan.json    # what harness/changed.py says changed

A kernel's runner is asked for each case it has an implementation of (SPEC.md); a case it has none
of is missing, and so is a challenge it has not passed the case of (SPEC.md, "A challenge"). Writes results/<kernel>.json after a run of the whole suite (not of a part,
`--case`), or folds a plan's runs into the last one (`--plan`), and keeps each result's triangles
as results/meshes/<kernel>/<case>.stl for the drawings and the viewer.

What is timed is a kernel's shortest path to a boundary representation, and no more. Each case is
run once: a kernel whose runner writes STEP (`"step": true` in kernels.json) is given OUT.step as
well as OUT.stl, and a STEP written is its whole answer: the runner neither measures nor meshes
the solid. The file is then graded, untimed: harness/step.py reads what it is made of, and the
harness measures its solid itself (harness/mass/): its volume and area, graded to 1e-6, and its
centre of gravity and inertia, shown. Open CASCADE (harness/occt.py), where it is installed,
meshes the file for the drawings and the viewer; nothing it makes is graded. Where there is no
STEP (a kernel with no writer, or a writer that declined the solid), or the harness cannot measure
the file, the runner's own measures and triangles are graded, as they always were (where it wrote
a STEP, from a second run without OUT.step, untimed); but not where the harness has found that the
file holds no solid: that is a wrong answer whatever the runner's triangles are, and the measurer
says so before it measures, lest a time limit hide it. The timed run's wall-clock time, the CPU
time it spent (user and system, over every thread) and its peak memory (the largest resident set)
are kept, from the operating system's account of the runner's process, which the harness's
measurer starts and waits for (harness/measure/, Rust); nothing measured is graded. So is what
starting the runner costs, alone: it is given a case id no case has, `harness/start`, so that it
starts and builds nothing, a few times over (`startup`). With `--one-core` a case the kernel built is run a
second time on one core only, for what its other cores bought it; that run is timed and nothing
else. A runner pauses once it has loaded and found its case and again once it has answered (its
warm start, SPEC.md "A runner"), and the time and CPU time between are kept too, as the kernel's
own (`own_seconds`, `own_cpu_seconds`): neither loading the runner nor tearing it down counted,
and nothing subtracted. Stopping a process and continuing it costs microseconds of its own, more
than a refusal takes, so a runner also reads its own clock at its first pause's end and once the
kernel has answered, and says the time between in its reply (`seconds`): that is the kernel's
own where it is no more than what the harness timed, which stays the most it can be. Times are
kept to the nanosecond: a kernel's own time, by its runner's clock, can be under a microsecond.

A parameterized case (SPEC.md, "A parameterized case") is run at its public numbers, given in
BREP_BENCH_PARAMS, and graded and timed as any case; then at each of its probes, and, where
BREP_BENCH_SEED holds the seed, at each of its secret instances, each graded as a case is against
the case's formulas there. A probe's result is kept in its case's row (`probes`); of the secret set
only how many of each outcome, and the seed's SHA-256 (`secret`): no instance's numbers, measures
or reasons are kept or printed, and their STEP files are measured outside the measures' cache.
Standard library only
(but for the pictures' Open CASCADE; the measurer is for Linux and built by cargo, and where
there is none only a run's time is kept; pinning to one core needs Linux).
"""
import argparse
import concurrent.futures
import functools
import hashlib
import glob
import gzip
import json
import os
import platform
import collections
import math
import re
import shutil
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import params as parameters  # noqa: E402
import step  # noqa: E402
import stl  # noqa: E402
from suite import ROOT, cases, implements, kernels, source  # noqa: E402

# where a run of a parameterized case finds its numbers (SPEC.md, "A parameterized case"): a JSON
# object of each number by name
PARAMS = "BREP_BENCH_PARAMS"
# where the secret set's seed is, in the environment of the run that holds it; unset, the secret
# set is not run
SEED = "BREP_BENCH_SEED"

# How near a measure must be to the expected value, relative to it.
EXACT = 1e-6
# How near the volume of the runner's own triangles must be: a mesh is within its sag of the
# solid, so this only catches a mesh of some other solid.
MESHED = 2e-2
# How near the measures must be for a kernel with no exact measures of its own, which the harness
# then takes from the runner's triangles (`"measured": "mesh"`, SPEC.md).
FROM_MESH = 1e-3


def near(got, want, rel):
    return got is not None and abs(got - want) <= rel * max(abs(want), 1e-12)


def off(key, got, exp):
    """How far a measure `got` is from the expected one, relative: the volume's and the area's by
    their own size; the centroid's distance by the solid's radius of gyration (from the expected
    volume and inertia, else the cube root of its volume); the inertia tensor's largest difference
    by its largest term. None where there is no measure."""
    if got is None:
        return None
    want = exp[key]["value"]
    if key in ("volume", "area"):
        return abs(got - want) / max(abs(want), 1e-12)
    if key == "centroid":
        v = exp["volume"]["value"]
        i = exp.get("inertia", {}).get("value")
        size = math.sqrt((i[0][0] + i[1][1] + i[2][2]) / (2 * v)) if i else abs(v) ** (1 / 3)
        return math.dist(got, want) / size
    return (max(abs(g - w) for gr, wr in zip(got, want) for g, w in zip(gr, wr))
            / max(abs(w) for wr in want for w in wr))


def missed(case, measures, rel, keys=("volume", "area", "centroid", "inertia"), whose=""):
    """Why the `measures` (a dict) fail the case's expected ones within `rel`: a list of reasons."""
    exp, why = case["expect"], []
    for key in keys:
        if key not in exp:
            continue
        d = off(key, measures.get(key), exp)
        if d is None or d > rel:
            got = measures.get(key)
            shown = f"{got:.12g}" if isinstance(got, float) else repr(got)
            want = exp[key]["value"]
            wanted = f"{want:.12g}" if isinstance(want, float) else repr(want)
            why.append(f"{key} {shown} against {wanted}{whose}"
                       + (f" ({d:.2g} off)" if d is not None and key not in ("volume", "area")
                          else ""))
    return why


def tolerance(case):
    """How near a result's measures must be to pass: the case's own tolerance, else EXACT."""
    return case.get("tolerance") or EXACT


def grade(case, reply, mesh):
    """The outcome of one run: pass (built for an unsettled case), refused, wrong (with why) or
    crashed."""
    status = reply.get("status")
    if status == "refused":
        return "refused", reply.get("reason", "")
    if status != "ok":
        return "crashed", f"status {status!r}"
    why = []
    exp = case["expect"]
    if exp is None:
        # unsettled: no answer to grade against, only whether the solid is sound
        if mesh is None:
            return "wrong", "no triangles written"
        if not mesh["closed"]:
            return "wrong", f"triangles not closed ({mesh['unmatched_edges']} edges unmatched)"
        return "built", ""
    from_mesh = reply.get("measured") == "mesh"
    measures = {k: (mesh and mesh.get(k)) if from_mesh else reply.get(k)
                for k in ("volume", "area")}
    why += missed(case, measures, FROM_MESH if from_mesh else tolerance(case), ("volume", "area"))
    # the centroid and the inertia, the runner's own where it gives them, else its triangles'
    shape = {k: reply.get(k) if reply.get(k) is not None and not from_mesh else (mesh or {}).get(k)
             for k in ("centroid", "inertia")}
    exact = not from_mesh and all(reply.get(k) is not None for k in ("centroid", "inertia"))
    why += missed(case, shape, tolerance(case) if exact else FROM_MESH, ("centroid", "inertia"))
    if mesh is None:
        why.append("no triangles written")
    else:
        if not mesh["closed"]:
            why.append(f"triangles not closed ({mesh['unmatched_edges']} edges unmatched)")
        if not near(mesh["volume"], exp["volume"]["value"], MESHED):
            why.append(f"triangles' volume {mesh['volume']:.6g}")
    return ("pass", "") if not why else ("wrong", "; ".join(why))


def why_crashed(stderr, code):
    """What a crashed runner said last: a Rust panic's place and message, else its last line."""
    lines = [l for l in stderr.strip().splitlines() if l.strip() and not l.startswith("note:")]
    for i, line in enumerate(lines):
        if "panicked at" in line:
            # the place in the kernel's source, not where cargo keeps it
            said = re.sub(r"\S*/\.cargo/(git/checkouts|registry/src)/[^/]+/[^/]+/", "",
                          " ".join(lines[i:i + 2]))
            return re.sub(r"^thread '[^']*'( \(\d+\))? ", "", said)[:300]
    return (lines[-1] if lines else f"exit {code}")[:300]


class Ran:
    """How a process ran: its exit `code` (None if it ran out of time), what it wrote, and what it
    cost: wall-clock `seconds`, `cpu` seconds (user and system, of every thread of it and of the
    children it waited for) and `peak_mb`, the most memory it held resident at once (megabytes,
    1e6 bytes). `cpu` and `peak_mb` are None where there is no measurer to say (`measurer_command`).
    `own_seconds` and `own_cpu` are the kernel's own, between the runner's pauses (its warm start,
    the harness's measurer), None where it did not pause or the system does not say; and
    `own_seconds` the runner's own account of that time where its reply gives one that is no more
    (`own_time`). `span_seconds` is what the harness itself timed between the pauses, whatever
    the runner said."""

    def __init__(self, code, stdout, stderr, seconds, cpu=None, peak_mb=None, own_seconds=None,
                 own_cpu=None, span_seconds=None):
        self.code, self.stdout, self.stderr = code, stdout, stderr
        self.seconds, self.cpu, self.peak_mb = seconds, cpu, peak_mb
        self.own_seconds, self.own_cpu = own_seconds, own_cpu
        self.span_seconds = span_seconds


# where it can, a run is started and waited for by the harness's measurer, a process that holds
# next to nothing: on Linux a process's peak memory starts at its starter's, which would count the
# harness's own (every STL it has read) against the runner. The measurer is harness/measure/
# (Rust, for Linux), built here where it is not: it reads the clock at a runner's pauses as soon
# as a process can, where an interpreter's own time would be a good part of a short run's.
MEASURE_RS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "measure")
MEASURE_BIN = os.path.join(MEASURE_RS, "target", "release", "measure")
measurer = None


def crate_sources(crate):
    """The source files of one of the harness's Rust programs (the directory `crate`), in order."""
    src = os.path.join(crate, "src")
    try:
        names = sorted(n for n in os.listdir(src) if n.endswith(".rs"))
    except OSError:
        names = []
    return [os.path.join(crate, "Cargo.toml")] + [os.path.join(src, n) for n in names]


def crate_built(crate, binary):
    """Whether `crate`'s `binary` is built and no older than its sources (a stale one would do
    what the sources no longer say)."""
    try:
        built = os.path.getmtime(binary)
        return os.access(binary, os.X_OK) and all(os.path.getmtime(p) <= built
                                                  for p in crate_sources(crate))
    except OSError:
        return False


def crate_command(crate, binary):
    """`crate`'s command line, built first where it is not built or is stale; or a str, why it
    cannot be run (no cargo, or the build failed)."""
    name = os.path.relpath(crate, ROOT)
    if not crate_built(crate, binary):
        cargo = shutil.which("cargo")
        if cargo is None:
            return f"{name} is not built, and there is no cargo to build it"
        p = subprocess.run([cargo, "build", "--release", "--manifest-path",
                            os.path.join(crate, "Cargo.toml")], capture_output=True, text=True)
        if p.returncode != 0 or not crate_built(crate, binary):
            said_ = (p.stderr.strip().splitlines() or ["no output"])[-1]
            return f"{name} did not build: {said_[:200]}"
    return [binary]


@functools.lru_cache(maxsize=None)
def measurer_command():
    """The measurer's command line (harness/measure/, built first where it is not built or is
    stale), or None where there is none to be had: it is for Linux, and wants cargo to build it.
    Without it a run is timed whole and nothing else of it is measured, which is said once."""
    if not sys.platform.startswith("linux"):
        return None
    command = crate_command(MEASURE_RS, MEASURE_BIN)
    if isinstance(command, str):
        print(f"{command}: only the runs' time is kept, not their CPU time or peak memory",
              file=sys.stderr, flush=True)
        return None
    return command


# set in a runner's environment where it is measured: it is to pause, loaded and answered, for the
# harness to time between (its warm start, SPEC.md "A runner")
WARM = "BREP_BENCH_WARM"


def measured(request):
    """What the harness's measurer answers of `request`, started the first time it is wanted."""
    global measurer
    if measurer is None or measurer.poll() is not None:
        measurer = subprocess.Popen(measurer_command(), stdin=subprocess.PIPE,
                                    stdout=subprocess.PIPE, text=True, cwd=ROOT)
    measurer.stdin.write(json.dumps(request) + "\n")
    measurer.stdin.flush()
    line = measurer.stdout.readline()
    if not line:
        raise RuntimeError("the harness's measurer stopped")
    answer = json.loads(line)
    if "error" in answer:
        raise OSError(answer["error"])
    return answer


def own_time(stdout, code, most):
    """The kernel's own time as the runner's reply gives it (`seconds`: from its first pause's
    end until the kernel has answered, on its own clock; SPEC.md, "A runner"), or None where it gives
    none that can be taken: the run failed, the reply has no such number, or it is more than
    `most`, what the harness itself timed, which a run's own time cannot be."""
    if code != 0 or most is None:
        return None
    seconds = (last_json(stdout) or {}).get("seconds")
    if isinstance(seconds, bool) or not isinstance(seconds, (int, float)):
        return None
    return float(seconds) if math.isfinite(seconds) and 0 <= seconds <= most else None


# How long a runner may take over a case that gives no limit of its own (`timeout` in its header).
TIMEOUT = 60


def limit_of(case, timeout):
    """The seconds a run of `case` may take: `timeout` if one was asked for (`--timeout`), else
    the case's own, else TIMEOUT."""
    return timeout or case.get("timeout") or TIMEOUT


def execute(argv, timeout, core=None, numbers=None):
    """Run `argv` until it exits or `timeout` seconds pass, and say how it ran (`Ran`). With `core`,
    the process and every thread it starts may run on that core only; with `numbers`, a
    parameterized case's, they are given in PARAMS. The seed is never given."""
    env = {k: v for k, v in os.environ.items() if k not in (SEED, PARAMS)}
    env["RUST_BACKTRACE"] = "0"
    if numbers is not None:
        env[PARAMS] = json.dumps(numbers)
    own_seconds = own_cpu = span = None
    with tempfile.TemporaryDirectory() as tmp:
        out, err = os.path.join(tmp, "stdout"), os.path.join(tmp, "stderr")
        if measurer_command():
            # its warm start: the runner pauses, loaded, and again, answered (SPEC.md, "A runner")
            env[WARM] = "1"
            a = measured({"argv": argv, "cwd": ROOT, "env": env, "stdout": out, "stderr": err,
                          "timeout": timeout, "core": core})
            code, seconds, cpu, peak = a["code"], a["seconds"], a["cpu"], a["peak_bytes"] / 1e6
            own_seconds, own_cpu = a.get("own_seconds"), a.get("own_cpu")
            span = own_seconds
        else:
            # no measurer (not Linux, or no cargo to build it): the time alone
            with open(out, "wb") as o, open(err, "wb") as e:
                start = time.monotonic()
                p = subprocess.Popen(argv, stdout=o, stderr=e, stdin=subprocess.DEVNULL,
                                     cwd=ROOT, env=env)
                try:
                    code = p.wait(timeout)
                except subprocess.TimeoutExpired:
                    p.kill()
                    p.wait()
                    code = None
                seconds = time.monotonic() - start
            cpu = peak = None
        with open(out, encoding="utf-8", errors="replace") as o, \
                open(err, encoding="utf-8", errors="replace") as e:
            stdout, stderr = o.read(), e.read()
        # the runner's own account of its time, where it gives one: no more than the harness
        # timed between its pauses, or than the whole run where it did not pause
        said_ = own_time(stdout, code, seconds if span is None else span)
        if said_ is not None:
            own_seconds = said_
        return Ran(code, stdout, stderr, seconds, cpu, peak, own_seconds, own_cpu, span)


# the outcomes of a run that built a solid: it is run again on one core
BUILT = ("pass", "built", "wrong")


def last_json(text):
    """The last line of a program's output as a JSON object, or None."""
    try:
        reply = json.loads(text.strip().splitlines()[-1])
    except (ValueError, IndexError):
        return None
    return reply if isinstance(reply, dict) else None


def said(ran):
    """A runner's reply, the last line of its standard output as JSON, or None."""
    return last_json(ran.stdout)


def argv(command, cid, out_stl, out_step):
    """A run's command line: the case, OUT.stl, and OUT.step where the kernel's runner writes STEP
    (`out_step`, else None)."""
    return command + [cid, out_stl] + ([out_step] if out_step else [])


# the harness's own measurer of a STEP file's solid (harness/mass/, Rust), run in a process of its
# own (it is given a time limit, as a run is); built here where it is not, or is older than its
# sources: cargo build --release --manifest-path harness/mass/Cargo.toml
MASS_RS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "mass")
MASS_BIN = os.path.join(MASS_RS, "target", "release", "mass.exe" if os.name == "nt" else "mass")


def mass_sources():
    """The measurer's source files (harness/mass/), in order."""
    return crate_sources(MASS_RS)


@functools.lru_cache(maxsize=None)
def mass_command():
    """The measurer's command line, less the file, built first where it is not built or is stale;
    or a str, why it cannot be run (no cargo, or the build failed)."""
    return crate_command(MASS_RS, MASS_BIN)


def mass_of(out_step, timeout):
    """The mass properties of the solid in the STEP file at `out_step` (harness/mass/,
    `mass_command`): {"volume", "area", "centroid", "inertia", ...} (and `by_surface`, the solid
    with its loops taken by their surfaces' normals, where that differs; `by_seam`, with its loops
    along seams taken the way they unwrap, where one runs against the standard), or {"invalid": why}
    where the file holds no solid, or {"error": why} where it cannot measure the file. Untimed.
    The measurer says that a file holds no solid as soon as it knows, on a line of its own before
    it measures anything: where it then runs out of time, that is its answer."""
    command = mass_command()
    if isinstance(command, str):
        return {"error": command}
    try:
        p = subprocess.run(command + [out_step], capture_output=True, text=True,
                           timeout=timeout, cwd=ROOT)
    except subprocess.TimeoutExpired as e:
        # what it said before it was stopped (bytes, whatever `text` says), if anything
        said_ = e.stdout or b""
        return (last_json(said_.decode("utf-8", "replace") if isinstance(said_, bytes) else said_)
                or {"error": f"not measured in {timeout:g} s"})
    answer = last_json(p.stdout)
    if answer is None:
        said_ = (p.stderr.strip().splitlines() or ["no answer"])[-1]
        return {"error": f"harness/mass failed: {said_[:200]}"}
    return answer


# how long the harness gives itself to measure a STEP file before it falls back to the runner's own
# measures (`--mass-timeout`), apart from the time a runner is given: a file is rarely slow to
# measure, and one that is should not hold up the run for the case's whole limit
MASS_TIMEOUT = 30.0


def cores():
    """How many cores the run may use."""
    return len(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else \
        (os.cpu_count() or 1)


# how many files are measured at once, once every case has run (`--jobs`): measuring is untimed,
# so it may use every core, but only after the timed runs, which it would disturb
JOBS = cores()


class MassCache:
    """What harness/mass/ made of each STEP file a kernel wrote, by the file's SHA-256:
    results/mass/<kernel>.json, kept from run to run (CI keeps it in a cache of its own), so that
    a file a kernel writes again byte for byte is not measured again. It holds only what this
    measurer, with this time limit, made of the files: a change to harness/mass/'s sources, to
    harness/step.py or stl.py, or to the limit, starts it afresh."""

    def __init__(self, kernel, limit=MASS_TIMEOUT, jobs=JOBS):
        self.limit, self.jobs = limit, jobs
        mass_command()  # built now, if it must be, and not by each of the jobs at once
        self.path = os.path.join(ROOT, "results", "mass", kernel + ".json")
        digest = hashlib.sha256(f"limit {limit:g}\0".encode())
        for name in ("step.py", "stl.py"):
            with open(os.path.join(os.path.dirname(MASS_RS), name), "rb") as f:
                digest.update(f.read())
        for path in mass_sources():
            with open(path, "rb") as f:
                digest.update(b"\0" + os.path.basename(path).encode() + b"\0" + f.read())
        self.version = digest.hexdigest()
        self.files = {}
        try:
            with open(self.path) as f:
                kept = json.load(f)
            if kept.get("version") == self.version:
                self.files = kept.get("files", {})
        except (OSError, ValueError):
            pass
        self.hits = 0
        self.used = set()

    def measure(self, paths):
        """Each of `paths` measured (`mass_of`), from the cache where it has it, the rest `jobs` at
        once, and Open CASCADE's triangles of each measured written beside it, its name's .step
        made .stl, for the pictures (`triangles`): {path: measures}."""
        def one(p):
            with open(p, "rb") as f:
                k = hashlib.sha256(f.read()).hexdigest()
            self.used.add(k)
            got = self.files.get(k)
            if got is None:
                got = self.files[k] = mass_of(p, self.limit)
            else:
                self.hits += 1
            if "volume" in got and got.get("area"):
                triangles(p, p[:-len(".step")] + ".stl", abs(got["volume"]) / got["area"])
            return got
        with concurrent.futures.ThreadPoolExecutor(max(1, self.jobs)) as pool:
            return dict(zip(paths, pool.map(one, paths)))

    def save(self, prune=False):
        """Write it; with `prune`, after a run of every case, holding only the files that run
        wrote, so that it does not grow without end."""
        files = {k: v for k, v in self.files.items() if k in self.used} if prune else self.files
        os.makedirs(os.path.dirname(self.path), exist_ok=True)
        with open(self.path, "w") as f:
            json.dump({"version": self.version, "files": files}, f, separators=(",", ":"))


# harness/occt.py, which meshes a STEP file for the pictures, and how long it may take over one:
# its triangles are not graded, and a file it is slow over goes without them
OCCT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "occt.py")
PICTURE_TIMEOUT = 15.0
# Open CASCADE could not be loaded: no triangles of STEP files this run
no_occt = False


def triangles(out_step, out_stl, thickness):
    """Open CASCADE's triangles of the solid in the STEP file at `out_step`, written to `out_stl`
    (harness/occt.py), as finely as its `thickness` (volume over area) asks, for the drawings and
    the viewer: whether it wrote them. Untimed, not graded, in a process of its own; where Open
    CASCADE is not installed, there are none."""
    global no_occt
    if no_occt:
        return False
    try:
        p = subprocess.run([sys.executable, OCCT, out_step, out_stl, repr(thickness)],
                           capture_output=True, text=True, timeout=PICTURE_TIMEOUT, cwd=ROOT)
    except subprocess.TimeoutExpired:
        return False
    if "No module named 'OCP'" in p.stderr:
        no_occt = True
        print("harness/occt.py: Open CASCADE (cadquery-ocp) is not installed, so STEP files "
              "are not meshed for the drawings and the viewer", file=sys.stderr)
        return False
    answer = last_json(p.stdout)
    return answer is not None and "error" not in answer


# how harness/step.py's verdict of a STEP file that is no closed B-rep reads, as a wrong answer
NOT_A_SOLID = {"open": "its STEP's faces do not close into a solid",
               "triangles": "its STEP holds triangles, and no B-rep",
               "empty": "its STEP holds no solid and no faces"}


# why a STEP that holds the solid only with its loops taken against ISO 10303-42 fails
BY_SURFACE = ("its STEP's loops run anticlockwise about their surfaces' normals where same_sense is "
              "false, not about the faces' normals as ISO 10303-42 directs: read by the standard, "
              "the faces are the other sides of their loops (read its way, it holds the solid)")
BY_SEAM = ("its STEP's loops along seams run clockwise about their faces' normals, against "
           "ISO 10303-42: read by the standard, those faces are the rest of their surfaces, where "
           "the seams are not (read its way, it holds the solid)")


def grade_step(case, measured):
    """The outcome of a run whose solid was written as STEP and measured by the harness
    (`measured`, harness/mass/'s answer; SPEC.md, "Grading"): pass (built for an unsettled
    case) or wrong."""
    if measured["volume"] < 0:
        return "wrong", ("its STEP's solid is inside out: its faces face into it (its volume "
                         f"{measured['volume']:.10g})")
    exp = case["expect"]
    if exp is None:
        return "built", ""
    why = missed(case, measured, tolerance(case), whose=" (its STEP's)")
    return ("pass", "") if not why else ("wrong", "; ".join(why))


# the largest STEP file kept for the viewer, in bytes once gzipped (it is kept so, as
# <case>.step.gz, and the viewer unzips it): STEP has no binary form a reader takes, and its text
# zips to a fifth or less; a faceted solid's still runs to tens of megabytes, which the results'
# cache and the site would carry for every run; its make-up is kept whatever its size
STEP_KEPT = 10_000_000
# what a kept STEP file's name ends in
STEP_SUFFIX = ".step.gz"
# the largest STL file kept for the viewer and the drawings, in bytes (binary STL, 50 bytes a
# triangle: half a million triangles); a mesh larger is checked and graded all the same, but not
# kept, and its case page shows no solid where there is no STEP file to show either
STL_KEPT = 25_000_000


def keep_file(path, keep):
    os.makedirs(os.path.dirname(keep), exist_ok=True)
    shutil.copyfile(path, keep)


def keep_step(path, keep):
    """Keep the STEP file `path` gzipped as `keep` where it zips to no more than STEP_KEPT bytes:
    its size, gzipped and not, and whether it was kept, which the result keeps with the STEP's
    make-up and the case page says (`bytes`, `gzipped`, `kept`). The archive names no file and
    no time, so the same STEP zips to the same bytes."""
    os.makedirs(os.path.dirname(keep), exist_ok=True)
    with open(path, "rb") as f, open(keep, "wb") as raw:
        with gzip.GzipFile(filename="", mode="wb", compresslevel=9, fileobj=raw, mtime=0) as g:
            shutil.copyfileobj(f, g, 1 << 20)
    gzipped = os.path.getsize(keep)
    if gzipped > STEP_KEPT:
        os.remove(keep)
    return {"bytes": os.path.getsize(path), "gzipped": gzipped, "kept": gzipped <= STEP_KEPT}


def keep_mesh(path, keep):
    """Keep the STL file `path` as `keep` where it is no more than STL_KEPT bytes: its size and
    whether it was kept, which the result keeps with the mesh's check and the case page says
    (`bytes`, `kept`)."""
    size = os.path.getsize(path)
    if size <= STL_KEPT:
        keep_file(path, keep)
    return {"bytes": size, "kept": size <= STL_KEPT}


def graded(case, ran, out_stl, keep, timeout):
    """A run graded on the runner's own reply and triangles, as a kernel with no STEP is:
    (outcome, why, reply, mesh)."""
    if ran.code is None:
        return "timeout", f"over {timeout:g} s", None, None
    if ran.code != 0:
        return "crashed", why_crashed(ran.stderr, ran.code), None, None
    reply = said(ran)
    if reply is None:
        return "crashed", "no JSON reply", None, None
    mesh = None
    if reply.get("status") == "ok" and os.path.exists(out_stl):
        try:
            mesh = stl.check(stl.read(out_stl))
        except (ValueError, OSError) as e:
            return "wrong", f"unreadable STL: {e}", reply, None
        # kept for the drawings and the viewer (results/meshes, not committed)
        mesh.update(keep_mesh(out_stl, keep))
    return (*grade(case, reply, mesh), reply, mesh)


# what a case's timed run gave: its outcome (None while its STEP waits to be measured), why, the
# measures and how they were taken, its triangles' check, how it ran, its STEP's make-up, and the
# copy of its STEP waiting to be measured (or None)
First = collections.namedtuple("First", "outcome why reply mesh ran made pending")


def first_run(command, case, timeout, keep, kept_step, writes_step, work):
    """The timed run of one case (SPEC.md, "A runner"), and what can be graded of it at once
    (`First`). Where the runner wrote its solid as STEP and the file holds a closed solid, the
    file is kept in `work` to be measured once every case has run (`settle`); else the case is
    graded now, on the runner's own reply and triangles where it wrote no STEP."""
    with tempfile.TemporaryDirectory() as tmp:
        out_stl = os.path.join(tmp, "result.stl")
        out_step = os.path.join(tmp, "result.step") if writes_step else None
        ran = execute(argv(command, case["id"], out_stl, out_step), timeout,
                      numbers=case.get("numbers"))
        reply = said(ran) if ran.code == 0 else None
        if not (out_step and os.path.exists(out_step) and reply
                and reply.get("status") == "ok"):
            # no STEP: the kernel has no writer, or its writer declined the solid (`step_error`),
            # and the runner wrote its own triangles in its place; or the run failed
            outcome, why, reply, mesh = graded(case, ran, out_stl, keep, timeout)
            made = None
            if out_step and reply and reply.get("status") == "ok":
                made = ({"refused": str(reply["step_error"])} if reply.get("step_error") else
                        {"error": "no STEP written, and no step_error saying why"})
            return First(outcome, why, reply, mesh, ran, made, None)
        # the STEP is the answer: read for what it is made of now, measured later, untimed
        try:
            made = step.read(out_step)
        except (ValueError, OSError) as e:
            return First("wrong", f"its STEP cannot be read: {e}", None, None, ran,
                         {"error": f"unreadable STEP: {e}"}, None)
        made.update(keep_step(out_step, kept_step))
        verdict = step.verdict(made)
        if verdict in NOT_A_SOLID:
            return First("wrong", NOT_A_SOLID[verdict], None, None, ran, made, None)
        pending = os.path.join(work, case.get("key", case["id"]).replace("/", "--") + ".step")
        shutil.copyfile(out_step, pending)
        return First(None, "", None, None, ran, made, pending)


def settle(command, case, timeout, keep, made, pending, measured):
    """The grade of a case whose STEP was measured (`measured`, with `by_surface` its loops taken
    by their surfaces' normals, where that differs): (outcome, why, measures, mesh).
    A file that holds no solid (a loop that is not closed, a face whose loops bound no region of
    its surface) is wrong. Where the harness cannot measure a file it has found no such fault
    in, the runner's own measures and triangles are graded instead, from a second run without
    OUT.step, untimed; else Open CASCADE's triangles of the file are kept for the pictures."""
    for key, reason in (("by_surface", BY_SURFACE), ("by_seam", BY_SEAM)):
        other = measured.get(key) or {}
        if ("volume" not in measured or grade_step(case, measured)[0] == "wrong") \
                and "volume" in other and grade_step(case, other)[0] != "wrong":
            # read as its writer means it, the file holds the solid: that is why it fails
            return "wrong", reason, {"status": "ok", "measured": "step", **other}, None
    if "invalid" in measured:
        # no solid, whoever reads it: the runner's own measures and triangles are of something
        # the file does not hold, and are not graded in its place
        return "wrong", f"its STEP is no solid: {measured['invalid']}", None, None
    with tempfile.TemporaryDirectory() as tmp:
        out_stl = os.path.join(tmp, "result.stl")
        if "error" in measured:
            made["unmeasured"] = measured["error"]
            again = execute(command + [case["id"], out_stl], timeout, numbers=case.get("numbers"))
            return graded(case, again, out_stl, keep, timeout)
        outcome, why = grade_step(case, measured)
        mesh = None
        pictured = pending[:-len(".step")] + ".stl"  # Open CASCADE's, made beside the measures
        if os.path.exists(pictured):
            try:
                mesh = stl.check(stl.read(pictured))
                mesh.update(keep_mesh(pictured, keep))
            except (ValueError, OSError):
                mesh = None
        measures = {k: v for k, v in measured.items() if k not in ("by_surface", "by_seam")}
        return outcome, why, {"status": "ok", "measured": "step", **measures}, mesh


# the decimal places a time in seconds is kept to: nanoseconds, as finely as a runner's own clock
# tells a refusal's time (a fraction of a microsecond)
TIME_PLACES = 9


def one_core_seconds(command, case, timeout, core, writes_step):
    """The wall-clock time of the case run again on `core` alone, and the kernel's own of it
    (between the runner's pauses, else None), or None if it ran out of time or failed. Nothing of
    the run but its time is kept."""
    with tempfile.TemporaryDirectory() as tmp:
        out_step = os.path.join(tmp, "result.step") if writes_step else None
        ran = execute(argv(command, case["id"], os.path.join(tmp, "result.stl"), out_step),
                      timeout, core, case.get("numbers"))
    if ran.code != 0:
        return None
    return round(ran.seconds, TIME_PLACES), rounded(ran.own_seconds, TIME_PLACES)


def rounded(x, places):
    return None if x is None else round(x, places)


# a case id no case has: a runner given it starts, finds nothing to build, and exits (SPEC.md)
NO_CASE = "harness/start"
# how many times a runner is started for what starting it costs, the median kept
STARTS = 5


def startup(k, timeout, one_core=None):
    """What starting kernel `k`'s runner costs, building nothing: the median of STARTS runs given
    NO_CASE as a run is given a case, of their time, CPU time and peak memory, and with
    `one_core` of their time on that core alone, after one start not counted (the first after a
    build reads its files from disk). None if the runner does not exit of itself in time."""
    def median(xs):
        xs = sorted(x for x in xs if x is not None)
        return xs[len(xs) // 2] if xs else None

    with tempfile.TemporaryDirectory() as tmp:
        started = argv(k["command"], NO_CASE, os.path.join(tmp, "none.stl"),
                       os.path.join(tmp, "none.step") if k.get("step") is True else None)
        if execute(started, min(timeout or TIMEOUT, 60)).code is None:
            return None
        runs = [execute(started, min(timeout or TIMEOUT, 60)) for _ in range(STARTS)]
        if any(r.code is None for r in runs):
            return None
        out = {"seconds": round(median(r.seconds for r in runs), TIME_PLACES),
               "cpu_seconds": rounded(median(r.cpu for r in runs), TIME_PLACES),
               "peak_mb": rounded(median(r.peak_mb for r in runs), 1)}
        if one_core is not None:
            pinned = [execute(started, min(timeout or TIMEOUT, 60), one_core) for _ in range(STARTS)]
            out["one_core_seconds"] = round(median(r.seconds for r in pinned), TIME_PLACES)
    return out


# the files a Python distribution installed, one a line: of the distribution named first
FILES_OF = ("import importlib.metadata as m, sys\n"
            "for f in m.files(sys.argv[1]) or []: print(f.locate())")


def binary(k):
    """The size of kernel `k`'s binary: the files its `binary` in kernels.json names, beside the
    language runtime its runner runs on and the system's own libraries. Each is a path or a glob
    pattern, relative to the repository (a directory counts every file under it), or a Python
    distribution, {"python": INTERPRETER, "distribution": NAME}, its files as that interpreter
    installed them. {"bytes", "files", "of"}, `of` the entries counted, or None where they name
    nothing there is (not built)."""
    found = set()
    for entry in k.get("binary") or []:
        if isinstance(entry, dict):
            try:
                p = subprocess.run([entry["python"], "-c", FILES_OF, entry["distribution"]],
                                   cwd=ROOT, capture_output=True, text=True, timeout=60)
            except (OSError, subprocess.TimeoutExpired):
                continue
            paths = p.stdout.splitlines() if p.returncode == 0 else []
        else:
            paths = glob.glob(os.path.join(ROOT, entry), recursive=True)
        for path in paths:
            if os.path.isdir(path):
                found.update(os.path.join(d, f) for d, _, fs in os.walk(path) for f in fs)
            elif os.path.isfile(path):
                found.add(path)
    # each file once, however it was named
    files = {os.path.realpath(f) for f in found}
    if not files:
        return None
    return {"bytes": sum(os.path.getsize(f) for f in files), "files": len(files),
            "of": k["binary"]}


def implemented(k, c):
    """Whether kernel `k` has an implementation of case `c` (or keeps none apart from its runner)."""
    return implements(k, c["id"])


def overhead(k, timeout, one_core):
    """Kernel `k`'s `startup` and the size of its `binary`, each printed as it is known."""
    start = startup(k, timeout, one_core)
    said = (f"{start['seconds'] * 1000:.1f} ms" if start else "not known: it did not exit in time")
    print(f"{k['name']:<14} starting its runner, building nothing: {said}", flush=True)
    size = binary(k)
    print(f"{k['name']:<14} its binary: " + (f"{size['bytes'] / 1e6:.1f} MB in {size['files']} "
          f"file{'s' if size['files'] != 1 else ''}" if size else "none found"), flush=True)
    return start, size


def step_said(row):
    """A result's STEP, as a run prints it: its verdict, and why where there is no file."""
    made = row.get("step")
    if not made:
        return ""
    why = made.get("refused") or made.get("error")
    return f"  STEP {step.verdict(made)}" + (f": {why[:70]}" if why else "")


def run_kernel(k, chosen, timeout, one_core=None, mass_timeout=MASS_TIMEOUT, jobs=JOBS):
    """Run `chosen` cases with kernel `k` (`run_cases`): its rows, one per case, in case order. A
    challenge (SPEC.md, "A challenge") is run after the rest, and only where the case it requires
    passed, in this run or else in the kernel's last results; elsewhere it is locked: missing,
    with the case it waits on, and its runner is not asked."""
    gated = [c for c in chosen if c.get("requires")]
    cache = MassCache(k["name"], mass_timeout, jobs) if k.get("step") is True else None
    rows = run_cases(k, [c for c in chosen if not c.get("requires")], timeout, one_core, jobs,
                     cache)
    outcome = {row["case"]: row["outcome"] for row in last_rows(k["name"])}
    outcome.update({row["case"]: row["outcome"] for row in rows})
    open_ = [c for c in gated if outcome.get(c["requires"]) == "pass"]
    rows += run_cases(k, open_, timeout, one_core, jobs, cache) if open_ else []
    for c in gated:
        if c in open_:
            continue
        keep = os.path.join(ROOT, "results", "meshes", k["name"], c["id"])
        for ext in (".stl", STEP_SUFFIX, ".step"):
            if os.path.exists(keep + ext):
                os.remove(keep + ext)
        why = f"locked: open only to a kernel that passes {c['requires']}"
        row = row_of(c, "missing", why, None, None, None, None, UNPINNED)
        row["locked"] = c["requires"]
        rows.append(row)
        print(f"{k['name']:<14} {'locked':<8} {c['id']:<44} {'':33} {why}", flush=True)
    if cache:
        if cache.hits:
            print(f"{k['name']:<14} {cache.hits} STEP files measured before, and not again",
                  flush=True)
        cache.save(prune=len(chosen) == len(cases()))
    order = {c["id"]: i for i, c in enumerate(chosen)}
    return sorted(rows, key=lambda row: order[row["case"]])


def last_rows(name):
    """Kernel `name`'s rows in its last results, or none."""
    path = os.path.join(ROOT, "results", name + ".json")
    if not os.path.exists(path):
        return []
    with open(path) as f:
        return json.load(f).get("cases", [])


def instances(c):
    """The runs a parameterized case `c` asks for beyond its public one: (tier, name, case), each
    case `c` at other numbers, expecting what its formulas give there. Its probes; and, where the
    seed is given (SEED), its secret set, each named by its place in it alone."""
    fam = c.get("family")
    if not fam:
        return []
    out = [("probe", name, v) for name, v in fam.probes()]
    seed = os.environ.get(SEED)
    if seed:
        out += [("secret", str(i), v) for i, v in fam.secret(seed)]
    return [(tier, name, at(c, v, f"{c['id']}#{tier}-{i}")) for i, (tier, name, v)
            in enumerate(out)]


def at(c, numbers, key):
    """Parameterized case `c` at `numbers`: what its runner is given, and what it is graded
    against, its formulas there."""
    m = c["family"].measures(numbers)
    return dict(c, numbers=numbers, key=key, tolerance=c.get("tolerance"),
                expect={k: {"value": m[k], "exact": c["expect"][k]["exact"]}
                        for k in ("volume", "area")})


def run_cases(k, chosen, timeout, one_core, jobs, cache):
    """Run `chosen` cases with kernel `k`: its rows, one per case, in case order. Every case's timed
    run comes first, one after another, so that nothing else runs beside them; then the STEP
    files they wrote are measured, `jobs` at once, through `cache` (a `MassCache`, None for a
    kernel that writes no STEP), and graded. With `one_core`, a core's number, each case it builds (passes, builds or answers
    wrong, or writes a STEP to be measured) is run again on that core alone for
    `one_core_seconds`. A parameterized case is run at its public numbers, then at its probes and
    its secret instances (`instances`), whose results are kept in its row (`probe_rows`,
    `secret_tally`); their triangles and STEP files are not kept, and a secret instance's STEP is
    measured outside `cache`."""
    writes_step = k.get("step") is True
    limit = {c["id"]: limit_of(c, timeout) for c in chosen}
    work = tempfile.mkdtemp(prefix="brep-bench-")
    first, more = [], []
    try:
        for c in chosen:
            if c.get("family"):
                c = dict(c, numbers=c["family"].public)
            keep = os.path.join(ROOT, "results", "meshes", k["name"], c["id"] + ".stl")
            kept_step = keep[:-len(".stl")] + STEP_SUFFIX
            # and a STEP kept unzipped, as a run before STEP_SUFFIX left it
            for kept in (keep, kept_step, keep[:-len(".stl")] + ".step"):
                if os.path.exists(kept):
                    os.remove(kept)
            if not implemented(k, c):
                got = First("missing", "no implementation", None, None, None, None, None)
            else:
                got = first_run(k["command"], c, limit[c["id"]], keep, kept_step, writes_step, work)
                for tier, name, ic in instances(c):
                    # nothing of an instance is kept: its files are written in `work`
                    scratch = os.path.join(work, ic["key"].replace("/", "--"))
                    more.append((c["id"], tier, name, ic, scratch,
                                 first_run(k["command"], ic, limit[c["id"]], scratch + ".stl",
                                           scratch + STEP_SUFFIX, writes_step, work)))
            one = UNPINNED
            if one_core is not None and (got.outcome in BUILT or got.pending):
                one = one_core_seconds(k["command"], c, limit[c["id"]], one_core,
                                       writes_step)
            first.append((c, keep, got, one))
            if got.pending:
                print(f"{k['name']:<14} {'ran':<8} {c['id']:<44} {cost_of(got.ran)} its STEP to be "
                      "measured", flush=True)
        # the STEP files measured, untimed, every core at work, and meshed for the pictures
        pending = [got.pending for _, _, got, _ in first if got.pending]
        pending += [got.pending for _, tier, _, _, _, got in more
                    if got.pending and tier == "probe"]
        if pending:
            print(f"{k['name']:<14} measuring {len(pending)} STEP files, {jobs} at once", flush=True)
        measured = cache.measure(pending) if pending else {}
        hidden = [got.pending for _, tier, _, _, _, got in more if got.pending and tier == "secret"]
        if hidden:
            # a cache of its own, never saved: no measure of a secret instance is kept
            measured.update(MassCache(k["name"], cache.limit, jobs).measure(hidden))
        rows = []
        for c, keep, got, one in first:
            outcome, why, reply, mesh = got.outcome, got.why, got.reply, got.mesh
            if got.pending:
                outcome, why, reply, mesh = settle(k["command"], c, limit[c["id"]], keep, got.made,
                                                   got.pending, measured[got.pending])
            rows.append(row_of(c, outcome, why, reply, mesh, got.ran, got.made, one))
            print(f"{k['name']:<14} {outcome:<8} {c['id']:<44} {cost_of(got.ran)} {why[:70]}"
                  f"{step_said(rows[-1])}", flush=True)
            ran = [m for m in more if m[0] == c["id"]]
            if ran:
                rows[-1].update(instance_rows(k, c, ran, limit[c["id"]], measured))
        return rows
    finally:
        shutil.rmtree(work, ignore_errors=True)


def instance_rows(k, c, ran, timeout, measured):
    """What a parameterized case's row keeps of its instances' runs (`ran`, from `run_cases`):
    each probe's result (`probes`), and of the secret set only how many of each outcome there were
    and the seed's SHA-256 (`secret`). A probe's line is printed as a case's is; a secret
    instance's is not."""
    probes, secret = [], {}
    for _, tier, name, ic, scratch, got in ran:
        outcome, why, reply, mesh = got.outcome, got.why, got.reply, got.mesh
        if got.pending:
            outcome, why, reply, mesh = settle(k["command"], ic, timeout, scratch + ".stl",
                                               got.made, got.pending, measured[got.pending])
        if tier == "secret":
            secret[outcome] = secret.get(outcome, 0) + 1
            continue
        row = row_of(ic, outcome, why, reply, mesh, got.ran, got.made, UNPINNED)
        probes.append({"name": name, "params": ic["numbers"], "outcome": outcome, "why": why,
                       "seconds": row["seconds"], "measured": row["measured"],
                       "volume": row["volume"], "area": row["area"],
                       "expect": {key: ic["expect"][key]["value"] for key in ("volume", "area")},
                       "step": step.verdict(got.made) if got.made else None})
        print(f"{k['name']:<14} {outcome:<8} {c['id'] + ' @ ' + name:<44} {cost_of(got.ran)} "
              f"{why[:70]}", flush=True)
    out = {"probes": probes}
    if secret:
        seed = os.environ[SEED]
        out["secret"] = {"sha256": parameters.digest(seed), "count": sum(secret.values()),
                         "tally": secret}
        print(f"{k['name']:<14} {'secret':<8} {c['id']:<44} {'':33} "
              + ", ".join(f"{n} {o}" for o, n in sorted(secret.items())), flush=True)
    return out


# a case not run again on one core (`one_core_seconds`'s None is a run that failed)
UNPINNED = object()


def cost_of(ran):
    return (f"{ran.seconds:8.3f} s {ran.cpu if ran.cpu is not None else 0:8.3f} cpu "
            f"{ran.peak_mb or 0:7.1f} MB" if ran else " " * 33)


def row_of(c, outcome, why, reply, mesh, ran, made, one):
    """A result's row, as results/<kernel>.json keeps it."""
    row = {
        "case": c["id"], "outcome": outcome, "why": why,
        "seconds": rounded(ran and ran.seconds, TIME_PLACES),
        "cpu_seconds": rounded(ran and ran.cpu, TIME_PLACES),
        "time_places": TIME_PLACES,  # 6 before nanoseconds; rows with none: 3, milliseconds
        "peak_mb": rounded(ran and ran.peak_mb, 1),
        # the kernel's own: by the runner's own clock where its reply says (and no more than
        # the harness timed), else between the runner's pauses (its warm start), where it paused
        "own_seconds": rounded(ran and ran.own_seconds, TIME_PLACES),
        "own_cpu_seconds": rounded(ran and ran.own_cpu, TIME_PLACES),
        "measured": (reply or {}).get("measured", "exact"),
        "volume": (reply or {}).get("volume"), "area": (reply or {}).get("area"),
        "faces": (reply or {}).get("faces"), "mesh": mesh,
        # the centre of gravity and the inertia about it (unit density): of the STEP's solid
        # where the harness measured it, else of the triangles
        "centroid": (reply or {}).get("centroid") or (mesh or {}).get("centroid"),
        "inertia": (reply or {}).get("inertia") or (mesh or {}).get("inertia"),
    }
    if made is not None:
        row["step"] = made
    if one is not UNPINNED:
        row["one_core_seconds"], row["one_core_own_seconds"] = one or (None, None)
    return row


def version(k):
    if k.get("version"):
        try:
            return subprocess.run(k["version"], capture_output=True, text=True,
                                  cwd=ROOT, timeout=60).stdout.strip() or None
        except (OSError, subprocess.TimeoutExpired):
            pass
    return None


def tally(rows):
    out = {}
    for row in rows:
        out[row["outcome"]] = out.get(row["outcome"], 0) + 1
    return out


def spent(rows):
    """What a kernel's runs cost, in a line: their time and CPU time summed, their largest peak."""
    ran = [r for r in rows if r["outcome"] != "missing"]
    cpu = [r["cpu_seconds"] for r in ran if r.get("cpu_seconds") is not None]
    peak = [r["peak_mb"] for r in ran if r.get("peak_mb") is not None]
    out = f"{len(ran)} runs, {sum(r['seconds'] for r in ran):.1f} s"
    if cpu:
        out += f", {sum(cpu):.1f} s of CPU"
    if peak:
        out += f", at most {max(peak):.0f} MB"
    return out


@functools.cache
def host():
    """The machine a run is made on, since its times and memory are of that machine: its processor,
    how many cores the runs may use, its system, and the least peak memory a run can read there."""
    cpu = platform.processor() or platform.machine()
    try:
        with open("/proc/cpuinfo") as f:
            for line in f:
                if line.startswith("model name"):
                    cpu = line.split(":", 1)[1].strip()
                    break
    except OSError:
        pass
    out = {"cpu": cpu, "cores": cores(), "system": platform.platform(terse=True)}
    if measurer_command():
        # the peak of a process that holds next to nothing, the measurer itself, given nothing to
        # measure: below that no run can read
        out["least_mb"] = round(execute(measurer_command(), 60).peak_mb, 1)
    return out


def record(k, rows, start, size, last=None):
    """Write results/<kernel>.json from its rows, of a run now or else of the `last` one, with its
    runner's `startup` (`start`) and the size of its binary (`size`)."""
    result = {"kernel": k["name"], "version": last["version"] if last else version(k),
              "measured": k.get("measured", "exact"),
              "run": last["run"] if last else time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
              "host": last.get("host") if last else host(),
              "startup": start, "binary": size,
              "tally": tally(rows), "cases": rows}
    with open(os.path.join(ROOT, "results", k["name"] + ".json"), "w") as f:
        json.dump(result, f, indent=1)
        f.write("\n")


def run_plan(plan, timeout, one_core=None, mass_timeout=MASS_TIMEOUT, jobs=JOBS):
    """Run what a plan from changed.py names, and fold it into each kernel's last results: their
    other rows are kept, and rows of cases that no longer exist are dropped (with their meshes)."""
    current = {c["id"]: c for c in cases()}
    registry = {k["name"]: k for k in kernels() if k.get("command")}
    for name, k in registry.items():
        path = os.path.join(ROOT, "results", name + ".json")
        last = {"cases": []}
        if os.path.exists(path):
            with open(path) as f:
                last = json.load(f)
        rows = {row["case"]: row for row in last["cases"]}
        wanted = [current[cid] for cid in plan["run"].get(name, []) if cid in current]
        gone = [cid for cid in rows if cid not in current]
        if not wanted and not gone:
            continue
        for cid in gone:
            del rows[cid]
            for ext in (".stl", STEP_SUFFIX, ".step"):
                mesh = os.path.join(ROOT, "results", "meshes", name, cid + ext)
                if os.path.exists(mesh):
                    os.remove(mesh)
        # whether its runner is asked for anything: if not, it was not built (changed.py)
        asked = any(implemented(k, c) for c in wanted)
        # measured again when the kernel's whole suite runs (its runner changed) or they never
        # were, and the runner is to build something; a plan of a few cases keeps the last
        if asked and (len(wanted) == len(current) or not last.get("startup")):
            start, size = overhead(k, timeout, one_core)
        else:
            start, size = last.get("startup"), last.get("binary")
        rows.update({row["case"]: row for row in run_kernel(k, wanted, timeout, one_core,
                                                            mass_timeout, jobs)})
        # with nothing run (cases dropped, or only ones it has no implementation of), the runner
        # was not built: keep the last run's version
        record(k, [rows[cid] for cid in current if cid in rows], start, size,
               None if asked or "run" not in last else last)
        print(f"{name}: {tally(rows.values())}; {spent(rows.values())}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--kernel", action="append", help="kernel name (repeatable)")
    ap.add_argument("--case", default="", help="run the cases whose id starts with this")
    ap.add_argument("--plan", help="run what this plan from changed.py names, and fold it into "
                    "the last results")
    ap.add_argument("--timeout", type=float,
                    help="how many seconds a run may take, of every case, also one that gives its "
                    f"own in its header (default: that, else {TIMEOUT})")
    ap.add_argument("--mass-timeout", type=float, default=MASS_TIMEOUT,
                    help="how long harness/mass/ may take over one STEP file before the "
                    "runner's own measures are graded instead (default %(default)g s)")
    ap.add_argument("--jobs", type=int, default=JOBS,
                    help="how many STEP files to measure at once, after the timed runs "
                    "(default: the cores the run may use, %(default)d)")
    ap.add_argument("--one-core", action="store_true",
                    help="run each case a kernel builds again on one core alone, for its speedup "
                    "on all of them (Linux)")
    args = ap.parse_args()
    one_core = None
    if args.one_core:
        if not hasattr(os, "sched_setaffinity"):
            ap.error("--one-core needs a system that can pin a process to a core (Linux)")
        one_core = min(os.sched_getaffinity(0))
    os.makedirs(os.path.join(ROOT, "results"), exist_ok=True)
    if args.plan:
        with open(args.plan) as f:
            plan = json.load(f)
        if not plan["full"]:
            run_plan(plan, args.timeout, one_core, args.mass_timeout, args.jobs)
            return
    chosen = cases(args.case)
    for k in kernels():
        if not k.get("command") or (args.kernel and k["name"] not in args.kernel):
            continue
        # a part of the suite is a check in hand, not a result: only a whole run is recorded, and
        # only it measures the runner's start-up and binary
        if not args.case:
            start, size = overhead(k, args.timeout, one_core)
        rows = run_kernel(k, chosen, args.timeout, one_core, args.mass_timeout, args.jobs)
        if not args.case:
            record(k, rows, start, size)
        print(f"{k['name']}: {tally(rows)}; {spent(rows)}")


if __name__ == "__main__":
    main()
