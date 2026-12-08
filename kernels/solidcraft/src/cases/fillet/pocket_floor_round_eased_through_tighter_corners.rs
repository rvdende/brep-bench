//! SolidCraft's variable round (`fillet_variable_points`) takes one straight edge, and its round
//! along a tangent chain (`fillet_variable_spline_chain`) no closed chain, so the floor's rim is
//! rounded as a user does it: each side with its own law, 4 at its ends to 6 at its middle,
//! straight between, then the four corners' quarter circles to their own 4.
use crate::solids::*;
use solidcore_record::Seg2;
use std::f64::consts::{FRAC_PI_2, PI};

pub fn build() -> R<Body> {
    let line = |a: (f64, f64), b: (f64, f64)| Seg2::Line { a: v2(a.0, a.1), b: v2(b.0, b.1) };
    let arc = |c: (f64, f64), start: f64| Seg2::Arc { center: v2(c.0, c.1), radius: 4.0, start, sweep: FRAC_PI_2 };
    // the square from (−25, −25) to (25, 25), its corners rounded to 4
    let outline = Loop2 {
        segs: vec![
            line((-21.0, -25.0), (21.0, -25.0)),
            arc((21.0, -21.0), -FRAC_PI_2),
            line((25.0, -21.0), (25.0, 21.0)),
            arc((21.0, 21.0), 0.0),
            line((21.0, 25.0), (-21.0, 25.0)),
            arc((-21.0, 21.0), FRAC_PI_2),
            line((-25.0, 21.0), (-25.0, -21.0)),
            arc((-21.0, -21.0), PI),
        ],
    };
    let block = block((-40.0, -40.0, 0.0), (40.0, 40.0, 16.0))?;
    // cut from the floor z = 6 out past the top
    let pocket = extrude(&Plane::XY, Region2 { outer: outline, holes: vec![] }, 6.0, 17.0)?;
    let mut body = cut(&block, &pocket)?;
    // each side's floor edge, by its middle and one end: 4 at the ends, 6 at the middle
    let law = [(0.0, 4.0), (0.5, 6.0), (1.0, 4.0)];
    for (middle, end) in [
        (v3(0.0, -25.0, 6.0), v3(-21.0, -25.0, 6.0)),
        (v3(25.0, 0.0, 6.0), v3(25.0, -21.0, 6.0)),
        (v3(0.0, 25.0, 6.0), v3(21.0, 25.0, 6.0)),
        (v3(-25.0, 0.0, 6.0), v3(-25.0, 21.0, 6.0)),
    ] {
        body = solidcraft_kernel::fillet_variable_points(&body, middle, end, &law, false)?;
    }
    // the corners' floor edges, by the middle of each quarter circle, to the corners' own 4
    let d = 4.0 * std::f64::consts::FRAC_1_SQRT_2;
    let corners = [(21.0, -21.0), (21.0, 21.0), (-21.0, 21.0), (-21.0, -21.0)]
        .map(|(x, y): (f64, f64)| v3(x + d * x.signum(), y + d * y.signum(), 6.0));
    solidcraft_kernel::fillet(&body, &corners, 4.0)
}
