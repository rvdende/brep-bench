//! The solid of `swept/cone-spun-about-a-line-through-it`, ten times larger: the solid a cone fills
//! as it is spun partway about a line that crosses its axis aslant, inside it.
use crate::cases::swept::cone_spun_about_a_line_through_it::{cone_on_w, spin};
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    swept_whole(&cone_on_w(s, 10.0)?, &spin(), "spun")
}
