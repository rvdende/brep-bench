//! A cross of two drafted bars, each rounded all over to radius 8 (shrunk by 8 and grown again),
//! united; its four inside creases, where the bars' walls and then their rounds meet, rounded to
//! radius 8 in one operation.
use crate::bench::edges;
use kentron::geometry::ParametricCurve;
use crate::shared::draft::outline_drafted;
use crate::Refusal;
use kentron::offset::{self, Join};
use kentron::topology::{Model, Shape};
use kentron::{blend, boolean};

fn bar(m: &mut Model, half_x: f64, half_y: f64) -> Result<Shape, Refusal> {
    let outline = [(-half_x, -half_y), (half_x, -half_y), (half_x, half_y), (-half_x, half_y)];
    let sharp = outline_drafted(m, &outline, 40.0, 2.0)?;
    let shrunk = offset::shape(m, sharp, -8.0, Join::Arc)?;
    Ok(offset::shape(m, shrunk, 8.0, Join::Arc)?)
}

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let a = bar(m, 60.0, 20.0)?;
    let b = bar(m, 20.0, 60.0)?;
    let cross = boolean::union(m, a, b)?;
    let creases: Vec<Shape> = edges(m, cross)
        .into_iter()
        .filter(|&e| {
            let Some((curve, t0, t1)) = m.edge_curve(e) else { return false };
            let q = curve.point(0.5 * (t0 + t1));
            (q.x.abs() - q.y.abs()).abs() < 1e-6 && q.x.abs() > 1.0
        })
        .collect();
    if creases.is_empty() {
        return Err("no creases found".into());
    }
    eprintln!("creases: {}", creases.len());
    Ok(blend::fillet(m, cross, &creases, 8.0)?)
}
