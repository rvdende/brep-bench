//! A cylinder of radius 5 on the z axis, from z = 0 to z = 10. Round the circle where its side
//! meets its top unequally: 1 in across the top and 3 down the side, with a section that is a
//! quarter ellipse.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let solid = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let rim = pick(&solid, |_, m, _| near(m.z, 10.0) && near(m.x.hypot(m.y), 5.0));
    let Some(&edge) = rim.first() else {
        return Err(Grade::Crashed("setup: no rim".into()));
    };
    // 1 across the top, 3 down the side: a round of two distances.
    let shape = if is_top(&solid, first_face(&solid, edge)) {
        unequal(1.0, 3.0)
    } else {
        unequal(3.0, 1.0)
    };
    blended(&solid, &rim, &shape, false)
}
