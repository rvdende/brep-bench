use crate::solids::*;

pub fn build() -> R<Body> {
    let a = solidcraft_kernel::cylinder(v3(-7.0, 0.0, 0.0), Vec3::X, 3.5, 14.0)?;
    let b = solidcraft_kernel::cylinder(v3(0.0, -7.0, 0.0002), Vec3::Y, 3.5, 14.0)?;
    common(&a, &b)
}
