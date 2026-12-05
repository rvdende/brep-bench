//! The solid of `swept/ball-screwed-round-a-tight-helix`, ten times larger: the solid a ball fills
//! as its center runs along a helix whose curvature is tighter than the ball, so that the tube
//! about the helix folds through itself.
use crate::cases::swept::ball_screwed_round_a_tight_helix::screw;
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    swept_whole(&ball(s, [15.0, 0.0, 0.0], 20.0, ID)?, &screw(10.0), "swept")
}
