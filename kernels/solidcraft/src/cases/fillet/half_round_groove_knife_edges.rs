use crate::solids::*;

pub fn build() -> R<Body> {
    let block = block((0.0, 0.0, 0.0), (10.0, 10.0, 30.0))?;
    // the cylinder of radius 5 about x = 5, z = 30 along y, through both ends
    let groove = solidcraft_kernel::cylinder(v3(5.0, -1.0, 30.0), Vec3::Y, 5.0, 12.0)?;
    let grooved = cut(&block, &groove)?;
    // the two knife edges, where the groove meets the walls x = 0 and x = 10 along z = 30
    solidcraft_kernel::fillet(&grooved, &[v3(0.0, 5.0, 30.0), v3(10.0, 5.0, 30.0)], 3.0)
}
