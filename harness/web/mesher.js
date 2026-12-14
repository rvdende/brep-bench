// The case pages' viewer's worker (harness/site.py's VIEWER starts it): a STEP file's solid,
// read and meshed by Open CASCADE off the page's own thread, which stays free to draw, and is
// told what is being done and how far it has come.
//
// The page says where Open CASCADE is ({occt: its address}), which begins loading at once, and
// then hands over one file at a time: {step: its bytes, kinds: each kind of surface as [its name,
// its color as [r, g, b], its entities' names in a STEP file]}. It hears back {stage, ...} as the
// work goes (`read`, `nets`, `start`, `mesh`, `collect`, `refine`; `fraction` where how far is
// known), {done: the faces' triangles} once they are meshed roughly, and again, finer, unless the
// first is `final`; or {error: why not}. A file being meshed cannot be stopped: the page ends the
// worker and starts another.

// A STEP entity's parts, a simple entity's one and a complex entity's each in turn, its strings
// emptied: `NAME(a, (b, c), #3)` as {name: 'NAME', args: ['a', ['b', 'c'], '#3']}, a typed value
// (`LENGTH_MEASURE(1.)`) a part in its place. Enough for a control net and the unit of length.
function parts(body) {
  const tokens = body.match(/'(?:[^']|'')*'|[A-Z_][A-Z0-9_]*\s*\(|[(),]|[^\s(),']+/g) || [];
  let i = tokens[0] === '(' ? 1 : 0;  // a complex entity's parts are in one more '('
  const list = () => {  // the items after a '(', to its ')'
    const out = [];
    while (i < tokens.length) {
      const t = tokens[i++];
      if (t === ')') break;
      if (t === '(') out.push(list());
      else if (t.endsWith('(')) out.push({ name: t.slice(0, -1).trim(), args: list() });
      else if (t !== ',') out.push(t);
    }
    return out;
  };
  return list().filter((x) => x.name);
}

// The millimetres in the file's unit of length (Open CASCADE gives the faces in millimetres),
// as harness/mass/'s Model::unit reads it; null where it does not know it
const PREFIX = { '$': 1, '.MILLI.': 1e-3, '.CENTI.': 1e-2, '.DECI.': 1e-1, '.KILO.': 1e3,
                 '.MICRO.': 1e-6, '.NANO.': 1e-9 };
function millimetres(entities, at) {
  const scale = (e, depth = 0) => {
    if (!e || depth > 4) return null;
    const ps = parts(e.body);
    const si = ps.find((p) => p.name === 'SI_UNIT');
    if (si) {
      const prefix = PREFIX[si.args.length >= 2 ? si.args[si.args.length - 2] : '$'];
      return prefix === undefined ? null : prefix * 1000;
    }
    const by = ps.find((p) => p.name === 'CONVERSION_BASED_UNIT');
    const measure = by && at(by.args[1]);
    const m = measure && parts(measure.body).find((p) => p.name.endsWith('MEASURE_WITH_UNIT'));
    if (!m) return null;
    const v = typeof m.args[0] === 'object' ? m.args[0].args[0] : m.args[0];
    const of = scale(at(m.args[1]), depth + 1);
    return of === null ? null : parseFloat(v) * of;
  };
  for (const e of entities.values()) {
    if (e.names.includes('LENGTH_UNIT')) return scale(e);
  }
  return 1;
}

// The knot spans of a B-spline's parameter, its patches along it: the distinct knots in its
// domain, less one. A Bézier's is one (as harness/mass/'s implicit_knots has it); a uniform
// one's, its control points less its degree.
function spans(bezier, poles, degree, mults, knots) {
  if (bezier) return 1;
  if (!mults) return Math.max(1, poles - degree);
  const all = [];
  mults.forEach((m, k) => { for (let j = 0; j < +m; j++) all.push(parseFloat(knots[k])); });
  const lo = all[degree], hi = all[all.length - degree - 1];
  return Math.max(1, new Set(all.filter((u) => u >= lo && u <= hi)).size - 1);
}

// A B-spline surface's control net, from its entity: its control points (in millimetres), `rows`
// of them along u and `cols` along v, row after row in one array, its degrees, its knot spans
// and whether it is rational (as harness/step.py's kind has it: the entity says so). Null where
// it is not one.
function controlNet(e, at, mm) {
  const ps = parts(e.body);
  const bezier = ps.some((p) => p.name === 'BEZIER_SURFACE');
  let pu, pv, grid, knots = [];
  if (ps.length === 1) {
    const [{ name, args }] = ps;
    [pu, pv, grid] = [+args[1], +args[2], args[3]];
    if (name === 'B_SPLINE_SURFACE_WITH_KNOTS') knots = args.slice(8, 12);
  } else {
    const base = ps.find((p) => p.name === 'B_SPLINE_SURFACE');
    if (!base) return null;
    [pu, pv, grid] = [+base.args[0], +base.args[1], base.args[2]];
    const k = ps.find((p) => p.name === 'B_SPLINE_SURFACE_WITH_KNOTS');
    if (k) knots = k.args.slice(0, 4);
  }
  if (!Array.isArray(grid) || !Array.isArray(grid[0])) return null;
  const rows = grid.length, cols = grid[0].length;
  const points = new Float32Array(3 * rows * cols);
  for (let i = 0; i < rows; i++) {
    for (let j = 0; j < cols; j++) {
      const p = at(grid[i][j]);
      const c = p && parts(p.body).find((x) => x.name === 'CARTESIAN_POINT');
      const xyz = c && c.args.find(Array.isArray);
      if (!xyz) return null;
      for (let k = 0; k < 3; k++) points[3 * (i * cols + j) + k] = parseFloat(xyz[k] || 0) * mm;
    }
  }
  return {
    points, rows, cols, degree: [pu, pv],
    spans: [spans(bezier, rows, pu, knots[0], knots[2]),
            spans(bezier, cols, pv, knots[1], knots[3])],
    rational: e.names.includes('RATIONAL_B_SPLINE_SURFACE'),
  };
}

// The kind of each face in a STEP file, in the order Open CASCADE reads them: each solid's
// shells in turn (its outer shell, then its voids), each shell's faces as it lists them; and
// the control net of each B-spline surface a face lies on, once however many faces lie on it.
// `kindOf`: the kind an entity's name is of. `tell` is told how far it has come.
function readStep(text, kindOf, tell) {
  const entities = new Map();
  const record = /#(\d+)\s*=\s*((?:'(?:[^']|'')*'|[^;'])*);/g;
  let m;
  while ((m = record.exec(text))) {
    // its strings emptied to name it; its own text, which `parts` reads, kept as it is (a part
    // of the file's, not a copy)
    const bare = m[2].replace(/'(?:[^']|'')*'/g, "''");
    const names = bare.trim().startsWith('(')
      ? [...bare.matchAll(/([A-Z_][A-Z0-9_]*)\s*\(/g)].map((x) => x[1])
      : [(bare.match(/^\s*([A-Z_][A-Z0-9_]*)/) || [])[1] || '?'];
    entities.set(+m[1], { names, body: m[2],
                          refs: [...bare.matchAll(/#(\d+)/g)].map((x) => +x[1]) });
    tell('read', { fraction: record.lastIndex / text.length });
  }
  const surfaceOf = (face) => face.refs[face.refs.length - 1];
  const kindOfFace = (face) => {
    const surface = entities.get(surfaceOf(face));
    for (const n of surface ? surface.names : []) if (kindOf[n]) return kindOf[n];
    return 'other';
  };
  const kinds = [];
  const splines = new Set();
  for (const e of entities.values()) {
    if (!e.names.includes('MANIFOLD_SOLID_BREP') && !e.names.includes('BREP_WITH_VOIDS')) continue;
    for (const r of e.refs) {
      let shell = entities.get(r);
      if (shell && shell.names[0] === 'ORIENTED_CLOSED_SHELL') shell = entities.get(shell.refs[0]);
      if (!shell || !shell.names[0].endsWith('_SHELL')) continue;
      for (const f of shell.refs) {
        const face = entities.get(f);
        if (!face) continue;
        const kind = kindOfFace(face);
        kinds.push(kind);
        if (kind === 'bspline') splines.add(surfaceOf(face));
      }
    }
  }
  const at = (ref) => entities.get(+String(ref).slice(1));  // `#12`'s entity
  const mm = splines.size ? millimetres(entities, at) : null;
  const nets = [];
  let k = 0;
  for (const s of mm === null ? [] : splines) {
    tell('nets', { surfaces: splines.size, fraction: k++ / splines.size });
    const net = controlNet(entities.get(s), at, mm);
    if (net) nets.push(net);
  }
  return { kinds, nets };
}

// The control nets as the page draws them: each row of control points joined along u and along
// v (`lines`, a segment's two ends in turn), and every point (`dots`)
function joined(nets) {
  let points = 0, segments = 0;
  for (const { rows, cols } of nets) {
    points += rows * cols;
    segments += rows * (cols - 1) + (rows - 1) * cols;
  }
  const dots = new Float32Array(3 * points), lines = new Float32Array(6 * segments);
  let d = 0, l = 0;
  for (const { points: p, rows, cols } of nets) {
    dots.set(p, d);
    d += p.length;
    const join = (a, b) => {
      for (let k = 0; k < 3; k++) { lines[l + k] = p[3 * a + k]; lines[l + 3 + k] = p[3 * b + k]; }
      l += 6;
    };
    for (let i = 0; i < rows; i++) {
      for (let j = 0; j < cols; j++) {
        if (j + 1 < cols) join(i * cols + j, i * cols + j + 1);
        if (i + 1 < rows) join(i * cols + j, (i + 1) * cols + j);
      }
    }
  }
  return { lines, dots };
}

// Open CASCADE compiled for the browser (occt-import-js)
let occt = null;
function openCascade(base) {
  if (!occt) {
    occt = new Promise((ok) => {
      importScripts(base + 'occt-import-js.js');
      ok(self.occtimportjs({ locateFile: (name) => base + name }));
    }).catch(() => { throw new Error('occt-import-js did not load'); });
    occt.catch(() => {});  // said when a file is asked for
  }
  return occt;
}

// A stage of the work, said to the page: at once where the stage is a new one, and no more than
// some twenty times a second within one
let said = '', saidAt = 0;
function tell(stage, more = {}) {
  const now = performance.now();
  if (stage === said && now - saidAt < 50) return;
  said = stage;
  saidAt = now;
  postMessage({ stage, ...more });
}

// How finely Open CASCADE meshes a solid's faces, each as a fraction of its bounding box's
// diagonal (occt-import-js's `bounding_box_ratio`, the most its triangles may stand off its
// faces). A file is meshed ROUGH first, which is quick, and drawn; then again as finely as FINE,
// or as near it as keeps to some BUDGET triangles, and drawn again. How many triangles a
// deflection makes is not in the file, nor in its knots: a fine mesh of one 30 MB file is 2.3
// million triangles and a minute's work, of another 30 MB file 66 thousand. So the rough mesh
// is measured, and the finer one asked for as though its triangles grew as the deflection
// shrinks, which is as fast as they can: where they are curved faces' they grow a little more
// slowly (to the 0.85th power, on the first 30 MB file), and where ANGLE bounds them, as on a
// part of many small rounds, hardly at all, so the finer mesh can be coarser than it need be.
const ROUGH = 0.01, FINE = 0.0005, BUDGET = 500000, ANGLE = 0.2;

// the deflection of the finer mesh, given the rough one's triangles: none where it would come
// to less than twice as many as the rough one has
function finer(triangles) {
  const deflection = Math.max(FINE, ROUGH * triangles / BUDGET);
  return deflection < ROUGH / 2 ? deflection : null;
}

// A STEP file's solid, meshed by Open CASCADE to a `deflection` (a fraction of the diagonal of
// its bounding box: FINE's, ROUGH's): the triangles of each B-rep face, corner by corner
// (`positions`, `normals` where Open CASCADE gave them, and `colors`, each face's that of its
// surface's kind), the edges bounding each face (`seams`: those of its triangles that only one
// of them uses), how many faces there are of each kind (`tally`), and the deflection in
// millimetres (`sag`, by the diagonal of its triangles' bounding box). `step` is what readStep
// read of the file. Where the file's faces and Open CASCADE's are not as many, the kinds are
// not `known`, and every face is `other`.
function triangulate(oc, bytes, step, color, deflection) {
  const read = oc.ReadStepFile(bytes, { linearUnit: 'millimeter',
    linearDeflectionType: 'bounding_box_ratio', linearDeflection: deflection,
    angularDeflection: ANGLE });
  if (!read.success || !read.meshes.length) throw new Error('Open CASCADE could not read it');
  let faces = 0, triangles = 0;
  for (const m of read.meshes) {
    faces += m.brep_faces.length;
    for (const face of m.brep_faces) triangles += face.last - face.first + 1;
  }
  const known = faces === step.kinds.length;
  const positions = new Float32Array(9 * triangles);
  const colors = new Float32Array(9 * triangles);
  const normals = read.meshes.every((m) => m.attributes.normal)
    ? new Float32Array(9 * triangles) : null;
  const seams = [];
  const tally = {};
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  let g = 0, to = 0, done = 0;
  for (const m of read.meshes) {
    const p = m.attributes.position.array;
    const n = normals && m.attributes.normal.array;
    const index = m.index.array;
    const vertices = p.length / 3;
    for (let v = 0; v < p.length; v += 3) {
      for (let k = 0; k < 3; k++) {
        lo[k] = Math.min(lo[k], p[v + k]);
        hi[k] = Math.max(hi[k], p[v + k]);
      }
    }
    for (const face of m.brep_faces) {
      const kind = known ? step.kinds[g] : 'other';
      g++;
      tally[kind] = (tally[kind] || 0) + 1;
      const [red, green, blue] = color[kind];
      const uses = new Map();  // how many of the face's triangles use each edge, by its two ends
      for (let t = face.first; t <= face.last; t++) {
        for (let j = 0; j < 3; j++) {
          const a = index[3 * t + j], b = index[3 * t + (j + 1) % 3];
          for (let k = 0; k < 3; k++) {
            positions[to + k] = p[3 * a + k];
            if (n) normals[to + k] = n[3 * a + k];
          }
          colors[to] = red; colors[to + 1] = green; colors[to + 2] = blue;
          to += 3;
          const edge = a < b ? a * vertices + b : b * vertices + a;
          uses.set(edge, (uses.get(edge) || 0) + 1);
        }
        if ((++done & 4095) === 0) tell('collect', { triangles, fraction: done / triangles });
      }
      for (const [edge, used] of uses) {
        if (used !== 1) continue;
        const a = Math.floor(edge / vertices), b = edge % vertices;
        seams.push(p[3 * a], p[3 * a + 1], p[3 * a + 2], p[3 * b], p[3 * b + 1], p[3 * b + 2]);
      }
    }
  }
  const diagonal = triangles ? Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) : 0;
  return { positions, normals, colors, seams: new Float32Array(seams), tally, known, triangles,
           sag: deflection * diagonal };
}

// A STEP file's solid, meshed by Open CASCADE (`triangulate`), roughly and then, where that is
// worth another reading of the file, finer: each mesh handed to `post` as it is made, with
// whether it is the last (`final`) and, where the finer one is coarser than FINE for want of
// BUDGET, that (`capped`: {fine, budget}). The first also carries the control nets of the
// file's B-spline surfaces: what each is (`nets`, less its points), and all of them as lines
// and dots (`net`).
async function mesh(bytes, kinds, post) {
  const color = Object.fromEntries(kinds.map(([k, c]) => [k, c]));
  const kindOf = Object.fromEntries(kinds.flatMap(([k, , names]) => names.map((n) => [n, k])));
  tell('read', { fraction: 0 });
  const step = readStep(new TextDecoder('latin1').decode(bytes), kindOf, tell);
  tell('start');
  const oc = await occt;
  tell('mesh', { faces: step.kinds.length });
  const rough = triangulate(oc, bytes, step, color, ROUGH);
  const then = finer(rough.triangles);
  post({ ...rough, final: !then, nets: step.nets.map(({ points, ...net }) => net),
         net: joined(step.nets) });
  if (!then) return;
  tell('refine', { faces: step.kinds.length, triangles: rough.triangles });
  const fine = triangulate(oc, bytes, step, color, then);
  post({ ...fine, final: true, capped: then > FINE ? { fine: FINE, budget: BUDGET } : null });
}

onmessage = ({ data }) => {
  if (data.occt) { openCascade(data.occt); return; }
  mesh(new Uint8Array(data.step), data.kinds, (done) => {
    const handed = [done.positions, done.colors, done.seams];
    if (done.normals) handed.push(done.normals);
    if (done.net) handed.push(done.net.lines, done.net.dots);
    postMessage({ done }, handed.map((x) => x.buffer));
  }).catch((error) => postMessage({ error: error.message || String(error) }));
};
