use crate::solids::*;

/// solidcraft-kernel has no cone: the right triangle of its half section, apex at the origin,
/// drawn on a plane through its axis `d` and turned about that axis
fn cone(d: Vec3, r: f64, h: f64) -> R<Body> {
    let bad = || KernelError::Failed("the cone's axis has no length".into());
    let y = d.normalized().ok_or_else(bad)?;
    let x = Vec3::Z.cross(y).normalized().ok_or_else(bad)?;
    let section = Plane { origin: Vec3::ZERO, x, y };
    let half = polygon(&[(0.0, 0.0), (r, h), (0.0, h)]);
    one(solidcraft_kernel::revolve(&section, &[half], Vec2::ZERO, Vec2::Y, std::f64::consts::TAU)?)
}

pub fn build() -> R<Body> {
    let block = block((-10.0, -10.0, -4.0), (10.0, 10.0, 0.0))?;
    union(&block, &cone(v3(1.0, 0.3, 3.0), 3.0, 3.0)?)
}
