//! What the cadrs implementations of the integration cases share: an outline of lines and arcs
//! drawn point to point on a plane given by two directions, and extruded.
use crate::bench::{extrude_along, p2, revolve, P3, V3};
use crate::Refusal;
use cadrs_kernel::{Axis, BodyId, DefaultKernel, Loop, Outline, Plane, Profile};

/// A closed outline of straight pieces and arcs on the plane through `o` whose sketch x runs
/// along `u` and whose sketch y along `v` (unit vectors square to each other), drawn from point
/// to point.
pub struct Path {
    plane: Plane,
    at: (f64, f64),
    outline: Outline,
}

impl Path {
    pub fn new(o: P3, u: V3, v: V3, start: (f64, f64)) -> Self {
        Path { plane: Plane::new(o, u, u.cross(&v)), at: start, outline: Loop::from_point(p2(start.0, start.1)) }
    }

    /// Straight to `to`.
    pub fn line(mut self, to: (f64, f64)) -> Self {
        self.outline = self.outline.line_to(p2(to.0, to.1));
        self.at = to;
        self
    }

    /// Round `centre` to `to`, the shorter way.
    pub fn arc(mut self, centre: (f64, f64), to: (f64, f64)) -> Self {
        let (f, g) = ((self.at.0 - centre.0, self.at.1 - centre.1), (to.0 - centre.0, to.1 - centre.1));
        let sweep = (f.0 * g.1 - f.1 * g.0).atan2(f.0 * g.0 + f.1 * g.1);
        self.outline = self.outline.arc_about(p2(centre.0, centre.1), sweep);
        self.at = to;
        self
    }

    /// Round `centre` through `sweep` degrees (counter-clockwise when positive, seen with the
    /// sketch's x to the right and its y up).
    pub fn turn(mut self, centre: (f64, f64), sweep: f64) -> Self {
        let f = (self.at.0 - centre.0, self.at.1 - centre.1);
        let (r, end) = (f.0.hypot(f.1), f.1.atan2(f.0) + sweep.to_radians());
        self.outline = self.outline.arc_about(p2(centre.0, centre.1), sweep.to_radians());
        self.at = (centre.0 + r * end.cos(), centre.1 + r * end.sin());
        self
    }

    /// Round `centre` to `to`, counter-clockwise or clockwise (seen with the sketch's x to the
    /// right and its y up).
    pub fn wind(mut self, centre: (f64, f64), to: (f64, f64), ccw: bool) -> Self {
        let (f, g) = ((self.at.0 - centre.0, self.at.1 - centre.1), (to.0 - centre.0, to.1 - centre.1));
        let turn = (g.1.atan2(g.0) - f.1.atan2(f.0)).rem_euclid(std::f64::consts::TAU);
        let sweep = if ccw { turn } else { turn - std::f64::consts::TAU };
        self.outline = self.outline.arc_about(p2(centre.0, centre.1), sweep);
        self.at = to;
        self
    }

    /// The outline, closed, as a loop of its plane's sketch.
    pub fn closed(self) -> (Plane, Loop) {
        (self.plane, self.outline.close())
    }

    /// The outline turned a whole turn about `axis` (which lies in its plane, the outline to one
    /// side of it).
    pub fn turned(self, k: &mut DefaultKernel, axis: Axis) -> Result<BodyId, Refusal> {
        let (plane, outline) = self.closed();
        revolve(k, &Profile::of(plane, vec![outline]), axis, None)
    }

    /// The outline extruded `depth` along `along`.
    pub fn extruded(self, k: &mut DefaultKernel, along: V3, depth: f64) -> Result<BodyId, Refusal> {
        let (plane, outline) = self.closed();
        extrude_along(k, &Profile::of(plane, vec![outline]), along, depth)
    }
}
