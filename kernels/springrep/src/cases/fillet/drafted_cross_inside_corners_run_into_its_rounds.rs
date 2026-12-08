//! A cross of two bars standing on z = 0, each 40 high with its four walls drafted 2° in about its
//! foot, one on the rectangle from (−60, −20) to (60, 20) and the other on the rectangle from
//! (−20, −60) to (20, 60), every edge of each rounded to radius 8, united; the four inside creases
//! rounded to radius 8 in one operation. Each crease lies in a plane x = ±y and runs as a chain of
//! three edges, between the two bars' walls and on between their bottom and top rounds to the
//! bottom and top faces, and the fill is rolled along the whole chain.
use springrep::blend::fillet_edges;
use springrep::boolean::union;
use springrep::math::Vec3;
use springrep::pick::convex_edges;
use springrep::primitive::block;
use springrep::topo::{Brep, EdgeId};

use crate::shared::draft::draft_up;
use crate::shared::{at, e};

/// The bar on the rectangle from (−`a`, −`b`) to (`a`, `b`), 40 high, its walls leaning 2° in as
/// they rise and every edge rounded to 8.
fn bar(a: f64, b: f64, name: &str) -> Result<Brep, String> {
    let sharp = block(&at([-a, -b, 0.]), Vec3::new(2. * a, 2. * b, 40.), name).map_err(e)?;
    let walls = ["u_min", "u_max", "v_min", "v_max"].map(|w| format!("{name}.{w}"));
    let walls: Vec<&str> = walls.iter().map(String::as_str).collect();
    let drafted = draft_up(&sharp, &walls, 0., 2.)?;
    let edges = convex_edges(&drafted).map_err(e)?;
    fillet_edges(&drafted, &edges, 8., &format!("{name}_round")).map_err(e)
}

pub fn build() -> Result<Brep, String> {
    let cross = union(&bar(60., 20., "long")?, &bar(20., 60., "wide")?).map_err(e)?;
    // the creases: every edge whose middle lies in a plane x = ±y within the crossing (the
    // convex edges where the bars' outer ends meet those planes lie farther out)
    let creases: Vec<EdgeId> = cross
        .edge_ids()
        .filter(|&k| {
            let edge = cross.edge(k);
            let Some(curve) = edge.curve.as_ref() else {
                return false;
            };
            let m = curve.eval(0.5 * (edge.range.0 + edge.range.1));
            (m.x.abs() - m.y.abs()).abs() < 1e-6 && m.x.abs() < 20.
        })
        .collect();
    if creases.len() != 12 {
        return Err(format!(
            "found {} crease edges, not 12 (three in each of four corners)",
            creases.len()
        ));
    }
    fillet_edges(&cross, &creases, 8., "fill").map_err(e)
}
