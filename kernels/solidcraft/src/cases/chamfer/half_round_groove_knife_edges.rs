use crate::solids::*;

pub fn build() -> R<Body> {
    let b = block((0.0, 0.0, 0.0), (10.0, 10.0, 30.0))?;
    // the groove's cylinder runs 1 past both ends of the block
    let groove = solidcraft_kernel::cylinder(v3(5.0, -1.0, 30.0), Vec3::Y, 5.0, 12.0)?;
    let grooved = cut(&b, &groove)?;
    // both knife edges, on the walls x = 0 and x = 10 at z = 30
    solidcraft_kernel::chamfer(&grooved, &[v3(0.0, 5.0, 30.0), v3(10.0, 5.0, 30.0)], 3.0)
}
