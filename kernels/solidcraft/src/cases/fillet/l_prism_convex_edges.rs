use crate::solids::*;

pub fn build() -> R<Body> {
    let l = polygon(&[(0.0, 0.0), (9.0, 0.0), (9.0, 3.0), (3.0, 3.0), (3.0, 7.0), (0.0, 7.0)]);
    let prism = extrude(&Plane::XY, l, 0.0, 5.0)?;
    // the five convex upright edges at mid-height (the concave one at (3, 3) left out)
    let mut edges: Vec<Vec3> =
        [(0.0, 0.0), (9.0, 0.0), (9.0, 3.0), (3.0, 7.0), (0.0, 7.0)].map(|(x, y)| v3(x, y, 2.5)).to_vec();
    // the middle of each side's edge on the bottom and on the top
    for z in [0.0, 5.0] {
        edges.extend([(4.5, 0.0), (9.0, 1.5), (6.0, 3.0), (3.0, 5.0), (1.5, 7.0), (0.0, 3.5)].map(|(x, y)| v3(x, y, z)));
    }
    solidcraft_kernel::fillet(&prism, &edges, 1.0)
}
