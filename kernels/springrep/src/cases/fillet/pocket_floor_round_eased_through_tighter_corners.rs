//! A block (−40, −40, 0)–(40, 40, 16) with a pocket cut down to z = 6, the square from (−25, −25)
//! to (25, 25) with its corners rounded to radius 4; the rim of the pocket's floor rounded,
//! filling, with a radius of 6 at the middle of each side falling linearly to the corners' own 4 at
//! each end of the side, and 4 round each corner.
//!
//! springrep has no round whose radius varies along a tangent chain: its variable round
//! (`fillet_variable_section`) takes one edge and refuses one ending on a curved face ("a section
//! blend whose edge ends on a face that is not flat"), as each side's edge does on the corners'
//! quarter cylinders; and the side's two halves, drawn as two segments, are one edge once the
//! pocket is cut. So the whole rim is rounded to the corners' 4 first, which gives each corner its
//! eighth of a ball, and each half side's wider round is then added on: an L-shaped bar standing
//! in the wall and floor along that half side, its inside edge rounded by `fillet_variable_section`
//! from 6 at the side's middle to 4 at the seam with the corner, filling, and the bar joined to
//! the block. Its section at the seam is the corner round's own, and the bar's legs lie within
//! the block, so only the wider round shows.
use std::f64::consts::FRAC_PI_2;

use springrep::blend::{EdgeName, fillet, fillet_variable_section};
use springrep::boolean::{difference, union};
use springrep::math::{Frame, Vec2, Vec3};
use springrep::pick::edges_named;
use springrep::primitive::block;
use springrep::profile::{NamedSegment, Profile};
use springrep::sweep::extrude;
use springrep::topo::Brep;

use crate::shared::{at, e};

pub fn build() -> Result<Brep, String> {
    let body = block(&at([-40., -40., 0.]), Vec3::new(80., 80., 16.), "block").map_err(e)?;
    let p = |x: f64, y: f64| Vec2::new(x, y);
    let outline = Profile::outline(vec![
        NamedSegment::line(p(-21., -25.), p(21., -25.), "wall"),
        NamedSegment::arc(p(21., -21.), 4., -FRAC_PI_2, FRAC_PI_2, "corner"),
        NamedSegment::line(p(25., -21.), p(25., 21.), "wall"),
        NamedSegment::arc(p(21., 21.), 4., 0., FRAC_PI_2, "corner"),
        NamedSegment::line(p(21., 25.), p(-21., 25.), "wall"),
        NamedSegment::arc(p(-21., 21.), 4., FRAC_PI_2, FRAC_PI_2, "corner"),
        NamedSegment::line(p(-25., 21.), p(-25., -21.), "wall"),
        NamedSegment::arc(p(-21., -21.), 4., 2. * FRAC_PI_2, FRAC_PI_2, "corner"),
    ]);
    // the pocket from its floor up past the block's top
    let pocket = extrude(&outline, &at([0., 0., 6.]), 11., "pocket").map_err(e)?;
    let body = difference(&body, &pocket).map_err(e)?;
    // the whole rim at the corners' 4, one edge picking the tangent chain
    let mut body = fillet(&body, &[("pocket.start", "pocket.wall")], 4., "round").map_err(e)?;
    // the L's section, across the wall (u, from the wall into the pocket) and up (v, from the
    // floor): legs 2 thick behind the wall and under the floor, reaching past the round's widest
    let section = Profile::polygon(
        &[p(-2., -2.), p(10., -2.), p(10., 0.), p(0., 0.), p(0., 10.), p(-2., 10.)],
        &["bottom", "end", "ledge", "wall", "top", "back"],
    );
    // each side by the direction n from its wall into the pocket; the side runs along d = n × z,
    // the direction in which the section's u and v are n and z
    for (k, n) in [[0., 1.], [-1., 0.], [0., -1.], [1., 0.]].into_iter().enumerate() {
        let n = Vec3::new(n[0], n[1], 0.);
        let d = n.cross(Vec3::Z);
        let middle = n * -25. + Vec3::Z * 6.;
        // the half from the middle on, then the half up to it
        for (h, start) in [middle, middle - d * 21.].into_iter().enumerate() {
            let name = format!("ease_{k}_{h}");
            let frame = Frame::new(start, d, n).map_err(e)?;
            let ell = extrude(&section, &frame, 21., &name).map_err(e)?;
            let (a, b) = (format!("{name}.ledge"), format!("{name}.wall"));
            let edge = EdgeName { a: &a, b: &b, exact: true };
            let [edge] = edges_named(&ell, &edge).map_err(e)?[..] else {
                return Err("the ledge and the wall meet in more than one edge".into());
            };
            // 6 at the side's middle, 4 at the seam with the corner
            let bar = fillet_variable_section(&ell, edge, middle, 6., 4., "round").map_err(e)?;
            body = union(&body, &bar).map_err(e)?;
        }
    }
    Ok(body)
}
