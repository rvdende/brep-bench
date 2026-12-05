//! Two bars 120 by 40 standing 40 high on z = 0, their walls drafted 2° in as they rise (the
//! kernel's draft about the foot), every edge of each rounded to 8 by the kernel's fillet, the
//! second bar the first turned a quarter turn about z; united, and the four inside creases filled
//! with a round of 8 by the kernel's fillet. Each crease is three edges of the united cross, all
//! in a plane x = ±y: between the walls, and between the rounds of the top edges and of the bottom
//! edges; they are selected by their middles.
use crate::solids::draft::faces_at;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{boolean_operation, draft_faces, fillet_edges, make_box_brep, BooleanOperation, BooleanOptions, BrepSolid};

/// The bar with its foot from (−a, −b) to (a, b), drafted and rounded.
fn bar(a: f64, b: f64) -> Result<BrepSolid, Refusal> {
    let solid = make_box_brep(p(-a, -b, 0.0), 2.0 * a, 2.0 * b, 40.0)?;
    let sides = faces_at(&solid, &[p(0.0, -b, 20.0), p(a, 0.0, 20.0), p(0.0, b, 20.0), p(-a, 0.0, 20.0)])?;
    let drafted = draft_faces(&solid, &sides, p(0.0, 0.0, 1.0), p(0.0, 0.0, 0.0), 2f64.to_radians())?;
    // every edge by its middle: the sides of the foot and of the top (stood in by 40 tan 2°), and
    // the four uprights
    let t = 40.0 * 2f64.to_radians().tan();
    let mut edges = Vec::new();
    for (z, d) in [(0.0, 0.0), (40.0, t)] {
        edges.extend([p(0.0, -b + d, z), p(a - d, 0.0, z), p(0.0, b - d, z), p(-a + d, 0.0, z)]);
    }
    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        edges.push(p(sx * (a - t / 2.0), sy * (b - t / 2.0), 20.0));
    }
    Ok(fillet_edges(&drafted, &edges, None, 8.0, false, None)?)
}

pub fn build() -> Result<BrepSolid, Refusal> {
    let cross = boolean_operation(&bar(60.0, 20.0)?, &bar(20.0, 60.0)?, BooleanOperation::Union, &BooleanOptions::default())?;
    // the creases: every edge of the cross lying in a plane x = ±y (sampled at five points)
    let mut creases = Vec::new();
    for e in cross.edges.iter().filter(|e| !e.degenerate) {
        let at = |k: f64| e.curve.evaluate(e.t0 + (e.t1 - e.t0) * k).map_err(Refusal::from);
        let points = [at(0.0)?, at(0.25)?, at(0.5)?, at(0.75)?, at(1.0)?];
        if points.iter().all(|q| (q.x.abs() - q.y.abs()).abs() < 1e-6 && q.x.abs() > 1.0) {
            creases.push(points[2]);
        }
    }
    if creases.len() != 12 {
        return Err(Refusal::from(format!("the cross has {} crease edges, not 12", creases.len())));
    }
    Ok(fillet_edges(&cross, &creases, None, 8.0, false, None)?)
}
