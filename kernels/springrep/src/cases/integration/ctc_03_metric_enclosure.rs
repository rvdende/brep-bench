//! NIST CTC-03 re-authored in metric: a 2 mm sheet-metal enclosure, formed, in its published
//! assembly frame. The 240 × 370 deck lies on z ∈ [76.2, 78.2] from (−241.3, 58.08726); every
//! bend has a 6 mm inside radius. Front and rear walls drop 62 mm to outward mounting flanges with
//! connector reliefs; the left wall rises 45 mm with tapered ends; the right wall rises 32 mm with
//! rounded ends and a recess whose land carries a 45° service flange. springrep has no sheet-metal
//! features, so each flat is a profile extruded 2 mm and each bend a quarter (or eighth) annulus
//! extruded along its axis, all united; the holes are holes of the flats' profiles.
//!
//! What the Firmament source leaves open is settled from the reference STEP: the front and rear
//! walls' top bends stop 9 mm short of the deck's corners and the walls are notched 9 × 12.5 mm
//! there; the left wall's chamfers and the right wall's rounds are 25 and 12.5 mm; the service
//! flange stands 61.5 mm from its bend with 12.5 mm rounds, its holes 17, 31 and 49 mm up it.
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use springrep::boolean::union_all;
use springrep::math::Vec2;
use springrep::profile::{NamedSegment, Profile, ProfileLoop};
use springrep::sweep::extrude;
use springrep::topo::Brep;

use crate::shared::{arc_to, e, frame};

/// The deck's corner and its underside.
const X0: f64 = -241.3;
const Y0: f64 = 58.08726;
const Z0: f64 = 76.2;
/// The deck's far corner.
const X1: f64 = X0 + 240.;
const Y1: f64 = Y0 + 370.;
const T: f64 = 2.;
const R: f64 = 6.;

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

/// The center of the arc of radius `r` from `a` to `b`, the shorter way, anticlockwise if `ccw`.
fn center(a: Vec2, b: Vec2, r: f64, ccw: bool) -> Vec2 {
    let d = b - a;
    let h = (r * r - d.dot(d) / 4.).sqrt() / d.norm();
    let left = p(-d.y, d.x) * h;
    (a + b) * 0.5 + if ccw { left } else { left * -1. }
}

/// The arc from `a` to `b` of radius `r`, the shorter way.
fn round(a: Vec2, b: Vec2, r: f64, ccw: bool) -> NamedSegment {
    arc_to(center(a, b, r, ccw), a, b, ccw, "edge")
}

/// A bend: the annulus sector about `c` between radii `R` and `R + T` from angle `from` through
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

/// The front (or rear) mounting flange's flat in the world's xy: 44 mm out from its bend, chamfered
/// 12.5 mm at its corners, with a connector relief and two 11 mm mounting holes.
fn mounting_flange(front: bool) -> Profile {
    // the front flange in its own y, root at 44.08726, tip at 0.08726; the rear is its mirror
    let (root, tip) = (Y0 - 14., Y0 - 58.);
    let y = |v: f64| if front { v } else { 2. * Y0 + 370. - v };
    let q = |x: f64, v: f64| p(x, y(v));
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
    let holes = [X0 + 20., X1 - 20.].map(|x| hole(q(x, tip + 19.), 11.));
    Profile::outline(s).with_holes(holes)
}

pub fn build() -> Result<Brep, String> {
    // frames whose xy is the world's xy, xz (extruding along −y) and yz (extruding along +x)
    let xy = |z: f64| frame([0., 0., z], [0., 0., 1.], [1., 0., 0.]);
    let xz = |y: f64| frame([0., y, 0.], [0., -1., 0.], [1., 0., 0.]);
    let yz = |x: f64| frame([x, 0., 0.], [1., 0., 0.], [0., 1., 0.]);
    let mut parts = Vec::new();
    let mut add = |profile: &Profile, f: Result<springrep::math::Frame, String>, d: f64| {
        parts.push(extrude(profile, &f?, d, "sheet").map_err(e)?);
        Ok::<(), String>(())
    };

    // the deck, its four fastener holes, two access holes and two 110 mm vent slots
    let (cx, cy) = (X0 + 120., Y0 + 185.);
    let mut holes: Vec<ProfileLoop> = (0..4)
        .map(|k| hole(p(cx + 82., cy - 147.5 + 45. * k as f64), 16.))
        .collect();
    holes.push(hole(p(cx - 30., cy + 115.), 51.));
    holes.push(hole(p(cx + 60., cy + 90.), 38.));
    for x in [cx - 67.5, cx - 2.5] {
        let (lo, hi) = (cy - 120., cy - 30.);
        holes.push(ProfileLoop {
            segments: vec![
                line(p(x + 10., lo), p(x + 10., hi)),
                NamedSegment::arc(p(x, hi), 10., 0., PI, "edge"),
                line(p(x - 10., hi), p(x - 10., lo)),
                NamedSegment::arc(p(x, lo), 10., PI, PI, "edge"),
            ],
        });
    }
    let deck = Profile::rect(p(cx, cy), 240., 370.).with_holes(holes);
    add(&deck, xy(Z0), T)?;

    // front and rear walls: top bends 9 mm short of the corners, walls notched 9 × 12.5 below
    // them, bottom bends full width out to the mounting flanges
    let (zt, zb) = (Z0 - R, 2.2 + R);
    let wall = poly(&[
        p(X0, zb),
        p(X1, zb),
        p(X1, zt - 12.5),
        p(X1 - 9., zt - 12.5),
        p(X1 - 9., zt),
        p(X0 + 9., zt),
        p(X0 + 9., zt - 12.5),
        p(X0, zt - 12.5),
    ]);
    add(&wall, xz(Y0 - R), T)?;
    add(&wall, xz(Y1 + R + T), T)?;
    add(&bend(p(Y0, zt), FRAC_PI_2, FRAC_PI_2), yz(X0 + 9.), 222.)?;
    add(&bend(p(Y1, zt), 0., FRAC_PI_2), yz(X0 + 9.), 222.)?;
    add(&bend(p(Y0 - 14., zb), -FRAC_PI_2, FRAC_PI_2), yz(X0), 240.)?;
    add(&bend(p(Y1 + 14., zb), PI, FRAC_PI_2), yz(X0), 240.)?;
    add(&mounting_flange(true), xy(0.2), T)?;
    add(&mounting_flange(false), xy(0.2), T)?;

    // left and right walls, bent up from the deck's sides
    let zs = Z0 + T + R;
    add(&bend(p(X0, zs), PI, FRAC_PI_2), xz(Y1), 370.)?;
    add(&bend(p(X1, zs), -FRAC_PI_2, FRAC_PI_2), xz(Y1), 370.)?;
    let left = poly(&[
        p(Y0, zs),
        p(Y1, zs),
        p(Y1, zs + 20.),
        p(Y1 - 25., zs + 45.),
        p(Y0 + 25., zs + 45.),
        p(Y0, zs + 20.),
    ]);
    add(&left, yz(X0 - R - T), T)?;
    // the right wall: 32 mm high, its top recessed 15 mm about the middle with a 125 mm land
    // 3 mm down for the service flange
    let (top, recess, land) = (zs + 32., zs + 17., zs + 29.);
    let half = 62.5;
    let right = Profile::outline(vec![
        line(p(Y0, zs), p(Y1, zs)),
        line(p(Y1, zs), p(Y1, top - 12.5)),
        arc_to(p(Y1 - 12.5, top - 12.5), p(Y1, top - 12.5), p(Y1 - 12.5, top), true, "edge"),
        line(p(Y1 - 12.5, top), p(cy + half + 79., top)),
        line(p(cy + half + 79., top), p(cy + half + 64., recess)),
        line(p(cy + half + 64., recess), p(cy + half, recess)),
        line(p(cy + half, recess), p(cy + half, land)),
        line(p(cy + half, land), p(cy - half, land)),
        line(p(cy - half, land), p(cy - half, recess)),
        line(p(cy - half, recess), p(cy - half - 64., recess)),
        line(p(cy - half - 64., recess), p(cy - half - 79., top)),
        line(p(cy - half - 79., top), p(Y0 + 12.5, top)),
        arc_to(p(Y0 + 12.5, top - 12.5), p(Y0 + 12.5, top), p(Y0, top - 12.5), true, "edge"),
        line(p(Y0, top - 12.5), p(Y0, zs)),
    ]);
    add(&right, yz(X1 + R), T)?;

    // the service flange: bent 45° outward off the land, 61.5 mm long with 12.5 mm rounds, a
    // 27 mm hole and four 5 mm holes; drawn on its outer face, extruded through to its inner
    let c = p(X1 + R + T + R, land);
    add(&bend(c, 0.75 * PI, 0.25 * PI), xz(cy + half), 125.)?;
    let root = c + p(-FRAC_1_SQRT_2, FRAC_1_SQRT_2) * (R + T);
    let (lo, hi, len) = (cy - half, cy + half, 61.5);
    let mut holes = vec![hole(p(31., cy), 27.)];
    for s in [17., 49.] {
        holes.extend([cy - 19., cy + 19.].map(|y| hole(p(s, y), 5.)));
    }
    let flange = Profile::outline(vec![
        line(p(0., lo), p(len - 12.5, lo)),
        arc_to(p(len - 12.5, lo + 12.5), p(len - 12.5, lo), p(len, lo + 12.5), true, "edge"),
        line(p(len, lo + 12.5), p(len, hi - 12.5)),
        arc_to(p(len - 12.5, hi - 12.5), p(len, hi - 12.5), p(len - 12.5, hi), true, "edge"),
        line(p(len - 12.5, hi), p(0., hi)),
        line(p(0., hi), p(0., lo)),
    ])
    .with_holes(holes);
    let on = frame(
        [root.x, 0., root.y],
        [-FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2],
        [FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2],
    );
    add(&flange, on, -T)?;

    union_all(&parts.iter().collect::<Vec<_>>()).map_err(e)
}
