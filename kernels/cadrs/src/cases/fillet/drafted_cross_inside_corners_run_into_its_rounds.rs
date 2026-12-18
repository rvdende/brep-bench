//! A cross of two bars standing on z = 0, each 40 high with its four walls leaning 2° in as they
//! rise and every one of its twelve edges rounded to radius 8: one on the rectangle from
//! (−60, −20) to (60, 20), the other on the rectangle from (−20, −60) to (20, 60). United, they
//! cross in four inside corners, creases where a wall of one meets a wall of the other, each
//! running on between the bars' rounds to the top face and the bottom; each is filled with a
//! round of radius 8 along the whole crease.
//!
//! Each bar is a rectangle extruded, its four sides drafted 2° about its foot (cadrs's Draft),
//! its twelve edges rounded in one Fillet; the two are united, and the four creases, each picked
//! by its point halfway up (where the walls stand in by 20 tan 2°), are rounded in one Fillet,
//! which carries each round along the edges tangent to the one picked.
use crate::bench::{block, p3, union, v3};
use crate::shared::draft::{drafted, is_side};
use crate::shared::fillet::fillet;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Pick};

const HEIGHT: f64 = 40.0;
const DRAFT: f64 = 2.0;
const ROUND: f64 = 8.0;

/// The bar on the rectangle from (−`a`, −`b`) to (`a`, `b`), drafted and rounded.
fn bar(k: &mut DefaultKernel, a: f64, b: f64) -> Result<BodyId, Refusal> {
    let sharp = block(k, p3(-a, -b, 0.0), p3(a, b, HEIGHT))?;
    let sides = k.faces_where(sharp, &is_side)?;
    let leaning = drafted(k, sharp, sides, DRAFT, v3(0.0, 0.0, 1.0), p3(0.0, 0.0, 0.0))?;
    let edges = k.edges_but_seams(leaning)?;
    fillet(k, leaning, &edges, ROUND)
}

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let along_x = bar(k, 60.0, 20.0)?;
    let along_y = bar(k, 20.0, 60.0)?;
    let cross = union(k, along_x, along_y)?;
    let c = 20.0 - HEIGHT / 2.0 * DRAFT.to_radians().tan();
    let mut creases = Vec::new();
    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        creases.push(k.edge_at(cross, p3(sx * c, sy * c, HEIGHT / 2.0))?);
    }
    fillet(k, cross, &creases, ROUND)
}
