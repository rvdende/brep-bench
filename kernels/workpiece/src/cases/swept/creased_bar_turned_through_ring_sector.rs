//! A curved block grooved by a bar drafted both ways from the plane its section is drawn in, as a
//! tool forged or cast from a parting line is, turned past the block.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let (s20, c20) = 20.0_f64.to_radians().sin_cos();
    let (u, v, n) = (
        Point3::X,
        Point3::new(0.0, c20, -s20),
        Point3::new(0.0, s20, c20),
    );
    // The rectangle 10 ≤ a ≤ 13, |b| ≤ 2 carried 4 either way along n,
    // its four sides drafted 2° inward both ways from its plane.
    let straight = box_along(s, u * 11.5, [u, v, n], [1.5, 2.0, 4.0])?;
    let sides = faces_at(&straight, |p| {
        near((p.dot(u) - 11.5).abs(), 1.5) || near(p.dot(v).abs(), 2.0)
    });
    let bar = done(drafted(
        &straight,
        &sides,
        n,
        Point3::ZERO,
        2.0_f64.to_radians(),
        true,
    ))?;
    let groove = swung(&bar, -140.0, 140.0, "groove")?;
    apply(Op::Cut, &sector, &groove)
}
