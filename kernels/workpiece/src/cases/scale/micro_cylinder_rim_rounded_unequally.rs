//! The cylinder of `fillet/elliptic-section-cylinder-rim` at a hundredth of its size: a pin a tenth
//! of a millimetre across, if a unit is a millimetre.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let solid = rod(s, 2, [0.0, 0.0], 0.0, 0.1, 0.05, 0.0)?;
    let rim = pick(&solid, |_, m, _| near(m.z, 0.1) && near(m.x.hypot(m.y), 0.05));
    let Some(&edge) = rim.first() else {
        return Err(Grade::Crashed("setup: no rim".into()));
    };
    // 0.01 across the top, 0.03 down the side: a round of two distances.
    let shape = if is_top(&solid, first_face(&solid, edge)) {
        unequal(0.01, 0.03)
    } else {
        unequal(0.03, 0.01)
    };
    blended(&solid, &rim, &shape, false)
}
