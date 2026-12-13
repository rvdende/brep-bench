//! A tapered worm's thread, a turn and a half of it, turned once about its axis while seen from
//! the face gear turning a thirtieth as far, swept whole.
//!
//! Refused, as `swept/spiroid-face-gear-hobbed-by-its-worm` is: two turns about skew axes, and a
//! thread on a cone.
use crate::Refusal;
use kentron::topology::{Model, Shape};

pub fn build(_m: &mut Model) -> Result<Shape, Refusal> {
    Err(Refusal::from(
        "kentron has no sweep of a solid along two turns about skew axes, nor of a tapered thread: \
         the walls it sweeps are envelopes of the thread kentron has no operation to find",
    ))
}
