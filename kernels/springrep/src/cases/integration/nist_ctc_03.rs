//! NIST CTC-03, the sheet-metal bracket as NIST drew it: 0.0751 in (1.90754 mm) stock bent to
//! 1/4 in (6.35 mm) inside radii, in millimetres in NIST's frame. The deck, x ∈ [−241.3, 0] and
//! y ∈ [58.08726, 426.38726], lies on z ∈ [76.2, 78.10754] and carries four 5/8 in holes, two
//! 3/4 in slots, and 1 1/2 in and 2 in holes. Front and rear walls drop off it to mounting flanges
//! on z = 0, each with a relief and two 0.438 in holes; the left wall rises 1 3/4 in with 1 in
//! chamfered ends; the right wall rises 1 1/4 in with 1/2 in rounded ends and two recesses either
//! side of a land that carries a flange bent 45° outward, with a 1.065 in hole and four 3/16 in
//! holes. springrep has no sheet-metal features, so each flat is a profile (holes and all)
//! extruded through the stock and each bend an annular sector extruded along its axis, all united.
//!
//! Settled from the reference STEP: the deck runs the full width only between the side bends'
//! ends (y ∈ [59.98972, 425.45508]); beyond them, out to the front and rear bends, it narrows to
//! x ∈ [−232.41, −8.89], the span of those bends, and the front and rear walls are notched
//! 8.89 mm wide from z = 57.27954 up. The front flange is 43.47972 mm deep and the rear 44.45;
//! both reliefs are 127 × 31.75 mm with 1/4 in inner rounds, and only the rear's mouth is rounded.
//! The right wall's recesses are 15.24 mm deep with 45° sides, and its land stands at
//! z = 113.56594 over y ∈ [181.12486, 308.12486]. The bent flange runs 61.214 mm from its bend
//! (2.41 in) with 1/2 in rounds; its large hole sits 1.21 in up it and its small ones (±3/4 in
//! across) 0.66 and 1.91 in, measured from the bend's tangent line.
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI};

use springrep::boolean::union_all;
use springrep::math::{Frame, Vec2};
use springrep::profile::{NamedSegment, Profile, ProfileLoop};
use springrep::sweep::extrude;
use springrep::topo::Brep;

use crate::shared::{arc_to, e, frame};

/// The stock and the inside bend radius.
const T: f64 = 1.90754;
const R: f64 = 6.35;
/// The deck's sides and underside.
const X0: f64 = -241.3;
const X1: f64 = 0.;
const Z0: f64 = 76.2;
/// The deck's front and rear edges, where it meets the front and rear bends.
const Y0: f64 = 58.08726;
const Y1: f64 = 426.38726;
/// The ends of the side bends and of the side walls.
const S0: f64 = 59.98972;
const S1: f64 = 425.45508;
/// The front and rear bends' ends.
const B0: f64 = -232.41;
const B1: f64 = -8.89;
/// The height from which the front and rear walls are notched.
const NOTCH: f64 = 57.27954;

fn p(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

fn line(a: Vec2, b: Vec2) -> NamedSegment {
    NamedSegment::line(a, b, "edge")
}

/// The outline of straight edges through `pts`.
fn poly(pts: &[Vec2]) -> Profile {
    Profile::polygon(pts, &["edge"])
}

/// The hole loop of a circle of diameter `d` about `c`.
fn hole(c: Vec2, d: f64) -> ProfileLoop {
    Profile::named_circle(c, d, "hole").loops.remove(0)
}

/// The arc about `c` from `a` to `b`, anticlockwise if `ccw`.
fn round(c: Vec2, a: Vec2, b: Vec2, ccw: bool) -> NamedSegment {
    arc_to(c, a, b, ccw, "edge")
}

/// The outline through `pts`, each point either a corner or, given a center, the start of an
/// arc about that center to the next point (anticlockwise if its flag is set).
fn outline(pts: &[(Vec2, Option<(Vec2, bool)>)]) -> Profile {
    let n = pts.len();
    Profile::outline(
        (0..n)
            .map(|i| {
                let (a, arc) = pts[i];
                let b = pts[(i + 1) % n].0;
                match arc {
                    Some((c, ccw)) => round(c, a, b, ccw),
                    None => line(a, b),
                }
            })
            .collect(),
    )
}

/// A bend: the annular sector about `c` between radii `R` and `R + T` from angle `from` through
/// `sweep` (anticlockwise).
fn bend(c: Vec2, from: f64, sweep: f64) -> Profile {
    let at = |r: f64, a: f64| c + p(a.cos(), a.sin()) * r;
    let to = from + sweep;
    Profile::outline(vec![
        NamedSegment::arc(c, R, from, sweep, "inside"),
        line(at(R, to), at(R + T, to)),
        NamedSegment::arc(c, R + T, to, -sweep, "outside"),
        line(at(R + T, from), at(R, from)),
    ])
}

/// The deck: full width between the side bends, narrowed to the front and rear bends' span
/// beyond them, with its holes and slots.
fn deck() -> Profile {
    let mut holes: Vec<ProfileLoop> = (0..4)
        .map(|k| hole(p(-38.1, 96.774 + 44.45 * k as f64), 15.875))
        .collect();
    holes.push(hole(p(-63.0174, 331.5208), 38.1));
    holes.push(hole(p(-151.9174, 356.9208), 50.8));
    // two 3/4 in slots, their ends' centers 88.9 apart
    for x in [-126.5174, -190.0174] {
        let (lo, hi, r) = (122.0724, 210.9724, 9.525);
        holes.push(ProfileLoop {
            segments: vec![
                line(p(x + r, lo), p(x + r, hi)),
                NamedSegment::arc(p(x, hi), r, 0., PI, "edge"),
                line(p(x - r, hi), p(x - r, lo)),
                NamedSegment::arc(p(x, lo), r, PI, PI, "edge"),
            ],
        });
    }
    poly(&[
        p(X0, S0),
        p(B0, S0),
        p(B0, Y0),
        p(B1, Y0),
        p(B1, S0),
        p(X1, S0),
        p(X1, S1),
        p(B1, S1),
        p(B1, Y1),
        p(B0, Y1),
        p(B0, S1),
        p(X0, S1),
    ])
    .with_holes(holes)
}

/// The front mounting flange in the world's xy: 43.47972 deep, chamfered 1/2 in at its outer
/// corners, a 5 × 1 1/4 in relief with 1/4 in inner rounds, two 0.438 in holes.
fn front_flange(depth: f64) -> Profile {
    let (l, r, d) = (-184.15, -57.15, 31.75);
    outline(&[
        (p(X0, 12.7), None),
        (p(X0 + 12.7, 0.), None),
        (p(l, 0.), None),
        (p(l, d - R), Some((p(l + R, d - R), false))),
        (p(l + R, d), None),
        (p(r - R, d), Some((p(r - R, d - R), false))),
        (p(r, d - R), None),
        (p(r, 0.), None),
        (p(X1 - 12.7, 0.), None),
        (p(X1, 12.7), None),
        (p(X1, depth), None),
        (p(X0, depth), None),
    ])
    .with_holes([-222.25, -19.05].map(|x| hole(p(x, 19.05), 11.1252)))
}

/// The rear mounting flange in the world's xy, from its bend at `root` out to `tip`: as the
/// front's, but the relief's mouth rounded 1/4 in too.
fn rear_flange(root: f64, tip: f64) -> Profile {
    let (l, r, d) = (-184.15, -57.15, tip - 31.75);
    outline(&[
        (p(X0, root), None),
        (p(X1, root), None),
        (p(X1, tip - 12.7), None),
        (p(X1 - 12.7, tip), None),
        (p(r + R, tip), Some((p(r + R, tip - R), true))),
        (p(r, tip - R), None),
        (p(r, d + R), Some((p(r - R, d + R), false))),
        (p(r - R, d), None),
        (p(l + R, d), Some((p(l + R, d + R), false))),
        (p(l, d + R), None),
        (p(l, tip - R), Some((p(l - R, tip - R), true))),
        (p(l - R, tip), None),
        (p(X0 + 12.7, tip), None),
        (p(X0, tip - 12.7), None),
    ])
    .with_holes([-222.25, -19.05].map(|x| hole(p(x, tip - 19.05), 11.1252)))
}

pub fn build() -> Result<Brep, String> {
    // frames whose xy is the world's xy, xz (extruding along −y) and yz (extruding along +x)
    let xy = |z: f64| frame([0., 0., z], [0., 0., 1.], [1., 0., 0.]);
    let xz = |y: f64| frame([0., y, 0.], [0., -1., 0.], [1., 0., 0.]);
    let yz = |x: f64| frame([x, 0., 0.], [1., 0., 0.], [0., 1., 0.]);
    let mut parts = Vec::new();
    let mut add = |profile: &Profile, f: Result<Frame, String>, d: f64| {
        parts.push(extrude(profile, &f?, d, "sheet").map_err(e)?);
        Ok::<(), String>(())
    };

    add(&deck(), xy(Z0), T)?;

    // front and rear walls, from their top bends (the narrowed span) down to their bottom bends
    // (full width) and out to the mounting flanges on z = 0
    let (zt, zb) = (Z0 - R, T + R);
    let wall = poly(&[
        p(X0, zb),
        p(X1, zb),
        p(X1, NOTCH),
        p(B1, NOTCH),
        p(B1, zt),
        p(B0, zt),
        p(B0, NOTCH),
        p(X0, NOTCH),
    ]);
    let (front, rear) = (Y0 - R - T, Y1 + R);
    add(&wall, xz(front + T), T)?;
    add(&wall, xz(rear + T), T)?;
    add(&bend(p(Y0, zt), FRAC_PI_2, FRAC_PI_2), yz(B0), B1 - B0)?;
    add(&bend(p(Y1, zt), 0., FRAC_PI_2), yz(B0), B1 - B0)?;
    add(&bend(p(front - R, zb), -FRAC_PI_2, FRAC_PI_2), yz(X0), X1 - X0)?;
    add(&bend(p(rear + T + R, zb), PI, FRAC_PI_2), yz(X0), X1 - X0)?;
    add(&front_flange(front - R), xy(0.), T)?;
    add(&rear_flange(rear + T + R, 485.4448), xy(0.), T)?;

    // left and right walls, bent up from the deck's sides between S0 and S1
    let zs = Z0 + T + R;
    add(&bend(p(X0, zs), PI, FRAC_PI_2), xz(S1), S1 - S0)?;
    add(&bend(p(X1, zs), -FRAC_PI_2, FRAC_PI_2), xz(S1), S1 - S0)?;
    let top = zs + 44.45;
    let left = poly(&[
        p(S0, zs),
        p(S1, zs),
        p(S1, top - 25.4),
        p(S1 - 25.4, top),
        p(S0 + 25.4, top),
        p(S0, top - 25.4),
    ]);
    add(&left, yz(X0 - R - T), T)?;

    // the right wall: 1 1/4 in high with 1/2 in rounded ends; two recesses 15.24 deep with 45°
    // sides either side of the land the service flange is bent off
    let (top, floor, land) = (zs + 31.75, zs + 16.51, 113.56594);
    let (f0, f1) = (181.12486, 308.12486);
    let right = outline(&[
        (p(S0, zs), None),
        (p(S1, zs), None),
        (p(S1, top - 12.7), Some((p(S1 - 12.7, top - 12.7), true))),
        (p(S1 - 12.7, top), None),
        (p(f1 + 63.5 + 15.24, top), None),
        (p(f1 + 63.5, floor), None),
        (p(f1, floor), None),
        (p(f1, land), None),
        (p(f0, land), None),
        (p(f0, floor), None),
        (p(f0 - 63.5, floor), None),
        (p(f0 - 63.5 - 15.24, top), None),
        (p(S0 + 12.7, top), Some((p(S0 + 12.7, top - 12.7), true))),
        (p(S0, top - 12.7), None),
    ]);
    add(&right, yz(X1 + R), T)?;

    // the service flange: bent 45° outward off the land, 61.214 long with 1/2 in rounds; drawn
    // on its inner face from the bend's tangent line, extruded out through the stock
    let c = p(X1 + R + T + R, land);
    add(&bend(c, 0.75 * PI, FRAC_PI_4), xz(f1), f1 - f0)?;
    let root = c + p(-FRAC_1_SQRT_2, FRAC_1_SQRT_2) * R;
    let (len, mid) = (61.214, (f0 + f1) / 2.);
    let mut holes = vec![hole(p(30.734, mid), 27.051)];
    for s in [16.764, 48.514] {
        holes.extend([mid - 19.05, mid + 19.05].map(|y| hole(p(s, y), 4.7625)));
    }
    let flange = outline(&[
        (p(0., f0), None),
        (p(len - 12.7, f0), Some((p(len - 12.7, f0 + 12.7), true))),
        (p(len, f0 + 12.7), None),
        (p(len, f1 - 12.7), Some((p(len - 12.7, f1 - 12.7), true))),
        (p(len - 12.7, f1), None),
        (p(0., f1), None),
    ])
    .with_holes(holes);
    let on = frame(
        [root.x, 0., root.y],
        [-FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2],
        [FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2],
    );
    add(&flange, on, T)?;

    union_all(&parts.iter().collect::<Vec<_>>()).map_err(e)
}
