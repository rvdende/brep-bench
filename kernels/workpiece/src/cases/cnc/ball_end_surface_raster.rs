//! A plate whose top is finished into a free-form surface by a ball-end mill in raster passes, as a
//! three-axis CAM program does it: the surface sampled along each pass and the tip run straight
//! from point to point. The fourth of the machining cases (`cnc/`): its moves are no longer level,
//! so what the mill sweeps is aslant, and its 944 moves overlap their neighbours across and along
//! the passes, leaving the scallops a ball-end mill leaves between passes. It has no closed form.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "the kernel's sweep of a solid (workpiece_shape::moved) does not follow a contour that \
         passes a hair from a pole of the face it crosses, as the great circle of the ball-end \
         mill slid a little downhill does past the ball's tip; and joining 944 overlapping sweeps \
         by booleans, at about a second each, is beyond the time a case is given"
            .into(),
    ))
}
