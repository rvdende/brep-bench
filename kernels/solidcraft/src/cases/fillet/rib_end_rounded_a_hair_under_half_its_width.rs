use crate::solids::*;

pub fn build() -> R<Body> {
    let rib = block((0.0, 0.0, 0.0), (4.0, 8.0, 5.0))?;
    // the two upright edges of the end face y = 8, at their midpoints, 5e-8 under half the width
    solidcraft_kernel::fillet(&rib, &[v3(0.0, 8.0, 2.5), v3(4.0, 8.0, 2.5)], 1.99999995)
}
