//! A block, the box from (−8, −8, −8) to (8, 8, 0), with a hole bored into its top by a ring pushed
//! straight down into it at a lean, stopping wholly inside it.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::Motion;

pub fn build(s: &mut Scene) -> Built {
    leaning_ring(s, 35.0)
}

/// The block with what the ring leaning `lean` degrees toward +x passes through pushed down by 8
/// cut from it.
pub fn leaning_ring(s: &mut Scene, lean: f64) -> Built {
    let block = block(s, [-8.0; 3], [8.0, 8.0, 0.0])?;
    let (sin, cos) = lean.to_radians().sin_cos();
    let axis = Point3::new(sin, 0.0, cos);
    let ring = setup(s.turned(
        [0.0, 0.0, 4.0],
        DQuat::from_rotation_arc(Point3::Y, axis),
        &[],
        Some(([3.0, 0.0], 1.0)),
        None,
    ))?;
    let push = Motion::Slide { by: Point3::new(0.0, 0.0, -8.0) };
    let hole = swept_whole(&ring, &push, "hole")?;
    apply(Op::Cut, &block, &hole)
}
