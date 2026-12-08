//! #3DBenchy tumbled along a spline: turned about the lines through o = (0, 0, 15) along x, y and
//! z by 360°·t, 180°·t and 90°·t in turn, then slid so that o runs along a cubic Bézier curve.
//!
//! springrep cannot make it, for two reasons, and the case refuses at once rather than spend the
//! board's time finding that out.
//!
//! - **The motion.** `sweep::Motion` composes slides, turns and screws, each linear in the
//!   parameter, and `Along`, a frame riding a path whose x follows the path's tangent. The case
//!   carries o along the curve without turning the boat with it. `Along` turns the boat with the
//!   tangent; the curve lies in a plane, so that extra turn is about one line, but by an angle
//!   that is not linear in t, so no `Turn` undoes it.
//! - **The faces.** Even the tumble alone (the three turns, `Motion::Then`, with the slide left
//!   out) is refused. Under a motion that is not a slide, a turn or a screw, springrep's sweep
//!   handles only planes, cylinders, cones, extrusions and tori, and the boat has B-spline faces.
//!   Tried with the boat of `integration/benchy` (73 s to build), springrep refused after another
//!   146 s with: "unsupported: a sweep along a motion whose velocity changes on the body, of a
//!   nurbs face".
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    Err("springrep cannot sweep the boat under this motion. Its motions (slide, turn, screw, a frame along a path, and these composed) have no slide along a curve without turning, since a frame along the Bézier turns with its tangent by an angle no linear turn undoes. Even the tumble alone (the three turns about lines through o, composed) is refused for the boat's B-spline faces: \"unsupported: a sweep along a motion whose velocity changes on the body, of a nurbs face\" (after 146 s, on top of the boat's 73 s)".into())
}
