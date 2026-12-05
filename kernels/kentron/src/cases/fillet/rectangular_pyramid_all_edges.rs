//! The pyramid on the rectangle from (−10, −6, 0) to (10, 6, 0) with its apex at (0, 0, 12), all
//! eight edges rounded to radius 3/2, as the case composes it: the pyramid shrunk by 3/2, a hip
//! roof (the apex, which has no inscribed ball, split into a short ridge), grown by 3/2.
//!
//! The hip roof is built from its corners, in closed form: its base the rectangle ±a′ × ±b′ at
//! z = 3/2, its ridge along x from −x′ to x′ at z = 12 − 3√5/2. kentron's offset (`offset::shape`,
//! the arc join: a rolling ball's cylinder along each edge, its sphere at each corner) grows it.
//! (kentron's fillet, and its offset inwards, keep the apex a point there.)
use crate::bench::p;
use crate::shared::geometry::solid_of;
use crate::shared::loft::flat;
use crate::Refusal;
use kentron::offset::{self, Join};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let r = 1.5;
    let (s5, s61) = (5f64.sqrt(), 61f64.sqrt());
    let (a, b, x) = ((35.0 - s61) / 4.0, (21.0 - 3.0 * s5) / 4.0, (5.0 * s5 - s61) / 4.0);
    let ridge = 12.0 - 1.5 * s5;
    let base = [p(-a, -b, r), p(a, -b, r), p(a, b, r), p(-a, b, r)];
    let (east, west) = (p(x, 0.0, ridge), p(-x, 0.0, ridge));
    let faces = [
        flat(m, &[base[3], base[2], base[1], base[0]])?,
        flat(m, &[base[0], base[1], east, west])?,
        flat(m, &[base[1], base[2], east])?,
        flat(m, &[base[2], base[3], west, east])?,
        flat(m, &[base[3], base[0], west])?,
    ];
    let roof = solid_of(m, &faces)?;
    Ok(offset::shape(m, roof, r, Join::Arc)?)
}
