//! A block, the box from (−8, −8, −8) to (8, 8, 0), with a hole bored into its top by a ring pushed
//! straight down into it at a lean, stopping wholly inside it.
use crate::cases::swept::ring_pushed_in_at_a_lean::leaning_ring;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    leaning_ring(s, 65.0)
}
