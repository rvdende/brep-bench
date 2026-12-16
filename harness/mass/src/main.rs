//! The mass properties of the solid in a STEP file (ISO 10303-21), from its exact geometry: its
//! volume, its area, its centre of gravity and its moments of inertia. No crates.
//!
//!     mass FILE.step     # prints them as JSON
//!
//! The harness grades a kernel on the STEP file it writes (SPEC.md, "STEP is the answer"), so the
//! file's own solid is measured here, by the harness, the same way for every kernel, and not by
//! any one kernel's reader. harness/run.py's `mass_of` runs it, and builds it first where it is not
//! built or is older than its sources
//! (`cargo build --release --manifest-path harness/mass/Cargo.toml`).
//!
//! How. By the divergence theorem each measure of the solid is an integral over its boundary of a
//! polynomial in the position times the outward normal: the volume is ∮ (x·n)/3 dA, its first
//! moment ∫ x dV is ∮ (x²/2) n_x dA, its second moment ∫ x² dV is ∮ (x³/3) n_x dA, and so on. Each
//! face is a surface S(u, v) trimmed by loops of edges, and its integral ∬ F(S, S_u × S_v) du dv
//! over the trimmed region of the (u, v) plane is, by Green's theorem, -∮ H du round the loops,
//! where H(u, v) = ∫ F(u, s) ds from a fixed v_ref to v. Both integrals are taken by Gauss
//! quadrature, the one round the loops adaptively (Gauss-Kronrod), to about 1e-12 of the solid's
//! size.
//!
//! The loops are put on the (u, v) plane by inverting the points of each edge's curve in space
//! onto the face's surface (closed forms for the analytic surfaces, Newton's method on a
//! B-spline), never by the file's own curves in (u, v), which many writers leave out and some
//! write loosely. A periodic parameter (an angle) is unwrapped along each loop, so that a loop
//! round a cylinder or a torus is followed as it winds. Where an edge passes through a singular
//! point of its surface (the pole of a sphere, the apex of a cone) the loop runs along the
//! singular line in (u, v) from the direction it arrives in to the one it leaves in. What a
//! periodic face's loops leave open (whether a face round a sphere holds the pole) is settled by
//! the face's area in (u, v), which must be positive and no more than the whole surface's.
//!
//! The integral round a loop reads H on those inverted points, and takes the path's rate from
//! the curve's direction resolved along the surface's two rates S_u and S_v. The two are the same
//! path only where the surface lets a direction be resolved. Along a fold, where the rates run
//! together (an envelope's sheets, where a swept body's faces are trimmed), they are not, and
//! the integral is taken along the inverted points alone, by chords; by a corner where one rate
//! dies away, or an edge of the surface's domain the curve stands outside, the rate's integral
//! is mended by how far the two paths part (face.rs, `adaptive`). A point of such a fold that
//! Newton's method cannot settle on is found by damped steps (surface.rs, `damped`). A loop
//! whose inverted path breaks between two different points of its surface (an edge laid across
//! a place where the surface meets itself) is said, as an error.
//!
//! A face's loops are taken as ISO 10303-42 directs them: anticlockwise seen from where the face's
//! normal points, the face's normal its surface's turned by `same_sense`. Where a face's normal is
//! against its surface's, the answer also has `by_surface`: the solid as it would be with the
//! loops directed by the surfaces' normals, as some writers direct them; the harness reads it only
//! to say why a file fails. Where a loop along a seam (an edge run both ways, a turn apart) runs
//! against the standard, so that the face is the rest of its surface, which the seam is not in, the
//! answer also has `by_seam`: the solid with those faces the regions their loops unwrap to.
//!
//! A face whose loops, so taken, bound no region of its surface (they run clockwise about its
//! normal, on a surface they do not close round) is the rest of its surface, which no edge ends:
//! the file holds no solid, and the answer is {"invalid": why}, as for a loop that is not
//! closed. That is told from the loops alone, before anything is measured, and only where it is
//! plain: their area is against the standard by far more than it is in doubt, and every sample
//! of their paths lies on the surface where its (u, v) says. It is said at once on a line of its
//! own, since measuring can outlast the time the harness gives it, and the harness reads what
//! was last said; and it is the answer whatever the measuring then comes to. A face that only
//! its measuring finds to bound nothing may be one whose edges were not followed on its surface
//! (one that folds onto itself): of that the answer is still an error, that it cannot be
//! measured.
//!
//! Supported: planes, cylinders, cones, spheres, tori (degenerate too), B-spline surfaces
//! (rational too), surfaces of revolution and of linear extrusion; lines, circles, ellipses,
//! B-spline curves (rational too), polylines and trimmed curves; MANIFOLD_SOLID_BREP,
//! BREP_WITH_VOIDS and FACETED_BREP; lengths in any unit, the one the solids' own representation
//! context assigns (model.rs, `units`), given in millimetres. Anything else is
//! said, as an error.
//!
//! A solid an assembly places (placed.rs) is measured once, where it is defined, and counted as
//! often as it is placed: its volume and area are the same wherever it is, its centre of gravity
//! and its inertia are carried there, and the whole's are put together from them (`assembled`).
//!
//! It was first written in Python (harness/mass.py, since removed) and then in Rust step for step,
//! and still gives the Python measurer's answers digit for digit wherever a loop's two paths keep
//! together (above; they part on about one file in a hundred, which it measured no nearer than
//! they parted): it keeps Python's floored remainder, rounding, hypot and printing (py.rs), and
//! sums in the same order. A change that alters an answer's last digits is a change to how every
//! kernel is measured.
//!
//! The faces are measured several at once (`MASS_THREADS`, by default as many as the machine has
//! cores, eight at most) and summed in the file's order, so the answer does not depend on how
//! many.
#![allow(clippy::needless_range_loop)]

mod curve;
mod face;
mod geom;
mod loops;
mod model;
mod placed;
mod py;
mod step;
mod surface;

use curve::Frame;
use face::{Face, Settled, UNBOUNDED};
use geom::*;
use loops::{Loop, face_loops, newell};
use model::Model;
use placed::{Pose, placed};
use py::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use step::Val;
use surface::Surface;

const SOLIDS: [&str; 3] = ["MANIFOLD_SOLID_BREP", "BREP_WITH_VOIDS", "FACETED_BREP"];

/// What `json.dumps` writes.
enum Json {
    Num(f64),
    Int(usize),
    Str(String),
    List(Vec<Json>),
    Obj(Vec<(&'static str, Json)>),
}

impl Json {
    fn dump(&self, out: &mut String) {
        match self {
            Json::Num(x) => out.push_str(&float_json(*x)),
            Json::Int(n) => out.push_str(&n.to_string()),
            Json::Str(s) => out.push_str(&str_json(s)),
            Json::List(v) => {
                out.push('[');
                for (i, x) in v.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    x.dump(out);
                }
                out.push(']');
            }
            Json::Obj(v) => {
                out.push('{');
                for (i, (k, x)) in v.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(&str_json(k));
                    out.push_str(": ");
                    x.dump(out);
                }
                out.push('}');
            }
        }
    }
}

/// The faces of one solid: each face's entity, and its shell's orientation.
type Faces = Vec<(Val, bool)>;

/// The file's solids: the number of each, and its faces.
fn solids_of(m: &Model) -> R<Vec<(u64, Faces)>> {
    let mut all = Vec::new();
    let solids: Vec<u64> = m
        .entities
        .list
        .iter()
        .filter(|e| e.names.iter().any(|n| SOLIDS.contains(&n.as_str())))
        .map(|e| e.id)
        .collect();
    if solids.is_empty() {
        return unsupported("no solid in the file");
    }
    for r in solids {
        let mut out = Vec::new();
        let a = m.args_of(r)?;
        let Some((name, args)) = a.iter().find(|(n, _)| SOLIDS.contains(&n.as_str())) else {
            return Err(Err::Uncaught("StopIteration", String::new()));
        };
        let mut shells = vec![(args.at(1)?.clone(), true)];
        if name == "BREP_WITH_VOIDS" {
            for v in args.at(2)?.items()? {
                shells.push((v.clone(), true));
            }
        }
        for (sh, mut sense) in shells {
            let mut sa = m.one(&sh)?;
            if sa.is("ORIENTED_CLOSED_SHELL") {
                sense = sense == !sa.at(3)?.is("F");
                sa = m.one(sa.at(2)?)?;
            }
            if !(sa.is("CLOSED_SHELL") || sa.is("OPEN_SHELL")) {
                return unsupported(format!("a shell {}", sa.named()));
            }
            for f in sa.at(1)?.items()? {
                out.push((f.clone(), sense));
            }
        }
        all.push((r, out));
    }
    Ok(all)
}

/// The middle and the size of a set of points' box.
fn extent(pts: &[V3]) -> (V3, V3) {
    let (mut lo, mut hi) = (pts[0], pts[0]);
    for p in &pts[1..] {
        for i in 0..3 {
            lo[i] = pymin(lo[i], p[i]);
            hi[i] = pymax(hi[i], p[i]);
        }
    }
    (lo, hi)
}

fn bounding(m: &Model) -> R<(V3, f64)> {
    // every point in space: vertices, centres, control points (not the (u, v) points of curves
    // on surfaces, which have two coordinates)
    let mut pts = Vec::new();
    for e in &m.entities.list {
        // (an entity of no name at all has no first name: Python's IndexError)
        let Some(name) = e.names.first() else {
            return index_error();
        };
        if name == "CARTESIAN_POINT" {
            let r = Val::Ref(e.id);
            if m.one(&r)?.at(1)?.len()? == 3 {
                pts.push(m.point(&r)?);
            }
        }
    }
    if pts.is_empty() {
        return unsupported("no points");
    }
    let (lo, hi) = extent(&pts);
    Ok((mul(add(lo, hi), 0.5), pymax(norm(sub(hi, lo)), 1e-9)))
}

/// The error with the face it is of, as `raise type(e)(f"face #{f}: {e}")` gives it.
fn of_face(e: Err, f: &Val) -> Err {
    match e {
        Err::Unsupported(s) => Err::Unsupported(format!("face #{}: {}", f.str(), s)),
        Err::Invalid(s) => Err::Invalid(format!("face #{}: {}", f.str(), s)),
        e => e,
    }
}

struct Found {
    f: Val,
    s: Arc<Surface>,
    loops: Vec<Loop>,
    same: bool,
    sense: bool,
}

/// A face's surface and its loops laid on it.
fn laid(m: &Model, f: &Val, sense: bool, scale: f64) -> R<Found> {
    let fa = m.one(f)?;
    let (s, same);
    if fa.is("ADVANCED_FACE") || fa.is("FACE_SURFACE") {
        s = m.surface(fa.at(2)?)?;
        same = !fa.at(3)?.is("F");
    } else if fa.is("FACE") {
        // a faceted B-rep's polygon: on the plane its points span
        let bounds = fa.at(1)?;
        let la = m.one(m.one(bounds.at(0)?)?.at(1)?)?;
        let mut pts = Vec::new();
        for p in la.at(1)?.items()? {
            pts.push(m.point(p)?);
        }
        let z = unit(newell(&pts))?;
        if pts.len() < 2 {
            return index_error();
        }
        let x = unit(sub(pts[1], pts[0]))?;
        let x = unit(sub(x, mul(z, dot(x, z))))?;
        s = Arc::new(Surface::plane(Frame {
            o: pts[0],
            x,
            y: cross(z, x),
            z,
        }));
        same = true;
    } else {
        return unsupported(format!("a face {}", fa.named()));
    }
    let loops = face_loops(m, f, &s, scale).map_err(|e| of_face(e, f))?;
    Ok(Found {
        f: f.clone(),
        s,
        loops,
        same,
        sense,
    })
}

/// The centre of gravity and the inertia tensor about it, of unit density, from a solid's
/// volume and its first and second moments about `origin` (harness/stl.py's `about_centroid`).
fn about_centroid(
    volume: f64,
    m1: [f64; 3],
    m2: [[f64; 3]; 3],
    origin: V3,
) -> ([f64; 3], [[f64; 3]; 3]) {
    let g = [m1[0] / volume, m1[1] / volume, m1[2] / volume];
    let mut s2 = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            s2[i][j] = m2[i][j] - volume * g[i] * g[j];
        }
    }
    let tr = s2[0][0] + s2[1][1] + s2[2][2];
    let mut inertia = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            inertia[i][j] = if i == j { tr - s2[i][i] } else { -s2[i][j] };
        }
    }
    (
        [origin[0] + g[0], origin[1] + g[1], origin[2] + g[2]],
        inertia,
    )
}

/// A solid's mass properties, or several's together; or why they are not had.
#[derive(Clone)]
struct Props {
    volume: f64,
    area: f64,
    centroid: [f64; 3],
    inertia: [[f64; 3]; 3],
    solids: usize,
    faces: usize,
}
type Read = Result<Props, String>;

const NO_VOLUME: &str = "the solid has no volume";

/// The mass properties from a solid's summed integrals.
fn props(total: &[f64; NM], failed: Option<&String>, centre: V3, solids: usize, faces: usize) -> Read {
    if let Some(failed) = failed {
        return Err(failed.clone());
    }
    let volume = total[2];
    if volume == 0.0 {
        return Err(NO_VOLUME.into());
    }
    let m2 = [
        [total[6], total[9], total[11]],
        [total[9], total[7], total[10]],
        [total[11], total[10], total[8]],
    ];
    let (centroid, inertia) = about_centroid(volume, [total[3], total[4], total[5]], m2, centre);
    Ok(Props { volume, area: total[1], centroid, inertia, solids, faces })
}

/// The properties of solids placed each where its poses say, from those of each where it is
/// defined: a solid's inertia is turned with it, and taken about the whole's centre of gravity
/// by the parallel axes' theorem.
fn assembled(parts: &[(&Read, &[Pose])]) -> Read {
    let mut put: Vec<Props> = Vec::new();
    for (part, poses) in parts {
        let p = (*part).as_ref().map_err(|why| why.clone())?;
        put.extend(poses.iter().map(|pose| Props {
            centroid: pose.point(p.centroid),
            inertia: pose.tensor(&p.inertia),
            ..p.clone()
        }));
    }
    let volume: f64 = put.iter().map(|p| p.volume).sum();
    if volume == 0.0 {
        return Err(NO_VOLUME.into());
    }
    let weighed = put.iter().fold([0.0; 3], |g, p| add(g, mul(p.centroid, p.volume)));
    let centroid = mul(weighed, 1.0 / volume);
    let mut inertia = [[0.0; 3]; 3];
    for p in &put {
        let d = sub(p.centroid, centroid);
        for i in 0..3 {
            for j in 0..3 {
                let square = if i == j { dot(d, d) } else { 0.0 };
                inertia[i][j] += p.inertia[i][j] + p.volume * (square - d[i] * d[j]);
            }
        }
    }
    Ok(Props {
        volume,
        area: put.iter().map(|p| p.area).sum(),
        centroid,
        inertia,
        solids: put.iter().map(|p| p.solids).sum(),
        faces: put.iter().map(|p| p.faces).sum(),
    })
}

/// The mass properties as the answer gives them, or {"error": why}.
fn told(read: Read) -> Vec<(&'static str, Json)> {
    let list = |v: &[f64; 3]| Json::List(v.iter().map(|x| Json::Num(*x)).collect());
    match read {
        Err(why) => vec![("error", Json::Str(format!("cannot measure: {}", why)))],
        Ok(p) => vec![
            ("volume", Json::Num(p.volume)),
            ("area", Json::Num(p.area)),
            ("centroid", list(&p.centroid)),
            ("inertia", Json::List(p.inertia.iter().map(list).collect())),
            ("solids", Json::Int(p.solids)),
            ("faces", Json::Int(p.faces)),
        ],
    }
}

/// What a solid, or an assembly, comes to: as the standard reads it, and read two other ways
/// where they differ (the module's comment says how); or why it is no solid, and then what is
/// kept of the rest is those other ways, which say why.
struct Answer {
    invalid: Option<String>,
    standard: Read,
    by_surface: Option<Read>,
    by_seam: Option<Read>,
}

impl Answer {
    fn json(self) -> Json {
        let mut out = match self.invalid {
            Some(why) => vec![("invalid", Json::Str(why))],
            None => told(self.standard),
        };
        for (key, read) in [("by_surface", self.by_surface), ("by_seam", self.by_seam)] {
            out.extend(read.map(|read| (key, Json::Obj(told(read)))));
        }
        Json::Obj(out)
    }

    /// Solids each placed where its poses say, put together; none is a solid if one is not.
    fn assembled(parts: &[(Answer, Vec<Pose>)]) -> Answer {
        let all = |read: fn(&Answer) -> Option<&Read>| {
            let differs = parts.iter().any(|(a, _)| read(a).is_some());
            let reads = || parts.iter().map(|(a, p)| (read(a).unwrap_or(&a.standard), p.as_slice()));
            differs.then(|| assembled(&reads().collect::<Vec<_>>()))
        };
        Answer {
            invalid: parts.iter().find_map(|(a, _)| a.invalid.clone()),
            standard: all(|a| Some(&a.standard)).unwrap_or_else(|| Err(NO_VOLUME.into())),
            by_surface: all(|a| a.by_surface.as_ref()),
            by_seam: all(|a| a.by_seam.as_ref()),
        }
    }
}

type Measured = R<(Settled, Option<Settled>, Option<Settled>)>;

/// Each face measured, `threads` at once, in the faces' order. A face after one that could not
/// be measured may be left out (`None`): Python stops at the first.
fn measure_faces(
    jobs: Vec<(Arc<Surface>, Vec<Loop>, bool)>,
    centre: V3,
    scale: f64,
    threads: usize,
) -> Vec<Option<Measured>> {
    let n = jobs.len();
    let threads = threads.clamp(1, n.max(1));
    if threads == 1 {
        let failed = AtomicUsize::new(usize::MAX);
        let mut out = Vec::with_capacity(n);
        for (s, loops, same) in jobs {
            let got = Face::measure(s, loops, same, centre, scale, out.len(), &failed);
            let stop = got.is_err();
            out.push(Some(got));
            if stop {
                break;
            }
        }
        out.resize_with(n, || None);
        return out;
    }
    let jobs: Vec<Mutex<Option<(Arc<Surface>, Vec<Loop>, bool)>>> =
        jobs.into_iter().map(|j| Mutex::new(Some(j))).collect();
    let results: Vec<Mutex<Option<Measured>>> = (0..n).map(|_| Mutex::new(None)).collect();
    let next = AtomicUsize::new(0);
    let failed = AtomicUsize::new(usize::MAX);
    let work = || {
        loop {
            let k = next.fetch_add(1, Ordering::SeqCst);
            if k >= n {
                break;
            }
            if k > failed.load(Ordering::SeqCst) {
                continue;
            }
            let (s, loops, same) = jobs[k].lock().unwrap().take().unwrap();
            let got = Face::measure(s, loops, same, centre, scale, k, &failed);
            if got.is_err() {
                failed.fetch_min(k, Ordering::SeqCst);
            }
            *results[k].lock().unwrap() = Some(got);
        }
    };
    std::thread::scope(|scope| {
        // this thread measures too; the others are given its stack's size (a thread that cannot
        // be started is done without)
        for _ in 1..threads {
            let _ = std::thread::Builder::new()
                .stack_size(8 << 20)
                .spawn_scoped(scope, work);
        }
        work();
    });
    results
        .into_iter()
        .map(|r| r.into_inner().unwrap())
        .collect()
}

/// The mass properties of the solid in a STEP file's text: {volume, area, centroid, inertia
/// (about the centroid), solids, faces}, lengths in millimetres, or {"error": why}, or
/// {"invalid": why} where a face's loops plainly bound no region of its surface
/// (`Face::unbounded`); and, where it differs, `by_surface`. Such a face is told to `unsound`
/// before any face is measured (the module's own comment says why).
fn measure(text: &[u8], threads: usize, unsound: &mut dyn FnMut(&str)) -> R<Json> {
    let m = Model::new(text)?;
    let (solids, faces): (Vec<u64>, Vec<Faces>) = solids_of(&m)?.into_iter().unzip();
    let Some(poses) = placed(&m, &solids)? else {
        // all of them together, as they stand
        let laid = lay(&m, faces.concat(), solids.len())?;
        drop(m);
        return Ok(laid.measure(threads, unsound)?.json());
    };
    let laid = faces.into_iter().map(|f| lay(&m, f, 1)).collect::<R<Vec<_>>>()?;
    drop(m);
    let mut parts = Vec::with_capacity(laid.len());
    let mut unread = None;
    for (l, poses) in laid.into_iter().zip(poses) {
        match l.measure(threads, unsound) {
            Ok(a) => parts.push((a, poses)),
            // (one that is no solid makes the file none, whatever is not read of another)
            Err(e @ (Err::Invalid(_) | Err::Uncaught(..))) => return Err(e),
            Err(e) => {
                unread.get_or_insert(e);
            }
        }
    }
    let whole = Answer::assembled(&parts);
    match (unread, &whole.invalid) {
        (Some(_), Some(why)) => Err(Err::Invalid(why.clone())),
        (Some(e), None) => Err(e),
        (None, _) => Ok(whole.json()),
    }
}

/// Faces laid on their surfaces, to be measured about `centre`, their size `scale`.
struct Laid {
    found: Vec<Found>,
    /// Why the first face that could not be laid could not.
    unread: Option<Err>,
    centre: V3,
    scale: f64,
    nsolids: usize,
    nfaces: usize,
}

fn lay(m: &Model, faces: Faces, nsolids: usize) -> R<Laid> {
    let (mut centre, mut scale) = bounding(m)?;
    // each face's loops on its surface first. Where a face cannot be laid on its surface, the
    // file is not measured, and the first such face is why; but the faces after it are still
    // laid, to be looked at below: one that plainly bounds nothing makes the file no solid,
    // whatever is not read of another. A loop that is not closed makes it none at once
    let mut found: Vec<Found> = Vec::with_capacity(faces.len());
    let mut unread: Option<Err> = None;
    for (f, sense) in &faces {
        match laid(m, f, *sense, scale) {
            Ok(fd) => found.push(fd),
            Err(e @ Err::Invalid(_)) => return Err(e),
            Err(e @ Err::Uncaught(..)) if unread.is_none() => return Err(e),
            Err(e) => {
                unread.get_or_insert(e);
            }
        }
    }
    // the measures about the middle of the solid's own edges, their tolerances by its size: the
    // file's other points (a sphere's centre, a placement's origin) may lie far off a small solid
    // whose measures are the small differences of its faces'
    let mut edge = Vec::new();
    for fd in &found {
        for (ps, _) in &fd.loops {
            for p in ps.iter().filter(|p| p.line.is_none()) {
                let c = p.c.as_ref().unwrap();
                for (t, _) in p.rf.iter().step_by(4) {
                    edge.push(c.point(*t)?);
                }
            }
        }
    }
    if !edge.is_empty() && found.iter().all(|fd| !fd.loops.is_empty()) {
        let (lo, hi) = extent(&edge);
        if norm(sub(hi, lo)) > 0.0 {
            (centre, scale) = (mul(add(lo, hi), 0.5), norm(sub(hi, lo)));
        }
    }
    let nfaces = faces.len();
    Ok(Laid { found, unread, centre, scale, nsolids, nfaces })
}

impl Laid {
    fn measure(self, threads: usize, unsound: &mut dyn FnMut(&str)) -> R<Answer> {
        // whether every face's loops bound a region of its surface, from the loops alone: the
        // first that plainly do not (a face this cannot tell of, or cannot read, is left to be
        // measured)
        let plain = self
            .found
            .iter()
            .find(|fd| Face::unbounded(&fd.s, &fd.loops, fd.same, self.scale).unwrap_or(false))
            .map(|fd| format!("face #{}: {}", fd.f.str(), UNBOUNDED));
        if let Some(why) = &plain {
            unsound(why);
        }
        let rest = match self.unread {
            Some(e) => Err(e),
            None => integrate(self.found, self.centre, self.scale, threads, self.nsolids, self.nfaces),
        };
        match (plain, rest) {
            // no solid, whatever measuring it came to
            (invalid, Ok(rest)) => Ok(Answer { invalid, ..rest }),
            // nor is it one where another face could not be read or measured
            (Some(why), Err(Err::Unsupported(_) | Err::Py(..))) => Err(Err::Invalid(why)),
            (_, Err(e)) => Err(e),
        }
    }
}

/// The faces measured and summed: the solid's mass properties as the standard reads it, or
/// {"error": why} (a face whose loops only measuring finds to bound nothing: it may not have
/// followed them on a surface that folds onto itself, so that is not said to be no solid); and
/// `by_surface` and `by_seam`, where they differ.
fn integrate(
    found: Vec<Found>,
    centre: V3,
    scale: f64,
    threads: usize,
    nsolids: usize,
    nfaces: usize,
) -> R<Answer> {
    // the solid as the standard reads it, and as a writer who directs a face's loops by its
    // surface's normal would mean it (where any face's normal is against its surface's)
    let against = found.iter().any(|fd| !fd.same);
    let mut names = Vec::with_capacity(found.len());
    let mut jobs = Vec::with_capacity(found.len());
    for fd in found {
        names.push((fd.f, fd.sense));
        jobs.push((fd.s, fd.loops, fd.same));
    }
    let measured = measure_faces(jobs, centre, scale, threads);
    let mut totals = [[0.0; NM]; 3];
    let mut failed: [Option<String>; 3] = [None, None, None];
    let mut by_seam = false;
    for ((f, sense), got) in names.iter().zip(measured) {
        let (standard, other, seamed) = match got {
            Some(Ok(parts)) => parts,
            Some(Err(e)) => return Err(of_face(e, f)),
            None => unreachable!("a face left unmeasured before any failed"),
        };
        let sign = if *sense { 1.0 } else { -1.0 };
        let other = other.unwrap_or_else(|| standard.clone());
        by_seam |= seamed.is_some();
        let seamed = seamed.unwrap_or_else(|| standard.clone());
        for (key, part) in [standard, other, seamed].into_iter().enumerate() {
            let part = match part {
                Ok(part) => part,
                Err(why) => {
                    if failed[key].is_none() {
                        failed[key] = Some(format!("face #{}: {}", f.str(), why));
                    }
                    continue;
                }
            };
            let total = &mut totals[key];
            total[1] += part[1];
            for i in 2..NM {
                total[i] += sign * part[i];
            }
        }
    }
    let read = |k: usize| props(&totals[k], failed[k].as_ref(), centre, nsolids, nfaces);
    Ok(Answer {
        invalid: None,
        standard: read(0),
        by_surface: against.then(|| read(1)),
        by_seam: by_seam.then(|| read(2)),
    })
}

/// The file as Python reads its text: every line's end a `\n`.
fn newlines(data: Vec<u8>) -> Vec<u8> {
    if !data.contains(&b'\r') {
        return data;
    }
    let mut out = Vec::with_capacity(data.len());
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\r' {
            out.push(b'\n');
            if data.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
        } else {
            out.push(data[i]);
        }
        i += 1;
    }
    out
}

/// Python's last word, where it would end with a traceback: no answer, and failure.
fn uncaught(kind: &str, why: &str) -> ! {
    eprintln!("Traceback (most recent call last):");
    if why.is_empty() {
        eprintln!("{}", kind);
    } else {
        eprintln!("{}: {}", kind, why);
    }
    std::process::exit(1);
}

/// `measure` of the STEP file at `path`, or {"invalid": why} where the file holds no solid
/// (whoever reads it), or {"error": why} where the measurer cannot measure it.
fn read(path: &str, threads: usize) -> Json {
    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            let (kind, errno, what) = match e.kind() {
                std::io::ErrorKind::NotFound => {
                    ("FileNotFoundError", 2, "No such file or directory")
                }
                std::io::ErrorKind::PermissionDenied => {
                    ("PermissionError", 13, "Permission denied")
                }
                std::io::ErrorKind::IsADirectory => ("IsADirectoryError", 21, "Is a directory"),
                _ => uncaught("OSError", &format!("{}: {}", e, str_repr(path))),
            };
            uncaught(
                kind,
                &format!("[Errno {}] {}: {}", errno, what, str_repr(path)),
            );
        }
    };
    // (a file found to be no solid is said to be at once, before its answer: see the module)
    match measure(&newlines(data), threads, &mut |why| {
        say(&invalid(why.into()))
    }) {
        Ok(j) => j,
        Err(Err::Invalid(why)) => invalid(why),
        Err(Err::Unsupported(why)) => Json::Obj(vec![(
            "error",
            Json::Str(format!("cannot measure: {}", why)),
        )]),
        Err(Err::Py(kind, why)) => {
            Json::Obj(vec![("error", Json::Str(format!("{}: {}", kind, why)))])
        }
        Err(Err::Uncaught(kind, why)) => uncaught(kind, &why),
    }
}

/// {"invalid": why}: the file holds no solid.
fn invalid(why: String) -> Json {
    Json::Obj(vec![("invalid", Json::Str(why))])
}

/// A line of the answer, written out at once.
fn say(answer: &Json) {
    use std::io::Write;
    let mut out = String::new();
    answer.dump(&mut out);
    println!("{}", out);
    let _ = std::io::stdout().flush();
}

fn main() {
    let threads = match std::env::var("MASS_THREADS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
    {
        Some(n) => n.max(1),
        None => std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
            .min(8),
    };
    for p in std::env::args().skip(1) {
        say(&read(&p, threads));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unit cube's corners, and its faces by their corners, each anticlockwise from outside.
    const CORNERS: [V3; 8] = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
        [0.0, 1.0, 1.0],
    ];
    const SIDES: [[usize; 4]; 6] = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
    ];

    /// `measure`'s answer of a file's text, as it is printed, and what it said beforehand.
    fn answer(text: &str, threads: usize) -> (String, Vec<String>) {
        let (mut said, mut out) = (Vec::new(), String::new());
        let unsound = &mut |why: &str| said.push(why.to_string());
        let got = measure(text.as_bytes(), threads, unsound);
        got.ok().unwrap().dump(&mut out);
        (out, said)
    }

    /// The number after `key` in an answer.
    fn number(out: &str, key: &str) -> f64 {
        let at = out.find(key).unwrap() + key.len();
        let end = out[at..].find([',', '}']).unwrap();
        out[at..at + end].trim().parse().unwrap()
    }

    /// A unit cube as a faceted B-rep, in metres: a thousand millimetres a side.
    #[test]
    fn a_faceted_cube() {
        let mut s = String::from("ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n");
        s += "#1=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.));\n";
        for (i, p) in CORNERS.iter().enumerate() {
            s += &format!(
                "#{}=CARTESIAN_POINT('',({:?},{:?},{:?}));\n",
                10 + i,
                p[0],
                p[1],
                p[2]
            );
        }
        for (i, f) in SIDES.iter().enumerate() {
            s += &format!(
                "#{}=POLY_LOOP('',(#{},#{},#{},#{}));\n",
                20 + i,
                10 + f[0],
                10 + f[1],
                10 + f[2],
                10 + f[3]
            );
            s += &format!("#{}=FACE_OUTER_BOUND('',#{},.T.);\n", 30 + i, 20 + i);
            s += &format!("#{}=FACE('',(#{}));\n", 40 + i, 30 + i);
        }
        s += "#50=CLOSED_SHELL('',(#40,#41,#42,#43,#44,#45));\n#51=FACETED_BREP('',#50);\nENDSEC;\nEND-ISO-10303-21;\n";
        for threads in [1, 3] {
            let (out, _) = answer(&s, threads);
            let (volume, area) = (number(&out, "\"volume\": "), number(&out, "\"area\": "));
            assert!((volume / 1e9 - 1.0).abs() < 1e-12, "{}", out);
            assert!((area / 6e6 - 1.0).abs() < 1e-12, "{}", out);
            assert!(
                out.contains("\"centroid\": [500.0, 500.0, 500.0]"),
                "{}",
                out
            );
            assert!(out.ends_with("\"solids\": 1, \"faces\": 6}"), "{}", out);
        }
    }

    /// A unit cube as a faceted B-rep in its representation's context, which measures in inches,
    /// in a file that also defines a millimetre (the inch's conversion) and a metre (another
    /// representation's), after it: the cube is 25.4 millimetres a side, whatever the file
    /// defines last (NIST's CTC files, an inch part with a millimetre in it, or a millimetre part
    /// with an inch for its annotation).
    #[test]
    fn a_cube_in_its_own_contexts_units() {
        let mut s = String::from("ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n");
        s += "#1=(CONVERSION_BASED_UNIT('INCH',#2) LENGTH_UNIT() NAMED_UNIT(*));\n";
        s += "#2=LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(25.4),#3);\n";
        s += "#3=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.));\n";
        s += "#4=(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.));\n";
        s += "#5=(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#1,#4)) \
              REPRESENTATION_CONTEXT('',''));\n";
        for (i, p) in CORNERS.iter().enumerate() {
            s += &format!(
                "#{}=CARTESIAN_POINT('',({:?},{:?},{:?}));\n",
                10 + i,
                p[0],
                p[1],
                p[2]
            );
        }
        for (i, f) in SIDES.iter().enumerate() {
            s += &format!(
                "#{}=POLY_LOOP('',(#{},#{},#{},#{}));\n",
                20 + i,
                10 + f[0],
                10 + f[1],
                10 + f[2],
                10 + f[3]
            );
            s += &format!("#{}=FACE_OUTER_BOUND('',#{},.T.);\n", 30 + i, 20 + i);
            s += &format!("#{}=FACE('',(#{}));\n", 40 + i, 30 + i);
        }
        s += "#50=CLOSED_SHELL('',(#40,#41,#42,#43,#44,#45));\n#51=FACETED_BREP('',#50);\n";
        s += "#52=FACETED_BREP_SHAPE_REPRESENTATION('',(#51),#5);\n";
        s += "#60=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.));\n";
        s += "#61=(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#60,#4)) \
              REPRESENTATION_CONTEXT('',''));\n";
        s += "#62=REPRESENTATION('',(#10),#61);\nENDSEC;\nEND-ISO-10303-21;\n";
        let (out, _) = answer(&s, 1);
        let (volume, area) = (number(&out, "\"volume\": "), number(&out, "\"area\": "));
        assert!((volume / 25.4f64.powi(3) - 1.0).abs() < 1e-12, "{}", out);
        assert!(
            (area / (6.0 * 25.4f64.powi(2)) - 1.0).abs() < 1e-12,
            "{}",
            out
        );
    }

    /// A unit cube of advanced faces, each a plane bounded by four lines; with `wound` false, its
    /// bottom's loop runs the other way round (clockwise about the face's normal).
    fn a_cube(wound: bool) -> String {
        let (pts, faces) = (CORNERS, SIDES);
        let mut s = String::from("ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n");
        s += "#1=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.));\n";
        let triple = |v: V3| format!("({:?},{:?},{:?})", v[0], v[1], v[2]);
        for (i, p) in pts.iter().enumerate() {
            s += &format!("#{}=CARTESIAN_POINT('',{});\n", 10 + i, triple(*p));
            s += &format!("#{}=VERTEX_POINT('',#{});\n", 20 + i, 10 + i);
        }
        // an edge from the lower of its two vertices to the higher, once
        let mut edges: Vec<(usize, usize)> = Vec::new();
        let mut n = 100;
        let mut shell = Vec::new();
        for f in faces {
            let corners: Vec<V3> = f.iter().map(|&i| pts[i]).collect();
            let z = unit(newell(&corners)).ok().unwrap();
            let x = unit(sub(corners[1], corners[0])).ok().unwrap();
            let mut f = f;
            if !wound && shell.is_empty() {
                f.reverse();
            }
            let mut oriented = Vec::new();
            for k in 0..4 {
                let (a, b) = (f[k], f[(k + 1) % 4]);
                let (lo, hi) = (a.min(b), a.max(b));
                let e = match edges.iter().position(|e| *e == (lo, hi)) {
                    Some(e) => e,
                    None => {
                        let d = sub(pts[hi], pts[lo]);
                        s += &format!("#{}=DIRECTION('',{});\n", n, triple(d));
                        s += &format!("#{}=VECTOR('',#{},1.);\n", n + 1, n);
                        s += &format!("#{}=LINE('',#{},#{});\n", n + 2, 10 + lo, n + 1);
                        s += &format!(
                            "#{}=EDGE_CURVE('',#{},#{},#{},.T.);\n",
                            500 + edges.len(),
                            20 + lo,
                            20 + hi,
                            n + 2
                        );
                        n += 3;
                        edges.push((lo, hi));
                        edges.len() - 1
                    }
                };
                let sense = if a == lo { 'T' } else { 'F' };
                s += &format!("#{}=ORIENTED_EDGE('',*,*,#{},.{}.);\n", n, 500 + e, sense);
                oriented.push(format!("#{}", n));
                n += 1;
            }
            s += &format!("#{}=DIRECTION('',{});\n", n, triple(z));
            s += &format!("#{}=DIRECTION('',{});\n", n + 1, triple(x));
            s += &format!(
                "#{}=AXIS2_PLACEMENT_3D('',#{},#{},#{});\n",
                n + 2,
                10 + f[0],
                n,
                n + 1
            );
            s += &format!("#{}=PLANE('',#{});\n", n + 3, n + 2);
            s += &format!("#{}=EDGE_LOOP('',({}));\n", n + 4, oriented.join(","));
            s += &format!("#{}=FACE_OUTER_BOUND('',#{},.T.);\n", n + 5, n + 4);
            s += &format!(
                "#{}=ADVANCED_FACE('',(#{}),#{},.T.);\n",
                n + 6,
                n + 5,
                n + 3
            );
            shell.push(format!("#{}", n + 6));
            n += 7;
        }
        s += &format!("#900=CLOSED_SHELL('',({}));\n", shell.join(","));
        s + "#901=MANIFOLD_SOLID_BREP('',#900);\nENDSEC;\nEND-ISO-10303-21;\n"
    }

    const CONTEXT: &str = "(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#1)) \
                           REPRESENTATION_CONTEXT('',''))";

    /// `a_cube`, a part's shape (#1010, its frame #1003), in a file of more records.
    fn a_part(more: &str) -> String {
        let part = format!(
            "#1000=CARTESIAN_POINT('',(0.,0.,0.));\n#1001=DIRECTION('',(0.,0.,1.));\n\
             #1002=DIRECTION('',(1.,0.,0.));\n#1003=AXIS2_PLACEMENT_3D('',#1000,#1001,#1002);\n\
             #1004={CONTEXT};\n#1010=ADVANCED_BREP_SHAPE_REPRESENTATION('',(#1003,#901),#1004);\n"
        );
        a_cube(true).replace("ENDSEC;\nEND-ISO", &(part + more + "ENDSEC;\nEND-ISO"))
    }

    /// A frame at a point, numbered `n`, its x along y and its z along x.
    fn a_frame(n: usize, at: V3) -> String {
        format!(
            "#{n}=AXIS2_PLACEMENT_3D('',#{},#{},#{});\n#{}=CARTESIAN_POINT('',({:?},{:?},{:?}));\n\
             #{}=DIRECTION('',(1.,0.,0.));\n#{}=DIRECTION('',(0.,1.,0.));\n",
            n + 1, n + 2, n + 3, n + 1, at[0], at[1], at[2], n + 2, n + 3
        )
    }

    /// An occurrence of the product #`part`, whose shape is #`shape`, in that of #2000, whose
    /// shape is #2010, at the frame #`at`; the relationship names the two shapes in either order.
    fn an_occurrence(n: usize, (part, shape): (usize, usize), at: usize, swapped: bool) -> String {
        let (mut shapes, mut frames) = ((shape, 2010), (1003, at));
        if swapped {
            (shapes, frames) = ((shapes.1, shapes.0), (frames.1, frames.0));
        }
        format!(
            "#{n}=CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#{},#{});\n\
             #{}=(REPRESENTATION_RELATIONSHIP('','',#{},#{}) \
             REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{}) SHAPE_REPRESENTATION_RELATIONSHIP());\n\
             #{}=ITEM_DEFINED_TRANSFORMATION('','',#{},#{});\n\
             #{}=PRODUCT_DEFINITION_SHAPE('','',#{});\n\
             #{}=NEXT_ASSEMBLY_USAGE_OCCURRENCE('','','',#2000,#{part},$);\n",
            n + 1, n + 3, n + 1, shapes.0, shapes.1, n + 2, n + 2, frames.0, frames.1, n + 3, n + 4, n + 4
        )
    }

    /// The products of a part (#1020) and of what it is placed in (#2000), and their shapes.
    const PRODUCTS: &str = "#1020=PRODUCT_DEFINITION('','',$,$);\n\
        #1021=PRODUCT_DEFINITION_SHAPE('','',#1020);\n\
        #1022=SHAPE_DEFINITION_REPRESENTATION(#1021,#1010);\n\
        #2000=PRODUCT_DEFINITION('','',$,$);\n\
        #2001=PRODUCT_DEFINITION_SHAPE('','',#2000);\n\
        #2002=SHAPE_DEFINITION_REPRESENTATION(#2001,#2010);\n\
        #2010=SHAPE_REPRESENTATION('',(#1003,#2020,#2030),#1004);\n";

    /// The answer is that of `n` unit cubes, centred at `at`, whose moments about it are `about`.
    fn cubes(text: &str, n: usize, at: V3, about: V3) {
        let (out, said) = answer(text, 1);
        assert!(said.is_empty(), "{:?}", said);
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-12, "{} and not {}: {}", a, b, out);
        near(number(&out, "\"volume\": "), n as f64);
        near(number(&out, "\"area\": "), 6.0 * n as f64);
        let list = |key: &str| -> Vec<f64> {
            let rest = &out[out.find(key).unwrap() + key.len()..];
            let digits = rest.split(['[', ']', ',', ' ']).filter(|s| !s.is_empty());
            digits.map_while(|s| s.parse().ok()).collect()
        };
        let (centroid, inertia) = (list("\"centroid\": "), list("\"inertia\": "));
        (0..3).for_each(|k| near(centroid[k], at[k]));
        (0..3).for_each(|k| near(inertia[4 * k], about[k]));
        assert!(out.ends_with(&format!("\"solids\": {}, \"faces\": {}}}", n, 6 * n)), "{}", out);
    }

    /// A leaf between a line and a parabola, y from 0 to x (1 - x), with a place 1 over its middle
    /// joined to it: a third of its height times the leaf's sixth. The leaf is one B-spline from tip
    /// to tip, and the curve of its straight edge is 5e-10 to a side of it, as a writer's may be:
    /// within that of a tip the leaf is narrower, and a point of the curve lies at any place across
    /// it. Its faces' bounds are written both ways round.
    #[test]
    fn a_leaf_whose_edge_is_a_hair_off_at_its_tips() {
        for turned in [false, true] {
            let face = |n: usize, surface: usize, same: &str, edges: [(usize, bool); 3]| -> String {
                let mut edges: Vec<_> = edges.into_iter().filter(|e| e.0 != 0).collect();
                if turned {
                    edges.reverse();
                }
                let mut s = String::new();
                for (i, (e, fwd)) in edges.iter().enumerate() {
                    let way = if *fwd != turned { "T" } else { "F" };
                    s += &format!("#{}=ORIENTED_EDGE('',*,*,#{e},.{way}.);\n", n + i);
                }
                let list: Vec<String> = (0..edges.len()).map(|i| format!("#{}", n + i)).collect();
                let bound = if turned { "F" } else { "T" };
                s + &format!(
                    "#{}=EDGE_LOOP('',({}));\n#{}=FACE_OUTER_BOUND('',#{},.{bound}.);\n\
                     #{}=ADVANCED_FACE('',(#{}),#{surface},.{same}.);\n",
                    n + 5,
                    list.join(","),
                    n + 6,
                    n + 5,
                    n + 7,
                    n + 6
                )
            };
            let text = String::from("ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n")
                + "#1=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.));\n\
                   #10=CARTESIAN_POINT('',(0.,0.,0.));\n#11=CARTESIAN_POINT('',(1.,0.,0.));\n\
                   #12=CARTESIAN_POINT('',(0.5,0.,1.));\n#13=CARTESIAN_POINT('',(0.5,0.,0.));\n\
                   #14=CARTESIAN_POINT('',(0.5,0.5,0.));\n#15=CARTESIAN_POINT('',(0.,5.E-10,0.));\n\
                   #16=CARTESIAN_POINT('',(1.,5.E-10,0.));\n\
                   #20=VERTEX_POINT('',#10);\n#21=VERTEX_POINT('',#11);\n#22=VERTEX_POINT('',#12);\n\
                   #30=B_SPLINE_CURVE_WITH_KNOTS('',1,(#15,#16),.UNSPECIFIED.,.F.,.F.,(2,2),(0.,1.),.UNSPECIFIED.);\n\
                   #31=B_SPLINE_CURVE_WITH_KNOTS('',2,(#10,#14,#11),.UNSPECIFIED.,.F.,.F.,(3,3),(0.,1.),.UNSPECIFIED.);\n\
                   #32=B_SPLINE_CURVE_WITH_KNOTS('',1,(#10,#12),.UNSPECIFIED.,.F.,.F.,(2,2),(0.,1.),.UNSPECIFIED.);\n\
                   #33=B_SPLINE_CURVE_WITH_KNOTS('',1,(#11,#12),.UNSPECIFIED.,.F.,.F.,(2,2),(0.,1.),.UNSPECIFIED.);\n\
                   #40=EDGE_CURVE('',#20,#21,#30,.T.);\n#41=EDGE_CURVE('',#20,#21,#31,.T.);\n\
                   #42=EDGE_CURVE('',#20,#22,#32,.T.);\n#43=EDGE_CURVE('',#21,#22,#33,.T.);\n\
                   #50=B_SPLINE_SURFACE_WITH_KNOTS('',2,1,((#10,#10),(#13,#14),(#11,#11)),.UNSPECIFIED.,\
                   .F.,.F.,.F.,(3,3),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.);\n\
                   #51=DIRECTION('',(0.,-1.,0.));\n#52=DIRECTION('',(1.,0.,0.));\n\
                   #53=AXIS2_PLACEMENT_3D('',#10,#51,#52);\n#54=PLANE('',#53);\n\
                   #55=B_SPLINE_SURFACE_WITH_KNOTS('',2,1,((#10,#12),(#14,#12),(#11,#12)),.UNSPECIFIED.,\
                   .F.,.F.,.F.,(3,3),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.);\n"
                + &face(60, 50, "F", [(41, true), (40, false), (0, false)])
                + &face(70, 54, "T", [(40, true), (43, true), (42, false)])
                + &face(80, 55, "F", [(41, false), (42, true), (43, false)])
                + "#90=CLOSED_SHELL('',(#67,#77,#87));\n#91=MANIFOLD_SOLID_BREP('',#90);\n\
                   ENDSEC;\nEND-ISO-10303-21;\n";
            let (out, said) = answer(&text, 1);
            assert!(said.is_empty(), "{:?}", said);
            assert!((number(&out, "\"volume\": ") - 1.0 / 18.0).abs() < 1e-8, "{}", out);
        }
    }

    /// A part defined once and placed twice is two solids, each where it is placed, whichever way
    /// round the relationship names the part and the assembly. (The frame turns the part's x to
    /// y, its y to z and its z to x, so that its centre stays half way along each.)
    #[test]
    fn a_part_placed_twice() {
        let frames = a_frame(2020, [0.0; 3]) + &a_frame(2030, [0.0, 0.0, 4.0]);
        for swapped in [false, true] {
            let part = (1020, 1010);
            let uses = an_occurrence(3000, part, 2020, swapped) + &an_occurrence(3010, part, 2030, swapped);
            let text = a_part(&(frames.clone() + PRODUCTS + &uses));
            cubes(&text, 2, [0.5, 0.5, 2.5], [1.0 / 3.0 + 8.0, 1.0 / 3.0 + 8.0, 1.0 / 3.0]);
        }
    }

    /// An assembly of two of a part, itself placed three times in another: six of the part. The
    /// middle assembly's shape is said to be one with another representation, which is placed.
    #[test]
    fn an_assembly_placed_in_another() {
        let part = (1020, 1010);
        let mut more = a_frame(2020, [0.0; 3]) + &a_frame(2030, [0.0, 0.0, 4.0]) + PRODUCTS;
        more += &(an_occurrence(3000, part, 2020, false) + &an_occurrence(3010, part, 2030, false));
        more += "#4010=SHAPE_REPRESENTATION('',(#1003),#1004);\n\
                 #4011=SHAPE_REPRESENTATION_RELATIONSHIP('','',#4010,#2010);\n\
                 #5010=SHAPE_REPRESENTATION('',(#1003),#1004);\n";
        for (k, x) in [(0, -10.0), (1, 0.0), (2, 10.0)] {
            // (moved along x alone: the frame from which it is moved is turned as the other is)
            more += &a_frame(6000 + 20 * k, [x, 0.0, 0.0]);
            more += &a_frame(6010 + 20 * k, [0.0; 3]);
            let use_ = an_occurrence(7000 + 10 * k, (2000, 4010), 6000 + 20 * k, false);
            more += &use_.replace("#2010)", "#5010)").replace("#1003,", &format!("#{},", 6010 + 20 * k));
        }
        let (across, along) = (6.0 * (1.0 / 6.0 + 4.0), 4.0 * 100.0);
        cubes(&a_part(&more), 6, [0.5, 0.5, 2.5], [across, across + along, 1.0 + along]);
    }

    /// A part placed by a mapped item of the assembly's shape, and one placed once only: it is
    /// where it is placed, and not where it is defined.
    #[test]
    fn a_part_placed_as_a_mapped_item() {
        let more = a_frame(2020, [7.0, 0.0, 0.0])
            + "#2000=REPRESENTATION_MAP(#1003,#1010);\n#2001=MAPPED_ITEM('',#2000,#2020);\n\
               #2010=SHAPE_REPRESENTATION('',(#1003,#2001),#1004);\n";
        cubes(&a_part(&more), 1, [7.5, 0.5, 0.5], [1.0 / 6.0; 3]);
    }

    /// What is not followed is said, and not measured as if it were not there: shapes placed in
    /// one another, and an assembly in another unit than its part.
    #[test]
    fn placements_that_are_not_followed() {
        let why = |text: String| match measure(text.as_bytes(), 1, &mut |_| ()) {
            Err(Err::Unsupported(why)) => why,
            _ => panic!("it is measured"),
        };
        let map = |k: usize, shape: usize| {
            format!("#{}=REPRESENTATION_MAP(#1003,#{shape});\n#{}=MAPPED_ITEM('',#{},#1003);\n", k, k + 1, k)
        };
        let round = map(2000, 1010) + &map(2100, 2010) + &map(2200, 2110)
            + "#2010=SHAPE_REPRESENTATION('',(#2001,#2201),#1004);\n\
               #2110=SHAPE_REPRESENTATION('',(#2101),#1004);\n";
        assert_eq!(why(a_part(&round)), "a part placed within itself");
        let metre = "#2300=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.));\n#2301=".to_string()
            + &CONTEXT.replace("#1)", "#2300)")
            + ";\n#2010=SHAPE_REPRESENTATION('',(#2001),#2301);\n";
        assert_eq!(why(a_part(&(map(2000, 1010) + &metre))), "an assembly in more than one unit of length");
    }

    /// A cube is measured, and nothing is said of it before; with one face's loop wound the
    /// other way (as some writers wind them, and many readers put right in silence), the face is
    /// the rest of its plane, the file holds no solid, and that is said before any face is
    /// measured: the harness reads it even if the measure never ends.
    #[test]
    fn a_loop_wound_against_its_face_is_no_solid() {
        let (out, said) = answer(&a_cube(true), 1);
        assert!(said.is_empty(), "{:?}", said);
        assert!(
            (number(&out, "\"volume\": ") - 1.0).abs() < 1e-12,
            "{}",
            out
        );
        assert!((number(&out, "\"area\": ") - 6.0).abs() < 1e-12, "{}", out);
        for threads in [1, 3] {
            let (out, said) = answer(&a_cube(false), threads);
            let why = format!("face #122: {}", UNBOUNDED);
            assert_eq!(said, [why.clone()]);
            assert_eq!(out, format!("{{\"invalid\": \"{}\"}}", why));
        }
    }

    /// A quarter of a torus's tube, capped, its loop along the seam run against the standard (as
    /// Open CASCADE writes some): read by the standard the face is the other three quarters, and
    /// `by_seam` holds the quarter.
    #[test]
    fn a_seam_loop_run_backwards() {
        let s = format!(
            "ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n{}\nENDSEC;\nEND-ISO-10303-21;\n",
            [
                "#1=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.));",
                "#2=CARTESIAN_POINT('',(0.,0.,0.));",
                "#3=DIRECTION('',(0.,0.,1.));",
                "#4=DIRECTION('',(1.,0.,0.));",
                "#5=AXIS2_PLACEMENT_3D('',#2,#3,#4);",
                "#6=TOROIDAL_SURFACE('',#5,10.,3.);",
                "#10=CARTESIAN_POINT('',(10.,0.,3.));",
                "#11=CARTESIAN_POINT('',(0.,10.,3.));",
                "#12=VERTEX_POINT('',#10);",
                "#13=VERTEX_POINT('',#11);",
                "#20=CARTESIAN_POINT('',(0.,0.,3.));",
                "#21=AXIS2_PLACEMENT_3D('',#20,#3,#4);",
                "#22=CIRCLE('',#21,10.);",
                "#23=EDGE_CURVE('',#12,#13,#22,.T.);",
                "#30=CARTESIAN_POINT('',(10.,0.,0.));",
                "#31=DIRECTION('',(0.,1.,0.));",
                "#32=AXIS2_PLACEMENT_3D('',#30,#31,#3);",
                "#33=CIRCLE('',#32,3.);",
                "#34=EDGE_CURVE('',#12,#12,#33,.T.);",
                "#40=CARTESIAN_POINT('',(0.,10.,0.));",
                "#41=DIRECTION('',(-1.,0.,0.));",
                "#42=AXIS2_PLACEMENT_3D('',#40,#41,#3);",
                "#43=CIRCLE('',#42,3.);",
                "#44=EDGE_CURVE('',#13,#13,#43,.T.);",
                "#50=ORIENTED_EDGE('',*,*,#23,.T.);",
                "#51=ORIENTED_EDGE('',*,*,#44,.F.);",
                "#52=ORIENTED_EDGE('',*,*,#23,.F.);",
                "#53=ORIENTED_EDGE('',*,*,#34,.T.);",
                "#54=EDGE_LOOP('',(#50,#51,#52,#53));",
                "#55=FACE_BOUND('',#54,.F.);",
                "#56=ADVANCED_FACE('',(#55),#6,.T.);",
                "#60=AXIS2_PLACEMENT_3D('',#30,#31,#3);",
                "#61=PLANE('',#60);",
                "#62=ORIENTED_EDGE('',*,*,#34,.F.);",
                "#63=EDGE_LOOP('',(#62));",
                "#64=FACE_BOUND('',#63,.T.);",
                "#65=ADVANCED_FACE('',(#64),#61,.F.);",
                "#70=AXIS2_PLACEMENT_3D('',#40,#41,#3);",
                "#71=PLANE('',#70);",
                "#72=ORIENTED_EDGE('',*,*,#44,.T.);",
                "#73=EDGE_LOOP('',(#72));",
                "#74=FACE_BOUND('',#73,.T.);",
                "#75=ADVANCED_FACE('',(#74),#71,.T.);",
                "#80=CLOSED_SHELL('',(#56,#65,#75));",
                "#81=MANIFOLD_SOLID_BREP('',#80);",
            ]
            .join("\n")
        );
        let (out, _) = answer(&s, 1);
        let seamed = &out[out.find("\"by_seam\"").unwrap()..];
        let (volume, area) = (45.0 * PI * PI, 30.0 * PI * PI + 18.0 * PI);
        assert!(
            (number(seamed, "\"volume\": ") / volume - 1.0).abs() < 1e-12,
            "{}",
            out
        );
        assert!(
            (number(seamed, "\"area\": ") / area - 1.0).abs() < 1e-12,
            "{}",
            out
        );
    }

    /// A ball of radius 5 less the cap beyond x + z = 5, as AnvilCAD writes it: the upper
    /// hemisphere's one loop runs round the equator and then the cut's circle, which touches the
    /// equator at (5, 0, 0) and runs through the pole. Its inner integral starts at that pole:
    /// from the other, a whole meridian weighs the noise in the angle's derivative by the pole.
    #[test]
    fn a_cut_through_a_pole_whose_loop_meets_itself() {
        let s = format!(
            "ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n{}\nENDSEC;\nEND-ISO-10303-21;\n",
            [
                "#10=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));",
                "#15=CARTESIAN_POINT('',(0.,0.,0.));",
                "#16=DIRECTION('',(0.,0.,1.));",
                "#17=DIRECTION('',(1.,0.,0.));",
                "#18=AXIS2_PLACEMENT_3D('',#15,#16,#17);",
                "#19=CARTESIAN_POINT('',(5.,0.,0.));",
                "#20=VERTEX_POINT('',#19);",
                "#21=CARTESIAN_POINT('',(0.,0.,0.));",
                "#22=DIRECTION('',(0.,0.,-1.));",
                "#23=DIRECTION('',(1.,0.,0.));",
                "#24=AXIS2_PLACEMENT_3D('',#21,#22,#23);",
                "#25=CIRCLE('',#24,5.);",
                "#26=EDGE_CURVE('',#20,#20,#25,.T.);",
                "#27=CARTESIAN_POINT('',(2.5,0.,2.5));",
                "#28=DIRECTION('',(0.7071067812,0.,0.7071067812));",
                "#29=DIRECTION('',(0.,1.,0.));",
                "#30=AXIS2_PLACEMENT_3D('',#27,#28,#29);",
                "#31=CIRCLE('',#30,3.5355339059);",
                "#32=EDGE_CURVE('',#20,#20,#31,.T.);",
                "#33=CARTESIAN_POINT('',(0.,0.,0.));",
                "#34=DIRECTION('',(0.,0.,-1.));",
                "#35=DIRECTION('',(1.,0.,0.));",
                "#36=AXIS2_PLACEMENT_3D('',#33,#34,#35);",
                "#37=SPHERICAL_SURFACE('',#36,5.);",
                "#38=ORIENTED_EDGE('',*,*,#26,.T.);",
                "#39=EDGE_LOOP('',(#38));",
                "#40=FACE_OUTER_BOUND('',#39,.T.);",
                "#41=ADVANCED_FACE('',(#40),#37,.T.);",
                "#42=CARTESIAN_POINT('',(0.,0.,0.));",
                "#43=DIRECTION('',(0.,0.,1.));",
                "#44=DIRECTION('',(1.,0.,0.));",
                "#45=AXIS2_PLACEMENT_3D('',#42,#43,#44);",
                "#46=SPHERICAL_SURFACE('',#45,5.);",
                "#47=ORIENTED_EDGE('',*,*,#26,.F.);",
                "#48=ORIENTED_EDGE('',*,*,#32,.F.);",
                "#49=EDGE_LOOP('',(#47,#48));",
                "#50=FACE_OUTER_BOUND('',#49,.T.);",
                "#51=ADVANCED_FACE('',(#50),#46,.T.);",
                "#52=CARTESIAN_POINT('',(2.5,0.,2.5));",
                "#53=DIRECTION('',(0.7071067812,0.,0.7071067812));",
                "#54=DIRECTION('',(0.,1.,0.));",
                "#55=AXIS2_PLACEMENT_3D('',#52,#53,#54);",
                "#56=PLANE('',#55);",
                "#57=ORIENTED_EDGE('',*,*,#32,.T.);",
                "#58=EDGE_LOOP('',(#57));",
                "#59=FACE_OUTER_BOUND('',#58,.T.);",
                "#60=ADVANCED_FACE('',(#59),#56,.T.);",
                "#61=CLOSED_SHELL('',(#41,#51,#60));",
                "#62=MANIFOLD_SOLID_BREP('Body1',#61);",
            ]
            .join("\n")
        );
        let (out, _) = answer(&s, 1);
        let (r, h) = (5.0f64, 5.0 * (1.0 - 0.5f64.sqrt()));
        let volume = 4.0 * PI * r.powi(3) / 3.0 - PI * h * h * (3.0 * r - h) / 3.0;
        let area = 4.0 * PI * r * r - 2.0 * PI * r * h + PI * r * r / 2.0;
        assert!(
            (number(&out, "\"volume\": ") / volume - 1.0).abs() < 1e-9,
            "{}",
            out
        );
        assert!(
            (number(&out, "\"area\": ") / area - 1.0).abs() < 1e-9,
            "{}",
            out
        );
    }

    /// A frustum of a cone that is all but a cylinder (semi-angle 1e-8, its apex a thousand
    /// kilometres below a band ten millimetres tall): its band is measured from where it lies,
    /// not from the apex, whence it would be the difference of two columns that long (and off
    /// by some 1e-8).
    #[test]
    fn a_band_of_a_cone_all_but_a_cylinder() {
        let (r1, h, a) = (10.0f64, 10.0f64, 1e-8f64);
        let r2 = r1 + h * a.tan();
        let s = format!(
            "ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n{}\nENDSEC;\nEND-ISO-10303-21;\n",
            [
                "#1=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.));".to_string(),
                "#2=CARTESIAN_POINT('',(0.,0.,0.));".to_string(),
                "#3=DIRECTION('',(0.,0.,1.));".to_string(),
                "#4=DIRECTION('',(1.,0.,0.));".to_string(),
                "#5=AXIS2_PLACEMENT_3D('',#2,#3,#4);".to_string(),
                format!("#6=CONICAL_SURFACE('',#5,{:?},{:?});", r1, a),
                format!("#10=CARTESIAN_POINT('',({:?},0.,0.));", r1),
                "#11=VERTEX_POINT('',#10);".to_string(),
                format!("#12=CIRCLE('',#5,{:?});", r1),
                "#13=EDGE_CURVE('',#11,#11,#12,.T.);".to_string(),
                format!("#20=CARTESIAN_POINT('',(0.,0.,{:?}));", h),
                "#21=AXIS2_PLACEMENT_3D('',#20,#3,#4);".to_string(),
                format!("#22=CARTESIAN_POINT('',({:?},0.,{:?}));", r2, h),
                "#23=VERTEX_POINT('',#22);".to_string(),
                format!("#24=CIRCLE('',#21,{:?});", r2),
                "#25=EDGE_CURVE('',#23,#23,#24,.T.);".to_string(),
                "#30=ORIENTED_EDGE('',*,*,#13,.T.);".to_string(),
                "#31=EDGE_LOOP('',(#30));".to_string(),
                "#32=FACE_BOUND('',#31,.T.);".to_string(),
                "#33=ORIENTED_EDGE('',*,*,#25,.F.);".to_string(),
                "#34=EDGE_LOOP('',(#33));".to_string(),
                "#35=FACE_BOUND('',#34,.T.);".to_string(),
                "#36=ADVANCED_FACE('',(#32,#35),#6,.T.);".to_string(),
                "#40=PLANE('',#5);".to_string(),
                "#41=ORIENTED_EDGE('',*,*,#13,.F.);".to_string(),
                "#42=EDGE_LOOP('',(#41));".to_string(),
                "#43=FACE_OUTER_BOUND('',#42,.T.);".to_string(),
                "#44=ADVANCED_FACE('',(#43),#40,.F.);".to_string(),
                "#50=PLANE('',#21);".to_string(),
                "#51=ORIENTED_EDGE('',*,*,#25,.T.);".to_string(),
                "#52=EDGE_LOOP('',(#51));".to_string(),
                "#53=FACE_OUTER_BOUND('',#52,.T.);".to_string(),
                "#54=ADVANCED_FACE('',(#53),#50,.T.);".to_string(),
                "#60=CLOSED_SHELL('',(#36,#44,#54));".to_string(),
                "#61=MANIFOLD_SOLID_BREP('',#60);".to_string(),
            ]
            .join("\n")
        );
        let (out, said) = answer(&s, 1);
        assert!(said.is_empty(), "{:?}", said);
        let sq = r1 * r1 + r1 * r2 + r2 * r2;
        let volume = PI * h * sq / 3.0;
        let slant = (h * h + (r2 - r1).powi(2)).sqrt();
        let area = PI * (r1 * r1 + r2 * r2) + PI * (r1 + r2) * slant;
        // about the axis, of unit density: π h / 10 · (r2⁵ - r1⁵) / (r2 - r1)
        let izz = PI * h / 10.0 * (0..5).map(|i| r1.powi(i) * r2.powi(4 - i)).sum::<f64>();
        assert!(
            (number(&out, "\"volume\": ") / volume - 1.0).abs() < 1e-12,
            "{}",
            out
        );
        assert!(
            (number(&out, "\"area\": ") / area - 1.0).abs() < 1e-12,
            "{}",
            out
        );
        let inertia = &out[out.find("\"inertia\": ").unwrap()..];
        let zz = inertia[..inertia.find("]]").unwrap()]
            .rsplit(", ")
            .next()
            .unwrap();
        assert!(
            (zz.parse::<f64>().unwrap() / izz - 1.0).abs() < 1e-12,
            "{}",
            out
        );
    }

    /// A quarter of a solid cone, its curved face a sector whose corner is the apex: that face is
    /// measured from the apex, where H cancels the noise in the angle's derivative there, also
    /// where its corner stands off the apex by a little (as a file's uncertainty leaves it).
    fn a_quarter_cone(off: f64) -> String {
        format!(
            "ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n{}\nENDSEC;\nEND-ISO-10303-21;\n",
            [
                "#1=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.));".to_string(),
                "#2=CARTESIAN_POINT('',(0.,0.,10.));".to_string(),
                "#3=DIRECTION('',(0.,0.,1.));".to_string(),
                "#4=DIRECTION('',(1.,0.,0.));".to_string(),
                "#5=AXIS2_PLACEMENT_3D('',#2,#3,#4);".to_string(),
                format!("#6=CONICAL_SURFACE('',#5,10.,{:?});", PI / 4.0),
                format!("#10=CARTESIAN_POINT('',(0.,0.,{:?}));", off),
                "#11=CARTESIAN_POINT('',(10.,0.,10.));".to_string(),
                "#12=CARTESIAN_POINT('',(0.,10.,10.));".to_string(),
                "#13=VERTEX_POINT('',#10);".to_string(),
                "#14=VERTEX_POINT('',#11);".to_string(),
                "#15=VERTEX_POINT('',#12);".to_string(),
                "#16=VERTEX_POINT('',#2);".to_string(),
                format!("#20=DIRECTION('',(10.,0.,{:?}));", 10.0 - off),
                "#21=VECTOR('',#20,1.);".to_string(),
                "#22=LINE('',#10,#21);".to_string(),
                "#23=EDGE_CURVE('',#13,#14,#22,.T.);".to_string(),
                format!("#24=DIRECTION('',(0.,10.,{:?}));", 10.0 - off),
                "#25=VECTOR('',#24,1.);".to_string(),
                "#26=LINE('',#10,#25);".to_string(),
                "#27=EDGE_CURVE('',#13,#15,#26,.T.);".to_string(),
                "#28=CIRCLE('',#5,10.);".to_string(),
                "#29=EDGE_CURVE('',#14,#15,#28,.T.);".to_string(),
                "#30=DIRECTION('',(1.,0.,0.));".to_string(),
                "#31=VECTOR('',#30,1.);".to_string(),
                "#32=LINE('',#2,#31);".to_string(),
                "#33=EDGE_CURVE('',#16,#14,#32,.T.);".to_string(),
                "#34=DIRECTION('',(0.,1.,0.));".to_string(),
                "#35=VECTOR('',#34,1.);".to_string(),
                "#36=LINE('',#2,#35);".to_string(),
                "#37=EDGE_CURVE('',#16,#15,#36,.T.);".to_string(),
                "#38=VECTOR('',#3,1.);".to_string(),
                "#39=LINE('',#10,#38);".to_string(),
                "#40=EDGE_CURVE('',#13,#16,#39,.T.);".to_string(),
                // the cone: apex, round the arc backwards, and down
                "#50=ORIENTED_EDGE('',*,*,#27,.T.);".to_string(),
                "#51=ORIENTED_EDGE('',*,*,#29,.F.);".to_string(),
                "#52=ORIENTED_EDGE('',*,*,#23,.F.);".to_string(),
                "#53=EDGE_LOOP('',(#50,#51,#52));".to_string(),
                "#54=FACE_OUTER_BOUND('',#53,.T.);".to_string(),
                "#55=ADVANCED_FACE('',(#54),#6,.T.);".to_string(),
                // the top
                "#60=PLANE('',#5);".to_string(),
                "#61=ORIENTED_EDGE('',*,*,#33,.T.);".to_string(),
                "#62=ORIENTED_EDGE('',*,*,#29,.T.);".to_string(),
                "#63=ORIENTED_EDGE('',*,*,#37,.F.);".to_string(),
                "#64=EDGE_LOOP('',(#61,#62,#63));".to_string(),
                "#65=FACE_OUTER_BOUND('',#64,.T.);".to_string(),
                "#66=ADVANCED_FACE('',(#65),#60,.T.);".to_string(),
                // y = 0
                "#70=DIRECTION('',(0.,-1.,0.));".to_string(),
                "#71=AXIS2_PLACEMENT_3D('',#2,#70,#4);".to_string(),
                "#72=PLANE('',#71);".to_string(),
                "#73=ORIENTED_EDGE('',*,*,#23,.T.);".to_string(),
                "#74=ORIENTED_EDGE('',*,*,#33,.F.);".to_string(),
                "#75=ORIENTED_EDGE('',*,*,#40,.F.);".to_string(),
                "#76=EDGE_LOOP('',(#73,#74,#75));".to_string(),
                "#77=FACE_OUTER_BOUND('',#76,.T.);".to_string(),
                "#78=ADVANCED_FACE('',(#77),#72,.T.);".to_string(),
                // x = 0
                "#80=DIRECTION('',(-1.,0.,0.));".to_string(),
                "#81=AXIS2_PLACEMENT_3D('',#2,#80,#34);".to_string(),
                "#82=PLANE('',#81);".to_string(),
                "#83=ORIENTED_EDGE('',*,*,#40,.T.);".to_string(),
                "#84=ORIENTED_EDGE('',*,*,#37,.T.);".to_string(),
                "#85=ORIENTED_EDGE('',*,*,#27,.F.);".to_string(),
                "#86=EDGE_LOOP('',(#83,#84,#85));".to_string(),
                "#87=FACE_OUTER_BOUND('',#86,.T.);".to_string(),
                "#88=ADVANCED_FACE('',(#87),#82,.T.);".to_string(),
                "#90=CLOSED_SHELL('',(#55,#66,#78,#88));".to_string(),
                "#91=MANIFOLD_SOLID_BREP('',#90);".to_string(),
            ]
            .join("\n")
        )
    }

    #[test]
    fn a_sector_of_a_cone_from_its_apex() {
        let volume = PI * 1000.0 / 12.0;
        let area = PI * 100.0 * 2f64.sqrt() / 4.0 + PI * 100.0 / 4.0 + 100.0;
        for (off, tol) in [(0.0, 1e-9), (1e-5, 1e-5)] {
            let (out, said) = answer(&a_quarter_cone(off), 1);
            assert!(said.is_empty(), "{:?}", said);
            assert!(
                (number(&out, "\"volume\": ") / volume - 1.0).abs() < tol,
                "{}: {}",
                off,
                out
            );
            assert!(
                (number(&out, "\"area\": ") / area - 1.0).abs() < tol,
                "{}: {}",
                off,
                out
            );
        }
    }

    /// The spherical sector of radius 5 and cos α = 4/5, its rim chamfered 2 down the cone at all
    /// but the angle that reaches the pole (chamfer/sector-rim-distance-angle's probe "angle at
    /// high − 1e-06"), as two kernels write it. Above the chamfer a cap of the ball is left, 4.8e-6
    /// across. cad-kernel's sphere has its pole on the axis, the cap a circle round it, nearer it
    /// than the hair in which a loop's samples by a pole it ends at are not taken: a circle that
    /// does not end there keeps them, and bounds the cap. workpiece's has its pole off on x, the
    /// cap a loop round no pole, a 1e-13 part of its surface in (u, v): a loop that plainly
    /// encloses its area is what it encloses, however small, and not the whole surface.
    #[test]
    fn a_cap_by_a_pole_and_a_cap_by_none() {
        let (volume, area) = (16.96462387338549, 34.84689147059937);
        for text in [
            include_str!("../fixtures/sector-cap-round-a-pole.step"),
            include_str!("../fixtures/sector-cap-off-the-poles.step"),
        ] {
            let (out, _) = answer(text, 1);
            assert!((number(&out, "\"volume\": ") / volume - 1.0).abs() < 1e-9, "{}", out);
            assert!((number(&out, "\"area\": ") / area - 1.0).abs() < 1e-9, "{}", out);
        }
    }
}
