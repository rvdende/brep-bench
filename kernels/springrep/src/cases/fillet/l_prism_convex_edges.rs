//! The prism from z = 0 to 5 on the L (0, 0), (9, 0), (9, 3), (3, 3), (3, 7), (0, 7), every edge
//! but its one concave edge, the upright through (3, 3), rounded to radius 1 in one operation.
use springrep::blend::{EdgeName, fillet_edges};
use springrep::math::Vec2;
use springrep::pick::edges_named;
use springrep::profile::Profile;
use springrep::sweep::extrude;
use springrep::topo::{Brep, EdgeId};

use crate::shared::{at, e};

pub fn build() -> Result<Brep, String> {
    let outline = [(0., 0.), (9., 0.), (9., 3.), (3., 3.), (3., 7.), (0., 7.)]
        .map(|(x, y)| Vec2::new(x, y));
    let section = Profile::polygon(&outline, &["s0", "s1", "s2", "s3", "s4", "s5"]);
    let prism = extrude(&section, &at([0., 0., 0.]), 5., "l").map_err(e)?;
    // the side from (9, 3) to (3, 3) meets the side from (3, 3) to (3, 7) in the concave edge
    let inside = EdgeName { a: "l.s2", b: "l.s3", exact: true };
    let [inside] = edges_named(&prism, &inside).map_err(e)?[..] else {
        return Err("the two inner sides meet in more than one edge".into());
    };
    let convex: Vec<EdgeId> = prism.edge_ids().filter(|&id| id != inside).collect();
    fillet_edges(&prism, &convex, 1., "round").map_err(e)
}
