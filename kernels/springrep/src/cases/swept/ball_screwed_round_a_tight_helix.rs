//! The solid a ball of radius 2 fills as its center runs two turns of the helix of radius 1.5
//! about the z axis rising 3 a turn, from (1.5, 0, 0): the ball screwed along the helix.
use springrep::topo::Brep;

use crate::shared::swept::ball_on_a_tight_helix;

pub fn build() -> Result<Brep, String> {
    ball_on_a_tight_helix(1.0, [1., 0., 0.], [0., 0., 1.])
}
