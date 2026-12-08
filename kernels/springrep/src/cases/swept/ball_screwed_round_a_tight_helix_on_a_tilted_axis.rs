//! `swept/ball-screwed-round-a-tight-helix` turned rigidly so that its axis is w = (1, 2, 2)/3 and
//! its x along u = (2, −2, 1)/3: the ball screwed along that helix.
use springrep::topo::Brep;

use crate::shared::swept::ball_on_a_tight_helix;

pub fn build() -> Result<Brep, String> {
    ball_on_a_tight_helix(1.0, [2. / 3., -2. / 3., 1. / 3.], [1. / 3., 2. / 3., 2. / 3.])
}
