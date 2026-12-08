use crate::solids::*;

/// The bar on the foot from (−a, −b) to (a, b), 40 high, its four walls drafted 2° in about its
/// foot as they rise, and every one of its twelve edges rounded to 8.
fn bar(a: f64, b: f64) -> R<Body> {
    let (h, r) = (40.0, 8.0);
    let foot = block((-a, -b, 0.0), (a, b, h))?;
    let walls = [v3(0.0, -b, h / 2.0), v3(a, 0.0, h / 2.0), v3(0.0, b, h / 2.0), v3(-a, 0.0, h / 2.0)];
    let drafted = solidcraft_kernel::draft(&foot, &walls, &Plane::XY, Vec3::Z, 2f64.to_radians())?;
    // the walls stand in by z tan 2° at height z: the middle of each edge
    let inset = |z: f64| z * 2f64.to_radians().tan();
    let mut edges = Vec::new();
    for z in [0.0, h] {
        let (x, y) = (a - inset(z), b - inset(z));
        edges.extend([v3(0.0, -y, z), v3(x, 0.0, z), v3(0.0, y, z), v3(-x, 0.0, z)]);
    }
    let (x, y) = (a - inset(h / 2.0), b - inset(h / 2.0));
    edges.extend([v3(-x, -y, h / 2.0), v3(x, -y, h / 2.0), v3(x, y, h / 2.0), v3(-x, y, h / 2.0)]);
    solidcraft_kernel::fillet(&drafted, &edges, r)
}

pub fn build() -> R<Body> {
    let cross = union(&bar(60.0, 20.0)?, &bar(20.0, 60.0)?)?;
    // each inside corner's crease, picked at mid-height and followed tangentially on between the
    // rounds to the top and the bottom
    let c = 20.0 - 20.0 * 2f64.to_radians().tan();
    let mut creases = Vec::new();
    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        creases.extend(solidcraft_kernel::tangent_chain(&cross, &[v3(sx * c, sy * c, 20.0)])?);
    }
    solidcraft_kernel::fillet(&cross, &creases, 8.0)
}
