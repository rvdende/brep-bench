//! NIST CTC-03 re-authored in metric: a 2 mm sheet-metal enclosure, formed, in its published
//! assembly frame. The 240 × 370 deck lies on z ∈ [76.2, 78.2] from (−241.3, 58.08726); every
//! bend has a 6 mm inside radius. Front and rear walls drop 62 mm to outward mounting flanges with
//! connector reliefs; the left wall rises 45 mm with tapered ends; the right wall rises 32 mm with
//! rounded ends and a recess whose land carries a 45° service flange.
//!
//! The formed part as its flats and bends: each flat a region extruded 2 mm, its holes holes of
//! the region, and each bend a quarter (or eighth) annulus extruded along its axis, all united.
//! (SolidCraft's sheet metal is a feature of the app, above the kernel's crates.)
//!
//! What the Firmament source leaves open is settled from the reference STEP: the front and rear
//! walls' top bends stop 9 mm short of the deck's corners and the walls are notched 9 × 12.5 mm
//! there; the left wall's chamfers and the right wall's rounds are 25 and 12.5 mm; the service
//! flange stands 61.5 mm from its bend with 12.5 mm rounds, its holes 17, 31 and 49 mm up it.
use crate::solids::*;
use solidcore_record::Seg2;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, TAU};

/// The deck's corner and its underside.
const X0: f64 = -241.3;
const Y0: f64 = 58.08726;
const Z0: f64 = 76.2;
/// The deck's far corner.
const X1: f64 = X0 + 240.;
const Y1: f64 = Y0 + 370.;
const T: f64 = 2.;
const R: f64 = 6.;

fn line(a: Vec2, b: Vec2) -> Seg2 {
    Seg2::Line { a, b }
}

/// The arc about `center` from `a` to `b`, anticlockwise if `ccw`.
fn arc_to(center: Vec2, a: Vec2, b: Vec2, ccw: bool) -> Seg2 {
    let angle = |p: Vec2| (p.y - center.y).atan2(p.x - center.x);
    let start = angle(a);
    let mut sweep = (angle(b) - start).rem_euclid(TAU);
    if !ccw {
        sweep -= TAU;
    }
    Seg2::Arc { center, radius: (a - center).len(), start, sweep }
}

/// The arc of radius `r` from `a` to `b`, the shorter way, anticlockwise if `ccw`.
fn round(a: Vec2, b: Vec2, r: f64, ccw: bool) -> Seg2 {
    let d = b - a;
    let h = (r * r - d.dot(d) / 4.).sqrt() / d.len();
    let left = v2(-d.y, d.x) * h;
    let c = (a + b) * 0.5 + if ccw { left } else { left * -1. };
    arc_to(c, a, b, ccw)
}

fn outline(segs: Vec<Seg2>) -> Loop2 {
    Loop2 { segs }
}

fn hole(c: Vec2, d: f64) -> Loop2 {
    Loop2::circle(c, d / 2.)
}

/// A bend: the annulus sector about `c` between radii `R` and `R + T` from angle `from` through
/// `sweep` (anticlockwise).
fn bend(c: Vec2, from: f64, sweep: f64) -> Region2 {
    let at = |r: f64, a: f64| c + v2(a.cos(), a.sin()) * r;
    let to = from + sweep;
    let outer = outline(vec![
        Seg2::Arc { center: c, radius: R, start: from, sweep },
        line(at(R, to), at(R + T, to)),
        Seg2::Arc { center: c, radius: R + T, start: to, sweep: -sweep },
        line(at(R + T, from), at(R, from)),
    ]);
    Region2 { outer, holes: vec![] }
}

/// The front (or rear) mounting flange's flat in the world's xy: 44 mm out from its bend,
/// chamfered 12.5 mm at its corners, with a connector relief and two 11 mm mounting holes.
fn mounting_flange(front: bool) -> Region2 {
    // the front flange in its own y, root at 44.08726, tip at 0.08726; the rear is its mirror
    let (root, tip) = (Y0 - 14., Y0 - 58.);
    let y = |v: f64| if front { v } else { 2. * Y0 + 370. - v };
    let q = |x: f64, v: f64| v2(x, y(v));
    let mut s = vec![
        line(q(X1, root), q(X0, root)),
        line(q(X0, root), q(X0, tip + 12.5)),
        line(q(X0, tip + 12.5), q(X0 + 12.5, tip)),
    ];
    // the connector relief, 126 mm wide and 32 deep about x = −121.3, its floor 114 mm with
    // concave 6 mm rounds into a 25 mm shoulder; the front's mouth is rounded 6 mm too
    let (l, r) = (X0 + 57., X1 - 57.);
    if front {
        s.push(line(q(X0 + 12.5, tip), q(l - R, tip)));
        s.push(round(q(l - R, tip), q(l, tip + R), R, true));
        s.push(line(q(l, tip + R), q(l, tip + 25.)));
    } else {
        s.push(line(q(X0 + 12.5, tip), q(l, tip)));
        s.push(line(q(l, tip), q(l, tip + 25.)));
    }
    s.push(round(q(l, tip + 25.), q(l + R, tip + 32.), R, !front));
    s.push(line(q(l + R, tip + 32.), q(r - R, tip + 32.)));
    s.push(round(q(r - R, tip + 32.), q(r, tip + 25.), R, !front));
    if front {
        s.push(line(q(r, tip + 25.), q(r, tip + R)));
        s.push(round(q(r, tip + R), q(r + R, tip), R, true));
        s.push(line(q(r + R, tip), q(X1 - 12.5, tip)));
    } else {
        s.push(line(q(r, tip + 25.), q(r, tip)));
        s.push(line(q(r, tip), q(X1 - 12.5, tip)));
    }
    s.push(line(q(X1 - 12.5, tip), q(X1, tip + 12.5)));
    s.push(line(q(X1, tip + 12.5), q(X1, root)));
    let holes = [X0 + 20., X1 - 20.].map(|x| hole(q(x, tip + 19.), 11.)).to_vec();
    Region2 { outer: outline(s), holes }
}

/// The sketch plane through `origin` with sketch x along `x` and normal `n` (sketch y `n` × `x`).
fn plane(origin: Vec3, n: Vec3, x: Vec3) -> Plane {
    Plane { origin, x, y: n.cross(x) }
}

pub fn build() -> R<Body> {
    // planes whose sketch is the world's xy, xz (normal −y) and yz (normal +x)
    let xy = |z: f64| plane(v3(0., 0., z), Vec3::Z, Vec3::X);
    let xz = |y: f64| plane(v3(0., y, 0.), v3(0., -1., 0.), Vec3::X);
    let yz = |x: f64| plane(v3(x, 0., 0.), Vec3::X, Vec3::Y);
    let mut parts = Vec::new();
    // the region on `p` extruded `d` along its normal (backwards where `d` is negative)
    let mut add = |region: Region2, p: Plane, d: f64| -> R<()> {
        parts.push(extrude(&p, region, d.min(0.), d.max(0.))?);
        Ok(())
    };

    // the deck, its four fastener holes, two access holes and two 110 mm vent slots
    let (cx, cy) = (X0 + 120., Y0 + 185.);
    let mut holes: Vec<Loop2> = (0..4).map(|k| hole(v2(cx + 82., cy - 147.5 + 45. * k as f64), 16.)).collect();
    holes.push(hole(v2(cx - 30., cy + 115.), 51.));
    holes.push(hole(v2(cx + 60., cy + 90.), 38.));
    for x in [cx - 67.5, cx - 2.5] {
        let (lo, hi) = (cy - 120., cy - 30.);
        holes.push(outline(vec![
            line(v2(x + 10., lo), v2(x + 10., hi)),
            Seg2::Arc { center: v2(x, hi), radius: 10., start: 0., sweep: PI },
            line(v2(x - 10., hi), v2(x - 10., lo)),
            Seg2::Arc { center: v2(x, lo), radius: 10., start: PI, sweep: PI },
        ]));
    }
    let deck = Region2 { outer: rect(X0, Y0, X1, Y1).outer, holes };
    add(deck, xy(Z0), T)?;

    // front and rear walls: top bends 9 mm short of the corners, walls notched 9 × 12.5 below
    // them, bottom bends full width out to the mounting flanges
    let (zt, zb) = (Z0 - R, 2.2 + R);
    let wall = polygon(&[
        (X0, zb),
        (X1, zb),
        (X1, zt - 12.5),
        (X1 - 9., zt - 12.5),
        (X1 - 9., zt),
        (X0 + 9., zt),
        (X0 + 9., zt - 12.5),
        (X0, zt - 12.5),
    ]);
    add(wall.clone(), xz(Y0 - R), T)?;
    add(wall, xz(Y1 + R + T), T)?;
    add(bend(v2(Y0, zt), FRAC_PI_2, FRAC_PI_2), yz(X0 + 9.), 222.)?;
    add(bend(v2(Y1, zt), 0., FRAC_PI_2), yz(X0 + 9.), 222.)?;
    add(bend(v2(Y0 - 14., zb), -FRAC_PI_2, FRAC_PI_2), yz(X0), 240.)?;
    add(bend(v2(Y1 + 14., zb), PI, FRAC_PI_2), yz(X0), 240.)?;
    add(mounting_flange(true), xy(0.2), T)?;
    add(mounting_flange(false), xy(0.2), T)?;

    // left and right walls, bent up from the deck's sides
    let zs = Z0 + T + R;
    add(bend(v2(X0, zs), PI, FRAC_PI_2), xz(Y1), 370.)?;
    add(bend(v2(X1, zs), -FRAC_PI_2, FRAC_PI_2), xz(Y1), 370.)?;
    let left = polygon(&[
        (Y0, zs),
        (Y1, zs),
        (Y1, zs + 20.),
        (Y1 - 25., zs + 45.),
        (Y0 + 25., zs + 45.),
        (Y0, zs + 20.),
    ]);
    add(left, yz(X0 - R - T), T)?;
    // the right wall: 32 mm high, its top recessed 15 mm about the middle with a 125 mm land
    // 3 mm down for the service flange
    let (top, recess, land) = (zs + 32., zs + 17., zs + 29.);
    let half = 62.5;
    let right = outline(vec![
        line(v2(Y0, zs), v2(Y1, zs)),
        line(v2(Y1, zs), v2(Y1, top - 12.5)),
        arc_to(v2(Y1 - 12.5, top - 12.5), v2(Y1, top - 12.5), v2(Y1 - 12.5, top), true),
        line(v2(Y1 - 12.5, top), v2(cy + half + 79., top)),
        line(v2(cy + half + 79., top), v2(cy + half + 64., recess)),
        line(v2(cy + half + 64., recess), v2(cy + half, recess)),
        line(v2(cy + half, recess), v2(cy + half, land)),
        line(v2(cy + half, land), v2(cy - half, land)),
        line(v2(cy - half, land), v2(cy - half, recess)),
        line(v2(cy - half, recess), v2(cy - half - 64., recess)),
        line(v2(cy - half - 64., recess), v2(cy - half - 79., top)),
        line(v2(cy - half - 79., top), v2(Y0 + 12.5, top)),
        arc_to(v2(Y0 + 12.5, top - 12.5), v2(Y0 + 12.5, top), v2(Y0, top - 12.5), true),
        line(v2(Y0, top - 12.5), v2(Y0, zs)),
    ]);
    add(Region2 { outer: right, holes: vec![] }, yz(X1 + R), T)?;

    // the service flange: bent 45° outward off the land, 61.5 mm long with 12.5 mm rounds, a
    // 27 mm hole and four 5 mm holes; drawn on its outer face, extruded through to its inner
    let c = v2(X1 + R + T + R, land);
    add(bend(c, 0.75 * PI, 0.25 * PI), xz(cy + half), 125.)?;
    let root = c + v2(-FRAC_1_SQRT_2, FRAC_1_SQRT_2) * (R + T);
    let (lo, hi, len) = (cy - half, cy + half, 61.5);
    let mut holes = vec![hole(v2(31., cy), 27.)];
    for s in [17., 49.] {
        holes.extend([cy - 19., cy + 19.].map(|y| hole(v2(s, y), 5.)));
    }
    let flange = outline(vec![
        line(v2(0., lo), v2(len - 12.5, lo)),
        arc_to(v2(len - 12.5, lo + 12.5), v2(len - 12.5, lo), v2(len, lo + 12.5), true),
        line(v2(len, lo + 12.5), v2(len, hi - 12.5)),
        arc_to(v2(len - 12.5, hi - 12.5), v2(len, hi - 12.5), v2(len - 12.5, hi), true),
        line(v2(len - 12.5, hi), v2(0., hi)),
        line(v2(0., hi), v2(0., lo)),
    ]);
    let on = plane(
        v3(root.x, 0., root.y),
        v3(-FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2),
        v3(FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2),
    );
    add(Region2 { outer: flange, holes }, on, -T)?;

    solidcraft_kernel::union_all(&parts.iter().collect::<Vec<_>>())
}
