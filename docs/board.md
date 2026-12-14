# The board

The results are published at
**[bmander.github.io/brep-bench](https://bmander.github.io/brep-bench/)**. The board ranks no
kernel above another and lists them in the order of `kernels.json`, though any of its tables
can be sorted: a click on a column's head (or its arrow) sorts the rows by it, ascending, then
descending, then back to the order drawn, with blank cells last. It has:

- **An overview:** each kernel's outcomes, drawn as a bar a case grouped by outcome (its time
  above the middle and its peak memory below, its total time and memory summed beside them), how
  many it passed or built by a workaround and as a faceted solid (below), how many of its solids
  its STEP files hold as closed B-reps (or that it cannot write STEP, or is not set up to; below),
  each category's outcomes by kernel, and a strip of every case's outcome for every kernel; and,
  for the parameterized cases (see [SPEC.md](../SPEC.md#a-parameterized-case)), a bar of a
  kernel's outcomes across their other numbers, its probes and secret instances together, with ⚠
  and a count where it got some wrong whose public outcome is not wrong.
- **An explorer** of every case, searchable by title, id and tag and filtered by category, tag,
  whether the case is settled (has an expected answer: a closed form or two kernels' agreement; see
  [SPEC.md](../SPEC.md#principles)), whether a kernel shown has an implementation of it flagged
  elegant (see [SPEC.md](../SPEC.md#an-implementation)), and each kernel's outcome (or whether its
  implementation is elegant). It has views of the cases no kernel passes, the cases one kernel
  alone passes, the cases the kernels shown differ on, and the cases with a workaround, the cases
  with a faceted solid, and the cases whose STEP is not a closed B-rep. Its cells show each outcome, or each run's time or peak memory, and a column
  sorts by what its cells show. Its address records its filters and its sort, so a view can be
  linked.
- **A page for each kernel:** its outcomes by category, its refusals grouped by reason, its wrong
  answers, crashes and timeouts, its workarounds grouped by the missing feature, its elegant
  implementations and what makes each so, its faceted solids, its STEP verdicts tallied with the
  cases whose STEP is not a closed B-rep and why, its parameterized cases across their numbers
  (its public outcome, its probes and its secret set counted, and the probes it got wrong where
  its public outcome is not), and its times and memory.
- **A badge for each kernel,** `badges/NAME.svg`, for its own README: how many cases it passes, how
  many failed (wrong, crashed or timed out) if any did, which turns it from green to red, and its
  mean time, the overview's. It is drawn again whenever the site is:
  `[![brep-bench](https://brepbench.org/badges/NAME.svg)](https://brepbench.org/kernel.html?k=NAME)`
- **A performance page:** every run's time, CPU time or peak memory as a log-scale dot plot, each
  the solid built and written as STEP, not meshed or measured, where its kernel writes STEP; a
  summary per kernel; kernels compared pairwise, as geometric-mean ratios over the cases both
  pass; medians by category and the slowest cases; multicore use (cores kept busy, speedup over
  one core, efficiency); and each kernel's binary size. Loading each runner is left out by
  default: the kernel's own time is the runner's own account of it, else timed between the
  runner's pauses (its warm start, SPEC.md), else the run's less its start-up, and a switch counts it again. Results recorded before these measurements show as
  not measured, with the start-up estimated from the kernel's fastest run and marked `*`.
- **A page for each case:** the description; its expected volume and area with their closed
  forms (or, for an unsettled case, a note that it has none yet); a drawing of the expected solid
  (three views and an isometric); a table of every kernel's entry at a glance, a column each (its
  outcome, its errors or measures, its time, CPU time and peak memory, and its lines of code,
  comments left out), its columns sorted by a click on a row's head; and the entry picked, by a click on that table or
  on the buttons under it: its solid in a 3D viewer, as its STEP file has it (meshed in the
  browser by Open CASCADE, occt-import-js), each face colored by the kind of its surface, with
  the edges between them drawn, and, at a click on *Control nets*, each B-spline surface's
  control points, joined in rows along u and along v and faint where the solid hides them, with
  how many surfaces, control points and patches (knot spans) there are, the largest, and whether
  any is rational; while the solid loads, a ring over the viewer fills as its file is
  downloaded, and then says what is being done to it (the file read, its faces meshed by Open
  CASCADE off the page's own thread, with the seconds that has taken, and their edges found),
  and picking another entry meanwhile drops that work for the new one's; the faces are meshed
  roughly first (to 0.01 of the solid's bounding box's diagonal) and drawn, then again as finely
  as 0.0005 of it, or as near that as the rough mesh's triangles foretell keeps to 500,000, and
  drawn again in its place, with a sentence under the viewer saying how finely and how many
  triangles (a solid whose finer mesh was dropped for another entry stays rough); only where it has no
  STEP file to show (its kernel writes none,
  or the file, gzipped, was larger than 10 MB and deleted) or the file cannot be read, its triangles
  instead (Open CASCADE's of the file, or its runner's own), with a sentence saying which and why,
  and with any open edges of the mesh marked in red; and where its triangles were too large to keep
  as well (over 25 MB), no solid, and a sentence saying so;
  its time (the solid built and written as STEP, not meshed; see
  [SPEC.md](../SPEC.md#step-is-the-answer)); its notes (why it failed, what it works around, what makes it elegant); its data (its measures against the
  expected ones, which other kernels it agrees with, its faces, its mesh, its STL and its STEP
  file to download with their sizes (or, where one was too large to keep, its size), and its STEP: its verdict (below) and what its STEP file says the solid is made of: whether it
  is a B-rep of faces on surfaces, a faceted B-rep or triangles, its faces by surface, its edges
  by curve, its topology, how many faces are flat triangles and how many edges are unpaired; or
  why it has none);
  and its code. `#k=NAME` in the address picks a kernel's entry, as the explorer's and the kernel
  pages' links do. A case that names a reference shape (SPEC.md) has one more entry, first:
  *reference*, the original solid the case asks for, shown in the viewer from its STEP file, with its files
  to download and what its STEP file is made of; and, at a click on *Overlay reference* under the
  viewer, its triangles are drawn over any kernel's solid, tinted and see-through, so a result can
  be held against the original. A parameterized case's page also has its numbers, their public
  values and ranges, and the boundaries its author named; two more rows in the table of entries,
  each kernel's probes and secret instances passed, the cell taking the worst outcome among them,
  and ⚠ by an outcome that is not wrong where some probe or secret instance is; in each entry, a
  strip a number, each dot a probe that moves it, at its value on a logarithmic axis, coloured by
  its outcome, and the probes that did not pass and why; a grid of every kernel's outcome at every
  probe; and each kernel's count of each outcome of the secret set, with the seed's SHA-256.
- **Faceted solids,** marked ▦: a solid stored as a mesh in B-rep form, a face for every
  triangle or two, where the other kernels bound the same solid by a few curved faces. The board
  marks a result faceted where its solid has at least ten times as many faces as the median of
  the other kernels' solids of the case, and at least 50. The counts are read from a result's
  STEP file where its kernel writes one, else they are its runner's own `faces` (see
  [SPEC.md](../SPEC.md#a-runner)), so the mark is the board's reading of them; it
  changes no grade. A kernel measured from its mesh can pass with a faceted solid, since its
  triangles are its measure.
- **STEP,** for every solid a kernel builds (see [SPEC.md](../SPEC.md#a-runner), STEP). A kernel
  whose runner writes STEP has each file judged: **B-rep** (a solid of faces on surfaces, its
  shell closed), **faceted** (a mesh stored as a B-rep), **triangles** (tessellated, no B-rep),
  **open** (faces that do not close into a solid) or **empty**; or, where it wrote no file,
  **refused** (its kernel's writer declined the solid, and the runner says why) or **failed**
  (the runner crashed or ran out of time on it, wrote nothing and said nothing, or wrote a file
  that cannot be read). These are told apart from a kernel that **cannot** write STEP (it has no
  writer; `kernels.json` says why) and one that is **not set up** (its runner has not been set up
  to write STEP yet, which says nothing of the kernel). The verdict changes no grade.
- **`board.json`:** every outcome of every case in one file, which the pages read.

The pages are built by `harness/site.py` from `harness/web/`; see [running the bench](running.md).
