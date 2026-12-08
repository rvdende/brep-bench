//! NIST CTC-05, a turned part drawn in inches and built here in millimetres (1" = 25.4), its axis
//! the z axis. A flange Ø22 × 1 with flats at x = ±10.375 carries a hub Ø12 up to z = 5, its top
//! rim chamfered 1/4; a bar 5.5 wide runs across the flange along x, from flat to flat, its crown
//! an R8 arc about z = −5.75 cut flat at z = 2.15, with a slot 1.5 wide (floor at 1.8) in each end
//! from x = ±8 out and two Ø5/16 drills 1.2 deep with 118° points in each slot's floor, at x = ±8
//! and ±9.25. All the bar's and hub's roots are rounded R1/4: the bar's walls to the flange and to
//! the hub, the hub to the flange (the three rounds closing in a ball at each corner), and the hub
//! to the crown and to the flat. Underneath, a bore Ø10 rises to z = 4, its mouth chamfered 3/8,
//! and ten Ø3/4 bolt holes counterbored Ø1.5 × 1/2 stand on the 17.5 circle every 30° but where
//! the bar runs.
//!
//! On the hub stands a block up to z = 11: a wing 2 thick leaning back 12.5°, its front at
//! y = −3.33 at z = 5, from x = −3.5 to 3.5, and behind it a core 5 wide out to an R5 arc about
//! y = −2. Its foot is rounded R1/4 all round, each round carried on past the block's convex
//! corners until it meets the next. Each wing end is drilled Ø27/64 1.2 deep with a 118° point at
//! z = 6.75, 8.125 and 9.5, on the wing's mid-plane. Two characters are engraved 0.08 deep in the
//! core's +x side. On the block a shaft Ø2.5 rises to z = 19, its foot rounded R1/4 and its top
//! chamfered 1/4.
//!
//! Settled from the STEP file: every dimension above (the bar's crown and flat, the wing's lean
//! and its front at the hub's top, the drills' spacing up the wing), that the foot rounds are
//! carried past the convex corners and trimmed where they meet (the reference's front face runs
//! 0.15 past the wing's ends), and the two characters' outlines, taken point for point.
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use springrep::blend::fillet;
use springrep::boolean::{difference, half_space, intersection, union};
use springrep::math::{Frame, Vec2, Vec3};
use springrep::primitive::{block, cone, cylinder};
use springrep::profile::{NamedSegment, Profile};
use springrep::sweep::{extrude, revolve};
use springrep::topo::Brep;

use crate::shared::{arc_to, at, e, frame};

/// An inch, in millimetres.
const IN: f64 = 25.4;
/// The radius of every round.
const R: f64 = 0.25 * IN;
/// The hub's radius and the height of its top.
const HUB: f64 = 6. * IN;
const HUB_TOP: f64 = 5. * IN;

fn p(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

/// The solid turned a whole turn about the z axis from `segments`, a closed meridian in (ρ, z).
fn turned(segments: Vec<NamedSegment>, feature: &str) -> Result<Brep, String> {
    let plane = Frame::new(Vec3::ZERO, Vec3::new(0., -1., 0.), Vec3::X).map_err(e)?;
    revolve(&Profile::outline(segments), &plane, Vec3::ZERO, Vec3::Z, TAU, feature).map_err(e)
}

/// The closed outline through `points` in turn, its edges named `name`.
fn polygon(points: &[Vec2], name: &str) -> Vec<NamedSegment> {
    (0..points.len())
        .map(|i| NamedSegment::line(points[i], points[(i + 1) % points.len()], name))
        .collect()
}

/// The prism of `profile`, drawn in (y, z), from x = `x0` to `x1`.
fn along_x(profile: &Profile, x0: f64, x1: f64, feature: &str) -> Result<Brep, String> {
    let f = frame([x0, 0., 0.], [1., 0., 0.], [0., 1., 0.])?;
    extrude(profile, &f, x1 - x0, feature).map_err(e)
}

/// A drill of radius `r` into the solid at `mouth` along `dir`, `depth` at full diameter, then a
/// 118° point.
fn drill(mouth: [f64; 3], dir: [f64; 3], r: f64, depth: f64) -> Result<Brep, String> {
    let d = Vec3::from_array(dir);
    let bottom = Vec3::from_array(mouth) + d * depth;
    let out = Frame::from_axis(bottom, -d).map_err(e)?;
    let bore = cylinder(&out, r, depth + 10., "drill").map_err(e)?;
    let tip = Frame::from_axis(bottom, d).map_err(e)?;
    let point = cone(&tip, r, 0., r / 59f64.to_radians().tan(), "drill").map_err(e)?;
    union(&bore, &point).map_err(e)
}

/// The flange, the hub and the bar, their roots rounded.
fn flange_hub_and_bar() -> Result<Brep, String> {
    let (rf, tf, c) = (11. * IN, 1. * IN, 0.25 * IN);
    let mut body = turned(
        vec![
            NamedSegment::line(p(0., 0.), p(rf, 0.), "bottom"),
            NamedSegment::line(p(rf, 0.), p(rf, tf), "rim"),
            NamedSegment::line(p(rf, tf), p(HUB, tf), "top"),
            NamedSegment::line(p(HUB, tf), p(HUB, HUB_TOP - c), "hub"),
            NamedSegment::line(p(HUB, HUB_TOP - c), p(HUB - c, HUB_TOP), "hub_chamfer"),
            NamedSegment::line(p(HUB - c, HUB_TOP), p(0., HUB_TOP), "hub_top"),
            NamedSegment::line(p(0., HUB_TOP), p(0., 0.), "axis"),
        ],
        "turn",
    )?;
    // Workaround: springrep refuses the hub's round to the crown beside its round to the walls,
    // in any order: in one fillet with them or with the round to the flat ("a rolling-ball fillet
    // along a chain that turns a sharp corner, other than between plane walls meeting at a convex
    // edge"), after the walls' ("a rolling-ball fillet whose contact ends past more of its end
    // face than a run"), after the walls' and the flat's ("a rolling-ball fillet over a round made
    // earlier, whose chain ends on a face that is no plane"), and before the walls' ("a blend
    // whose edge ends where more than one other face, or a face other than a plane, cylinder or
    // cone, meets it"). So the bar is drawn as a slab standing up past its crown, the rounds it
    // takes are made by fillet (its walls to the hub, then the hub and walls to the flange, which
    // close in a ball at each corner), and the slab is cut down by two tools that carry the other
    // two rounds: all above the flat but the hub and its round to the flat, turned; then all above
    // the crown but the hub and its round to the crown, the round made by fillet on a hub and a
    // bar wider than this one. Each round is so carried on past where it meets the next and
    // trimmed by it, as the reference has them.
    let (w, rc, zc, flat) = (2.75 * IN, 8. * IN, -5.75 * IN, 2.15 * IN);
    let slab = Profile::outline(polygon(
        &[p(-w, 12.), p(w, 12.), p(w, 100.), p(-w, 100.)],
        "wall",
    ));
    body = union(&body, &along_x(&slab, -12. * IN, 12. * IN, "bar")?).map_err(e)?;
    for sx in [1., -1.] {
        let past = half_space(&body, Vec3::new(sx * 10.375 * IN, 0., 0.), Vec3::new(sx, 0., 0.))
            .map_err(e)?;
        body = difference(&body, &past).map_err(e)?;
    }
    body = fillet(&body, &[("turn.hub", "bar.wall")], R, "web").map_err(e)?;
    let roots = [("turn.hub", "turn.top"), ("bar.wall", "turn.top")];
    body = fillet(&body, &roots, R, "root").map_err(e)?;
    // above the flat
    let keep = turned(
        vec![
            NamedSegment::line(p(0., 50.), p(170., 50.), "keep"),
            NamedSegment::line(p(170., 50.), p(170., flat), "keep"),
            NamedSegment::line(p(170., flat), p(HUB + R, flat), "keep"),
            arc_to(p(HUB + R, flat + R), p(HUB + R, flat), p(HUB, flat + R), false, "round"),
            NamedSegment::line(p(HUB, flat + R), p(HUB, 115.), "keep"),
            NamedSegment::line(p(HUB, 115.), p(0., 115.), "keep"),
            NamedSegment::line(p(0., 115.), p(0., 50.), "keep"),
        ],
        "keep",
    )?;
    let lid = block(&at([-300., -100., flat]), Vec3::new(600., 200., 110. - flat), "lid").map_err(e)?;
    body = difference(&body, &difference(&lid, &keep).map_err(e)?).map_err(e)?;
    // above the crown
    let wide = 100.;
    let z_wide = zc + (rc * rc - wide * wide).sqrt();
    let crown = Profile::outline(vec![
        NamedSegment::line(p(-wide, 12.), p(wide, 12.), "base"),
        NamedSegment::line(p(wide, 12.), p(wide, z_wide), "wall"),
        arc_to(p(0., zc), p(wide, z_wide), p(-wide, z_wide), true, "crown"),
        NamedSegment::line(p(-wide, z_wide), p(-wide, 12.), "wall"),
    ]);
    let hub = cylinder(&at([0., 0., 0.]), HUB, 115., "hub").map_err(e)?;
    let keep = union(&hub, &along_x(&crown, -12. * IN, 12. * IN, "wide")?).map_err(e)?;
    let keep = fillet(&keep, &[("hub.side", "wide.crown")], R, "round").map_err(e)?;
    let lid = block(&at([-300., -80., 40.]), Vec3::new(600., 160., 70.), "lid").map_err(e)?;
    difference(&body, &difference(&lid, &keep).map_err(e)?).map_err(e)
}

/// The section, in (u, z) across a wall standing on the hub's top, of the material behind that
/// wall's foot round: u runs into the material, the wall leaves the hub's top at u = `u0` and
/// leans `k` (du/dz) into the material, and the section reaches `reach` past `u0`, from 7 below
/// the hub's top to 18 above it. It follows the wall from the round up to where the steepest
/// round on the block meets its wall, then stands 1 back inside. Drawn with x = `sign`·u.
fn foot_section(u0: f64, k: f64, reach: f64, sign: f64) -> Profile {
    let z0 = HUB_TOP;
    let (lo, hi, inset) = (z0 - 7., z0 + 18., 1.);
    let s = (1. + k * k).sqrt();
    let uc = u0 + k * R - R * s;
    let centre = p(uc, z0 + R);
    let on_wall = p(uc + R / s, z0 + R - R * k / s);
    let on_top = p(uc, z0);
    let m = |v: Vec2| p(sign * v.x, v.y);
    let mut pts: Vec<Vec2> = [
        on_top,
        p(uc, lo),
        p(u0 + reach, lo),
        p(u0 + reach, hi),
        p(u0 + k * (hi - z0) + inset, hi),
        p(u0 + k * 2. * R + inset, z0 + 2. * R),
        p(u0 + k * 2. * R, z0 + 2. * R),
        on_wall,
    ]
    .iter()
    .map(|&v| m(v))
    .collect();
    let round = if sign > 0. {
        arc_to(m(centre), m(on_wall), m(on_top), false, "round")
    } else {
        // mirrored, the outline runs the other way round
        pts.reverse();
        arc_to(m(centre), m(on_top), m(on_wall), false, "round")
    };
    let mut segs: Vec<NamedSegment> = pts
        .windows(2)
        .map(|ab| NamedSegment::line(ab[0], ab[1], "wall"))
        .collect();
    segs.push(round);
    Profile::outline(segs)
}

/// The block on the hub, its foot rounded, and the shaft on it.
fn block_and_shaft(body: Brep) -> Result<Brep, String> {
    let lean = 12.5f64.to_radians();
    let front = |z: f64| -3.33 * IN + (z - HUB_TOP) * lean.tan();
    let thick = 2. * IN / lean.cos();
    let (xw, top) = (3.5 * IN, 11. * IN);
    // the wing, and the core behind it, both from inside the hub to past the top
    let (z0, z1) = (112., 300.);
    let wing = Profile::outline(polygon(
        &[
            p(front(z0), z0),
            p(front(z0) + thick, z0),
            p(front(z1) + thick, z1),
            p(front(z1), z1),
        ],
        "face",
    ));
    let wing = along_x(&wing, -xw, xw, "wing")?;
    let (xc, yc, ra) = (2.5 * IN, -2. * IN, 5. * IN);
    let ya = yc + (ra * ra - xc * xc).sqrt();
    let core = Profile::outline(vec![
        NamedSegment::line(p(-xc, -45.), p(xc, -45.), "inner"),
        NamedSegment::line(p(xc, -45.), p(xc, ya), "side"),
        arc_to(p(0., yc), p(xc, ya), p(-xc, ya), true, "arc"),
        NamedSegment::line(p(-xc, ya), p(-xc, -45.), "side"),
    ]);
    let core = extrude(&core, &at([0., 0., 108.]), 210., "core").map_err(e)?;
    let above = block(&at([-150., -150., top]), Vec3::new(300., 300., 100.), "top").map_err(e)?;
    let blk = difference(&union(&wing, &core).map_err(e)?, &above).map_err(e)?;
    let mut body = union(&body, &blk).map_err(e)?;
    // the wing's foot rounds, its front and back, then its ends, each carried on past the wing's
    // corners and trimmed where it meets the next
    body = fillet(&body, &[("turn.hub_top", "wing.face")], R, "foot").map_err(e)?;
    let ends = [("turn.hub_top", "wing.start"), ("turn.hub_top", "wing.end")];
    body = fillet(&body, &ends, R, "foot").map_err(e)?;
    // Workaround: springrep refuses the core's foot rounds as fillets ("fillets that meet at a
    // vertex other than as mirror images on one plane" where its side meets its arc, in one
    // fillet; "a blend whose edge meets the face it ends on at a glancing angle" for the arc after
    // the sides, and "a blend whose edge ends where more than one other face, or a face other than
    // a plane, cylinder or cone, meets it" for the sides after the arc). So their material is
    // built from their sections: behind each wall the section of its round, swept along the wall
    // (turned, for the arc), and taken in common: so each round is carried on past a convex corner
    // and trimmed where it meets the next, and at the wing's concave corners with the core the
    // wing's back round and the core's sides run on into each other.
    let (t0, t1) = (-150., 150.);
    // behind the wall x = `x`, the material on the axis' side
    let behind_side = |x: f64| -> Result<Brep, String> {
        let sx = x.signum();
        let f = frame([0., -sx * t1, 0.], [0., sx, 0.], [-sx, 0., 0.])?;
        extrude(&foot_section(-sx * x, 0., 200., 1.), &f, t1 - t0, "foot").map_err(e)
    };
    let behind_arc = foot_section(-ra, 0., ra, -1.);
    let plane = frame([0., yc, 0.], [0., -1., 0.], [1., 0., 0.])?;
    let behind_arc = revolve(&behind_arc, &plane, Vec3::new(0., yc, 0.), Vec3::Z, TAU, "foot")
        .map_err(e)?;
    let inside_wing = block(&at([-150., -45., 100.]), Vec3::new(300., 200., 60.), "foot").map_err(e)?;
    let mut core_foot = intersection(&behind_arc, &inside_wing).map_err(e)?;
    for x in [-xc, xc] {
        core_foot = intersection(&core_foot, &behind_side(x)?).map_err(e)?;
    }
    body = union(&body, &core_foot).map_err(e)?;
    // the shaft, its foot rounded
    let (rs, end, c) = (1.25 * IN, 19. * IN, 0.25 * IN);
    let shaft = turned(
        vec![
            NamedSegment::line(p(0., 270.), p(rs, 270.), "base"),
            NamedSegment::line(p(rs, 270.), p(rs, end - c), "side"),
            NamedSegment::line(p(rs, end - c), p(rs - c, end), "chamfer"),
            NamedSegment::line(p(rs - c, end), p(0., end), "end"),
            NamedSegment::line(p(0., end), p(0., 270.), "axis"),
        ],
        "shaft",
    )?;
    body = union(&body, &shaft).map_err(e)?;
    body = fillet(&body, &[("shaft.side", "top.start")], R, "neck").map_err(e)?;
    // the drills into the wings' ends, up the wing's mid-plane
    for z in [6.75 * IN, 8.125 * IN, 9.5 * IN] {
        let y = front(z) + thick / 2.;
        for sx in [1., -1.] {
            let d = drill([sx * xw, y, z], [-sx, 0., 0.], 27. / 128. * IN, 1.2 * IN)?;
            body = difference(&body, &d).map_err(e)?;
        }
    }
    Ok(body)
}

pub fn build() -> Result<Brep, String> {
    let mut body = flange_hub_and_bar()?;
    // the bore from below, its mouth chamfered 3/8
    let (rb, roof, c) = (5. * IN, 4. * IN, 0.375 * IN);
    let bore = turned(
        vec![
            NamedSegment::line(p(0., -5.), p(rb + c + 5., -5.), "mouth"),
            NamedSegment::line(p(rb + c + 5., -5.), p(rb, c), "chamfer"),
            NamedSegment::line(p(rb, c), p(rb, roof), "wall"),
            NamedSegment::line(p(rb, roof), p(0., roof), "roof"),
            NamedSegment::line(p(0., roof), p(0., -5.), "axis"),
        ],
        "bore",
    )?;
    body = difference(&body, &bore).map_err(e)?;
    // ten counterbored bolt holes on the 17.5 circle, every 30° but where the bar runs
    for k in [1, 2, 3, 4, 5, 7, 8, 9, 10, 11] {
        let a = (30. * k as f64).to_radians();
        let (x, y) = (8.75 * IN * a.cos(), 8.75 * IN * a.sin());
        let hole = cylinder(&at([x, y, -5.]), 0.375 * IN, 20., "bolt").map_err(e)?;
        let cbore = cylinder(&at([x, y, 0.5 * IN]), 0.75 * IN, 20., "cbore").map_err(e)?;
        body = difference(&body, &union(&hole, &cbore).map_err(e)?).map_err(e)?;
    }
    // the slots in the bar's ends, and the drills in their floors
    let (xs, ys, floor) = (8. * IN, 0.75 * IN, 1.8 * IN);
    for sx in [1., -1.] {
        let slot = Profile::outline(vec![
            NamedSegment::line(p(xs, -ys), p(300., -ys), "slot"),
            NamedSegment::line(p(300., -ys), p(300., ys), "slot"),
            NamedSegment::line(p(300., ys), p(xs, ys), "slot"),
            NamedSegment::arc(p(xs, 0.), ys, FRAC_PI_2, PI, "slot"),
        ]);
        let f = frame([0., 0., floor], [0., 0., 1.], [sx, 0., 0.])?;
        body = difference(&body, &extrude(&slot, &f, 20., "slot").map_err(e)?).map_err(e)?;
        for x in [xs, 9.25 * IN] {
            let d = drill([sx * x, 0., floor], [0., 0., -1.], 5. / 32. * IN, 1.2 * IN)?;
            body = difference(&body, &d).map_err(e)?;
        }
    }
    body = block_and_shaft(body)?;
    // the two characters engraved 0.08 deep in the core's +x side
    let floor = frame([2.42 * IN, 0., 0.], [1., 0., 0.], [0., 1., 0.])?;
    for glyph in [LOWER, UPPER] {
        let segs = glyph.iter().map(|g| g.segment()).collect();
        let cut = extrude(&Profile::outline(segs), &floor, 5., "engraving").map_err(e)?;
        body = difference(&body, &cut).map_err(e)?;
    }
    Ok(body)
}

/// A piece of an engraved character's outline in (y, z), in millimetres as the STEP file has it:
/// a line between two points, or an arc about a centre from one point to another, anticlockwise
/// seen from +x if the flag is set.
#[derive(Clone, Copy)]
enum G {
    Line((f64, f64), (f64, f64)),
    Arc((f64, f64), (f64, f64), (f64, f64), bool),
}

impl G {
    fn segment(self) -> NamedSegment {
        match self {
            G::Line(a, b) => NamedSegment::line(p(a.0, a.1), p(b.0, b.1), "engraving"),
            G::Arc(c, a, b, ccw) => {
                // the centre as given, set on the chord's bisector so both ends lie on the arc
                let (a, b) = (p(a.0, a.1), p(b.0, b.1));
                let mid = (a + b) * 0.5;
                let across = (b - a).perp() * (1. / (b - a).norm());
                let c = mid + across * (p(c.0, c.1) - mid).dot(across);
                arc_to(c, a, b, ccw, "engraving")
            }
        }
    }
}

/// The lower character.
const LOWER: &[G] = &[
    G::Line((31.75, 219.3443849), (31.75, 216.2418924)),
    G::Line((31.75, 216.2418924), (43.5889893, 216.2418924)),
    G::Line((43.5889893, 216.2418924), (43.5889893, 209.8326071)),
    G::Line((43.5889893, 209.8326071), (46.75, 209.8326071)),
    G::Line((46.75, 209.8326071), (46.75, 235.4358695)),
    G::Arc((42.2032770, 235.4358695), (46.75, 235.4358695), (37.6695802, 235.0919466), true),
    G::Line((37.6695802, 235.0919466), (37.6695802, 226.0401015)),
    G::Arc((36.2582868, 226.1628143), (37.6695802, 226.0401015), (34.8531769, 225.9826099), false),
    G::Line((34.8531769, 225.9826099), (34.8531769, 240.6940758)),
    G::Arc((35.9457377, 240.6940758), (34.8531769, 240.6940758), (35.9457377, 241.7866366), false),
    G::Line((35.9457377, 241.7866366), (46.75, 241.7866366)),
    G::Line((46.75, 241.7866366), (46.75, 244.9189015)),
    G::Line((46.75, 244.9189015), (35.9457377, 244.9189015)),
    G::Arc((35.9457377, 240.7231638), (35.9457377, 244.9189015), (31.75, 240.7231638), true),
    G::Line((31.75, 240.7231638), (31.75, 225.5226772)),
    G::Arc((36.2614641, 226.2411028), (31.75, 225.5226772), (40.7729282, 225.5226772), true),
    G::Line((40.7729282, 225.5226772), (40.7729282, 235.1494382)),
    G::Arc((42.1833062, 235.1494382), (40.7729282, 235.1494382), (43.5889893, 235.0344550), false),
    G::Line((43.5889893, 235.0344550), (43.5889893, 219.3443849)),
    G::Line((43.5889893, 219.3443849), (31.75, 219.3443849)),
];

/// The upper character.
const UPPER: &[G] = &[
    G::Line((31.75, 266.7), (31.75, 263.5975076)),
    G::Line((31.75, 263.5975076), (42.9934846, 263.5975076)),
    G::Arc((42.9934846, 263.0576365), (42.9934846, 263.5975076), (43.3590230, 262.6603426), false),
    G::Line((43.3590230, 262.6603426), (33.0694245, 253.1931876)),
    G::Arc((35.2671419, 250.4472223), (33.0694245, 253.1931876), (35.2671419, 246.9300804), true),
    G::Line((35.2671419, 246.9300804), (46.75, 246.9300804)),
    G::Line((46.75, 246.9300804), (46.75, 250.0623453)),
    G::Line((46.75, 250.0623453), (35.3418554, 250.0623453)),
    G::Arc((35.3071659, 250.4755335), (35.3418554, 250.0623453), (35.0256516, 250.7799635), false),
    G::Line((35.0256516, 250.7799635), (46.1260780, 261.0448149)),
    G::Arc((43.9120917, 263.4390232), (46.1260780, 261.0448149), (43.9120917, 266.7), true),
    G::Line((43.9120917, 266.7), (31.75, 266.7)),
];
