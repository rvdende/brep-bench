//! NIST CTC-01, as Aetheris reconstructed it: a dog-bone plate 50 thick (z −50 to 0), two
//! 150 × 450 ends with R50 corners joined by a 500 × 250 bridge through R25 waists, its back-right
//! corner cut at 45°, two R10-tipped 60° V-notches in the front edge and two 85 × 25 slot notches
//! with R10 floor corners in the back; a lug under each end where it overhangs the bridge (z −100
//! to −50), its root rounded R10; a hexagonal boss 100 across flats on top, 50 high, its top rim
//! chamfered 5 and its foot rounded R5; an obround slot and a rounded window through the ends,
//! four Ø25 bolt holes, four Ø35 holes through the lugs, and two Ø20 drills 45 deep with 118°
//! points into the front face.
use std::f64::consts::{FRAC_PI_2, PI};

use springrep::blend::{EdgeName, chamfer, fillet, fillet_named};
use springrep::boolean::{difference, union};
use springrep::math::Vec2;
use springrep::primitive::{cone, cylinder};
use springrep::profile::{NamedSegment, Profile};
use springrep::sweep::extrude;
use springrep::topo::Brep;

use crate::shared::{arc_to, at, e, frame};

/// A piece of an outline given by its ends: a line, or an arc about a centre (anticlockwise if
/// `ccw`), so an outline can be mirrored.
#[derive(Clone, Copy)]
enum Piece {
    Line(Vec2, Vec2),
    Arc(Vec2, Vec2, Vec2, bool),
}

fn p(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

/// The outline of `pieces`, each with its name, mirrored by the signs `sx`, `sy` and kept
/// anticlockwise.
fn outline(pieces: &[(Piece, &str)], sx: f64, sy: f64) -> Profile {
    let m = |v: Vec2| p(sx * v.x, sy * v.y);
    let flip = sx * sy < 0.0;
    let mut segs: Vec<NamedSegment> = pieces
        .iter()
        .map(|&(piece, name)| match piece {
            Piece::Line(a, b) if flip => NamedSegment::line(m(b), m(a), name),
            Piece::Line(a, b) => NamedSegment::line(m(a), m(b), name),
            Piece::Arc(c, a, b, ccw) if flip => arc_to(m(c), m(b), m(a), ccw, name),
            Piece::Arc(c, a, b, ccw) => arc_to(m(c), m(a), m(b), ccw, name),
        })
        .collect();
    if flip {
        segs.reverse();
    }
    Profile::outline(segs)
}

/// The plate's outline, anticlockwise from the left end's outer side, the notches and the R25
/// waists in place.
fn plate_outline() -> Profile {
    use Piece::{Arc, Line};
    let mut o: Vec<(Piece, &str)> = vec![
        (Line(p(-400., 175.), p(-400., -175.)), "rim"),
        (
            Arc(p(-350., -175.), p(-400., -175.), p(-350., -225.), true),
            "rim",
        ),
        (Line(p(-350., -225.), p(-300., -225.)), "rim"),
        (
            Arc(p(-300., -175.), p(-300., -225.), p(-250., -175.), true),
            "rim",
        ),
        (Line(p(-250., -175.), p(-250., -150.)), "inner"),
        (
            Arc(p(-225., -150.), p(-250., -150.), p(-225., -125.), false),
            "waist",
        ),
    ];
    // the front, y = −125, with a V-notch about x = ∓110: flanks at 60° to the edge, tangent to
    // the R10 tip about (x, −95) 35 in
    let (run, tip) = (
        35. / 60f64.to_radians().tan(),
        10. * 30f64.to_radians().cos(),
    );
    let mut x0 = -225.;
    for xc in [-110., 110.] {
        o.push((Line(p(x0, -125.), p(xc - tip - run, -125.)), "front"));
        o.push((Line(p(xc - tip - run, -125.), p(xc - tip, -90.)), "notch"));
        o.push((
            Arc(p(xc, -95.), p(xc - tip, -90.), p(xc + tip, -90.), false),
            "notch",
        ));
        o.push((Line(p(xc + tip, -90.), p(xc + tip + run, -125.)), "notch"));
        x0 = xc + tip + run;
    }
    o.push((Line(p(x0, -125.), p(225., -125.)), "front"));
    o.extend([
        (
            Arc(p(225., -150.), p(225., -125.), p(250., -150.), false),
            "waist",
        ),
        (Line(p(250., -150.), p(250., -175.)), "inner"),
        (
            Arc(p(300., -175.), p(250., -175.), p(300., -225.), true),
            "rim",
        ),
        (Line(p(300., -225.), p(350., -225.)), "rim"),
        (
            Arc(p(350., -175.), p(350., -225.), p(400., -175.), true),
            "rim",
        ),
        (Line(p(400., -175.), p(400., 175.)), "rim"),
        (Line(p(400., 175.), p(350., 225.)), "rim"),
        (Line(p(350., 225.), p(300., 225.)), "rim"),
        (
            Arc(p(300., 175.), p(300., 225.), p(250., 175.), true),
            "rim",
        ),
        (Line(p(250., 175.), p(250., 150.)), "inner"),
        (
            Arc(p(225., 150.), p(250., 150.), p(225., 125.), false),
            "waist",
        ),
    ]);
    // the back, y = 125, with a slot notch about x = ±150: 85 wide, its walls 15 deep, then R10
    // corners down to the floor 25 in
    let mut x0 = 225.;
    for xc in [150., -150.] {
        let (a, b) = (xc + 42.5, xc - 42.5);
        o.extend([
            (Line(p(x0, 125.), p(a, 125.)), "back"),
            (Line(p(a, 125.), p(a, 110.)), "notch"),
            (
                Arc(p(a - 10., 110.), p(a, 110.), p(a - 10., 100.), false),
                "notch",
            ),
            (Line(p(a - 10., 100.), p(b + 10., 100.)), "notch"),
            (
                Arc(p(b + 10., 110.), p(b + 10., 100.), p(b, 110.), false),
                "notch",
            ),
            (Line(p(b, 110.), p(b, 125.)), "notch"),
        ]);
        x0 = b;
    }
    o.extend([
        (Line(p(x0, 125.), p(-225., 125.)), "back"),
        (
            Arc(p(-225., 150.), p(-225., 125.), p(-250., 150.), false),
            "waist",
        ),
        (Line(p(-250., 150.), p(-250., 175.)), "inner"),
        (
            Arc(p(-300., 175.), p(-250., 175.), p(-300., 225.), true),
            "rim",
        ),
        (Line(p(-300., 225.), p(-350., 225.)), "rim"),
        (
            Arc(p(-350., 175.), p(-350., 225.), p(-400., 175.), true),
            "rim",
        ),
    ]);
    outline(&o, 1., 1.)
}

/// The back-left lug's outline, traced from the left end's own, mirrored by `sx`, `sy`.
fn end_lug(sx: f64, sy: f64) -> Profile {
    use Piece::{Arc, Line};
    let o = [
        (Line(p(-250., 125.), p(-250., 175.)), "inner"),
        (
            Arc(p(-300., 175.), p(-250., 175.), p(-300., 225.), true),
            "rim",
        ),
        (Line(p(-300., 225.), p(-350., 225.)), "rim"),
        (
            Arc(p(-350., 175.), p(-350., 225.), p(-400., 175.), true),
            "rim",
        ),
        (Line(p(-400., 175.), p(-400., 125.)), "rim"),
        (Line(p(-400., 125.), p(-250., 125.)), "cut"),
    ];
    outline(&o, sx, sy)
}

/// The back-right lug's outline: the right end's corner there is the 45° chamfer.
fn chamfered_lug() -> Profile {
    use Piece::{Arc, Line};
    let o = [
        (Line(p(250., 125.), p(400., 125.)), "cut"),
        (Line(p(400., 125.), p(400., 175.)), "rim"),
        (Line(p(400., 175.), p(350., 225.)), "rim"),
        (Line(p(350., 225.), p(300., 225.)), "rim"),
        (
            Arc(p(300., 175.), p(300., 225.), p(250., 175.), true),
            "rim",
        ),
        (Line(p(250., 175.), p(250., 125.)), "inner"),
    ];
    outline(&o, 1., 1.)
}

pub fn build() -> Result<Brep, String> {
    let mut body = extrude(&plate_outline(), &at([0., 0., -50.]), 50., "plate").map_err(e)?;
    let lugs = [
        end_lug(1., 1.),
        end_lug(1., -1.),
        end_lug(-1., -1.),
        chamfered_lug(),
    ];
    for lug in &lugs {
        let pad = extrude(lug, &at([0., 0., -100.]), 50., "lug").map_err(e)?;
        body = union(&body, &pad).map_err(e)?;
    }
    // the hexagonal boss, its flats at x = ±50
    let r = 100. / 3f64.sqrt();
    let hex: Vec<Vec2> = (0..6)
        .map(|k| {
            let a = FRAC_PI_2 + PI / 3. * k as f64;
            p(r * a.cos(), r * a.sin())
        })
        .collect();
    let hex = Profile::polygon(&hex, &["side"; 6]);
    let boss = extrude(&hex, &at([0., 0., 0.]), 50., "hex").map_err(e)?;
    body = union(&body, &boss).map_err(e)?;
    // the obround slot and the window, through the ends
    let obround = Profile::outline(vec![
        NamedSegment::line(p(-325., -20.), p(-245., -20.), "slot"),
        NamedSegment::arc(p(-245., 0.), 20., -FRAC_PI_2, PI, "slot"),
        NamedSegment::line(p(-245., 20.), p(-325., 20.), "slot"),
        NamedSegment::arc(p(-325., 0.), 20., FRAC_PI_2, PI, "slot"),
    ]);
    let window = Profile::outline(vec![
        NamedSegment::line(p(245., -25.), p(325., -25.), "window"),
        NamedSegment::arc(p(325., -15.), 10., -FRAC_PI_2, FRAC_PI_2, "window"),
        NamedSegment::line(p(335., -15.), p(335., 15.), "window"),
        NamedSegment::arc(p(325., 15.), 10., 0., FRAC_PI_2, "window"),
        NamedSegment::line(p(325., 25.), p(245., 25.), "window"),
        NamedSegment::arc(p(245., 15.), 10., FRAC_PI_2, FRAC_PI_2, "window"),
        NamedSegment::line(p(235., 15.), p(235., -15.), "window"),
        NamedSegment::arc(p(245., -15.), 10., PI, FRAC_PI_2, "window"),
    ]);
    for cut in [obround, window] {
        let tool = extrude(&cut, &at([0., 0., -60.]), 70., "pocket").map_err(e)?;
        body = difference(&body, &tool).map_err(e)?;
    }
    // the bolt holes and the lug holes, mirrored across both centre planes
    const QUADRANTS: [(f64, f64); 4] = [(-1., 1.), (1., 1.), (-1., -1.), (1., -1.)];
    for (x, y, d) in [(160., 45., 25.), (325., 175., 35.)] {
        for (sx, sy) in QUADRANTS {
            let hole = cylinder(&at([sx * x, sy * y, -110.]), d / 2., 120., "hole").map_err(e)?;
            body = difference(&body, &hole).map_err(e)?;
        }
    }
    // the side drills, in from the front at x = ±30, 25 down: 45 at full diameter, then the 118°
    // point
    let point = 10. / 59f64.to_radians().tan();
    for x in [30., -30.] {
        let bore = frame([x, -130., -25.], [0., 1., 0.], [1., 0., 0.])?;
        let drill = cylinder(&bore, 10., 50., "drill").map_err(e)?;
        let tip = frame([x, -80., -25.], [0., 1., 0.], [1., 0., 0.])?;
        let drill = union(&drill, &cone(&tip, 10., 0., point, "drill").map_err(e)?).map_err(e)?;
        body = difference(&body, &drill).map_err(e)?;
    }
    body = chamfer(&body, &[("hex.end", "hex.side")], 5., "hex_top").map_err(e)?;
    body = fillet(&body, &[("hex.side", "plate.end")], 5., "hex_foot").map_err(e)?;
    // the lug roots: only where the lugs' own faces meet the underside, not the plate's back and
    // front edges on the same planes
    let roots = ["lug.cut", "lug.inner"].map(|a| EdgeName {
        a,
        b: "plate.start",
        exact: true,
    });
    body = fillet_named(&body, &roots, 10., "lug_root").map_err(e)?;
    Ok(body)
}
