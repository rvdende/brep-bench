use crate::solids::*;

pub fn build() -> R<Body> {
    let moved = block((-1e-7, 2e-7, -1e-5), (10.0 + 1e-6, 6.0 - 1e-8, 4.0 + 5e-8))?;
    union(&block((0.0, 0.0, 0.0), (10.0, 6.0, 4.0))?, &moved)
}
