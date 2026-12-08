use crate::solids::*;

pub fn build() -> R<Body> {
    let a = solidcraft_kernel::cylinder(v3(-13.0, 0.0, 0.0), Vec3::X, 2.0, 26.0)?;
    let b = solidcraft_kernel::cylinder(v3(0.0, -13.0, 7.499995), Vec3::Y, 5.5, 26.0)?;
    union(&a, &b)
}
