//! The tugboat that 3D printers are tested with: #3DBenchy, from its designer's own CAD file, now
//! in the public domain. It is a reference shape, not a description: the solid is the one in
//! `benchy.step.gz` (beside this file), one closed B-rep of 1385 faces (432 planes, 75 cylinders, a
//! cone, 8 tori, 2 spheres, 361 B-spline surfaces and 506 surfaces of extrusion), as it lies there:
//! its keel on the plane z = 0, its bow toward +x (from x = −29.18 at the stern to x = 30.83 at the
//! bow), symmetric about y = 0, 60 long, 31 wide and 48 high. As the harness measures it, its
//! volume is 15551.00 and its area 9432.40. It is the same solid as the single-part STL printers
//! are given (its volume within 3e-5 of the STL's).
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "not built: Workpiece has what the reference is made of (a surface from a control net, \
         a curve extruded, booleans, rounds), but a pass is the original within 2e-5: its 361 \
         B-spline nets and 506 extruded curves measured off the file, and each of its 1385 faces \
         bounded again by the operation that bounds it (the deck well, the frames round the doors \
         and windows, the wheel, the chimney, the lettering, the fillets). That remodelling has \
         not been done; a lofted likeness is graded wrong, and the reference's faces sewn in as \
         numbers would be the file taken in, not a build"
            .into(),
    ))
}
