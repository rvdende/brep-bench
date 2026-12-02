//! The metric re-authoring of NIST's Complex Test Case 3, a sheet-metal enclosure, built from its
//! features with the dimensions read off the reference: 2 mm stock bent to inside radii of 6.
//!
//! A hat section along x (x = −241.3 to −1.3, the deck 240 wide): two feet on z = 0.2, a wall up
//! from each, and a deck across at z = 76.2, all one section in (y, z) extruded. The walls' and
//! upper bends' corners are notched back by 9, the feet are chamfered, notched and drilled, and
//! the deck is pierced. A flange is bent up off each x edge of the deck: at x = −241.3 a plain
//! one with its top corners cut at 45°, at x = −1.3 one with a profiled top whose middle bends on
//! by 45° into the service flange, with rounded corners, a large hole and four small ones.
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{
    boolean_operation_nary, extrude_profile_brep, make_arc, make_box_brep, make_cylinder_brep,
    make_line, BooleanOperation, BrepSolid, NurbsCurve, Vec3,
};
use std::f64::consts::TAU;

/// The sheet's thickness, its inside bend radius and the outside one.
const T: f64 = 2.0;
const R: f64 = 6.0;
const RO: f64 = R + T;
/// Where the part lies in its assembly: its front edge in y, its underside in z, its x edges.
const Y0: f64 = 0.08726;
const Z0: f64 = 0.2;
const XL: f64 = -241.3;
const XR: f64 = -1.3;

/// A closed outline of straight pieces and arcs in the plane through `o` spanned by the unit
/// vectors `u` and `v`, from point to point in (u, v) coordinates.
struct Path {
    o: Vec3,
    u: Vec3,
    v: Vec3,
    at: (f64, f64),
    curves: Vec<NurbsCurve>,
}

impl Path {
    fn new(o: Vec3, u: Vec3, v: Vec3, start: (f64, f64)) -> Self {
        Path { o, u, v, at: start, curves: Vec::new() }
    }

    fn point(&self, (a, b): (f64, f64)) -> Vec3 {
        self.o.add(self.u.scale(a)).add(self.v.scale(b))
    }

    /// Straight to `to`.
    fn line(mut self, to: (f64, f64)) -> Result<Self, Refusal> {
        self.curves.push(make_line(self.point(self.at), self.point(to))?);
        self.at = to;
        Ok(self)
    }

    /// Round `centre` to `to`, the shorter way.
    fn arc(mut self, centre: (f64, f64), to: (f64, f64)) -> Result<Self, Refusal> {
        let (f, g) = ((self.at.0 - centre.0, self.at.1 - centre.1), (to.0 - centre.0, to.1 - centre.1));
        let (r, a, b) = (f.0.hypot(f.1), f.1.atan2(f.0), g.1.atan2(g.0));
        let c = self.point(centre);
        if f.0 * g.1 - f.1 * g.0 > 0.0 {
            let b = if b <= a { b + TAU } else { b };
            self.curves.push(make_arc(c, self.u, self.v, r, a, b)?);
        } else {
            let a = if a <= b { a + TAU } else { a };
            self.curves.push(make_arc(c, self.u, self.v, r, b, a)?.reversed()?);
        }
        self.at = to;
        Ok(self)
    }

    /// The outline extruded `depth` along `along`.
    fn extruded(self, along: Vec3, depth: f64) -> Result<BrepSolid, Refusal> {
        Ok(extrude_profile_brep(&self.curves, along, depth)?)
    }
}

pub fn build() -> Result<BrepSolid, Refusal> {
    let (x, y, z) = (p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), p(0.0, 0.0, 1.0));
    // Along y from the front edge: the four bend axes and the back edge.
    let (y1, y2, y3, y4, y5) = (Y0 + 44.0, Y0 + 58.0, Y0 + 428.0, Y0 + 442.0, Y0 + 486.0);
    // The bend axes' heights, the deck's underside, where the walls' corner notches start.
    let (z1, z2, deck, notch) = (Z0 + RO, 70.2, 76.2, 57.7);

    // The hat section in (y, z), run along its outside and back along its inside.
    let hat = Path::new(p(XL, 0.0, 0.0), y, z, (Y0, Z0))
        .line((y1, Z0))?
        .arc((y1, z1), (y1 + RO, z1))?
        .line((y1 + RO, z2))?
        .arc((y2, z2), (y2, deck))?
        .line((y3, deck))?
        .arc((y3, z2), (y3 + R, z2))?
        .line((y3 + R, z1))?
        .arc((y4, z1), (y4, Z0))?
        .line((y5, Z0))?
        .line((y5, Z0 + T))?
        .line((y4, Z0 + T))?
        .arc((y4, z1), (y4 - R, z1))?
        .line((y4 - R, z2))?
        .arc((y3, z2), (y3, deck + T))?
        .line((y2, deck + T))?
        .arc((y2, z2), (y2 - RO, z2))?
        .line((y2 - RO, z1))?
        .arc((y1, z1), (y1, Z0 + T))?
        .line((Y0, Z0 + T))?
        .line((Y0, Z0))?
        .extruded(x, XR - XL)?;

    let mut cuts = vec![hat];
    // The walls' and upper bends' corners, 9 back from each x edge above z = 57.7, out to where
    // the deck starts.
    for (x0, x1) in [(XR - 9.0, XR + 10.0), (XL - 10.0, XL + 9.0)] {
        cuts.push(make_box_brep(p(x0, Y0 - 10.0, notch), x1 - x0, y2 - Y0 + 10.0, 40.0)?);
        cuts.push(make_box_brep(p(x0, y3, notch), x1 - x0, y5 + 10.0 - y3, 40.0)?);
    }
    // The feet: corners chamfered by 12.5, a notch 126 wide and 32 deep whose inner corners are
    // arcs of radius 6 (about centres a little off the corners' own, as the reference has them),
    // and a hole of radius 5.5 near each end. The front foot's notch has its mouth rounded by 6.
    let below = p(0.0, 0.0, Z0 - 5.0);
    let (ca, cb, cy) = (-64.2159803113997, -178.3840196886, 26.0878483045146 - Y0);
    for (edge, inward) in [(Y0, 1.0), (y5, -1.0)] {
        let at = |xx: f64, d: f64| (xx, edge + inward * d);
        for (corner, dir) in [(XR, -1.0), (XL, 1.0)] {
            cuts.push(
                Path::new(below, x, y, at(corner + dir * 12.5, 0.0))
                    .line(at(corner, 12.5))?
                    .line(at(corner - dir * 5.0, 12.5))?
                    .line(at(corner - dir * 5.0, -5.0))?
                    .line(at(corner + dir * 12.5, -5.0))?
                    .line(at(corner + dir * 12.5, 0.0))?
                    .extruded(z, 10.0)?,
            );
        }
        cuts.push(
            Path::new(below, x, y, at(-58.3, -5.0))
                .line(at(-58.3, 25.0))?
                .arc(at(ca, cy), at(-64.3, 32.0))?
                .line(at(-178.3, 32.0))?
                .arc(at(cb, cy), at(-184.3, 25.0))?
                .line(at(-184.3, -5.0))?
                .line(at(-58.3, -5.0))?
                .extruded(z, 10.0)?,
        );
    }
    for (corner, dir) in [(-184.3, -1.0), (-58.3, 1.0)] {
        let c = (corner + dir * R, Y0 + R);
        cuts.push(
            Path::new(below, x, y, (c.0, Y0 - 2.0))
                .line((c.0, Y0))?
                .arc(c, (corner, c.1))?
                .line((corner - dir * 2.0, c.1))?
                .line((corner - dir * 2.0, Y0 - 2.0))?
                .line((c.0, Y0 - 2.0))?
                .extruded(z, 10.0)?,
        );
    }
    for xx in [-21.3, -221.3] {
        for yy in [Y0 + 19.0, Y0 + 467.0] {
            cuts.push(make_cylinder_brep(p(xx, yy, Z0 - 5.0), z, 5.5, 10.0)?);
        }
    }
    // The deck's openings: four holes of radius 8, one of 19, one of 25.5, and two ventilation
    // slots 20 wide, 90 straight and 110 overall.
    let under = deck - 5.0;
    for k in 0..4 {
        cuts.push(make_cylinder_brep(p(-39.3, Y0 + 95.5 + 45.0 * k as f64, under), z, 8.0, 12.0)?);
    }
    cuts.push(make_cylinder_brep(p(-61.3, Y0 + 333.0, under), z, 19.0, 12.0)?);
    cuts.push(make_cylinder_brep(p(-151.3, Y0 + 358.0, under), z, 25.5, 12.0)?);
    for xx in [-123.8, -188.8] {
        cuts.push(make_box_brep(p(xx - 10.0, Y0 + 123.0, under), 20.0, 90.0, 12.0)?);
        for yy in [Y0 + 123.0, Y0 + 213.0] {
            cuts.push(make_cylinder_brep(p(xx, yy, under), z, 10.0, 12.0)?);
        }
    }
    let hat = boolean_operation_nary(&cuts, BooleanOperation::Subtract)?;

    // The flange off the deck's edge at x = −241.3: the bend up about the line x = −241.3,
    // z = deck + T + R, and a wall up to z = 129.2, its section in (x, z) extruded along y; then
    // its top corners cut at 45° from z = 104.2.
    let axis = deck + T + R;
    let left = Path::new(p(0.0, y2, 0.0), x, z, (XL, deck))
        .line((XL, deck + T))?
        .arc((XL, axis), (XL - R, axis))?
        .line((XL - R, 129.2))?
        .line((XL - RO, 129.2))?
        .line((XL - RO, axis))?
        .arc((XL, axis), (XL, deck))?
        .extruded(y, y3 - y2)?;
    let mut left_cuts = vec![left];
    for (end, inward) in [(y2, 1.0), (y3, -1.0)] {
        let at = |d: f64, h: f64| (end + inward * d, h);
        left_cuts.push(
            Path::new(p(XL - 14.0, 0.0, 0.0), y, z, at(0.0, 104.2))
                .line(at(25.0, 129.2))?
                .line(at(25.0, 135.0))?
                .line(at(-5.0, 135.0))?
                .line(at(-5.0, 104.2))?
                .line(at(0.0, 104.2))?
                .extruded(x, 12.0)?,
        );
    }
    let left = boolean_operation_nary(&left_cuts, BooleanOperation::Subtract)?;

    // The flange off the edge at x = −1.3: the same bend, turned about, along the whole edge,
    // and a wall whose outline in (y, z) has rounded top corners, two raised ends and a middle
    // that stops at z = 113.2, where the service flange's bend starts.
    let bend = Path::new(p(0.0, y2, 0.0), x, z, (XR, deck))
        .arc((XR, axis), (XR + RO, axis))?
        .line((XR + R, axis))?
        .arc((XR, axis), (XR, deck + T))?
        .line((XR, deck))?
        .extruded(y, y3 - y2)?;
    let (low, high, top, corner) = (101.2, 116.2, 113.2, 103.7);
    let wall = Path::new(p(XR + R, 0.0, 0.0), y, z, (y2, axis))
        .line((y2, corner))?
        .arc((y2 + 12.5, corner), (y2 + 12.5, high))?
        .line((Y0 + 101.5, high))?
        .line((Y0 + 116.5, low))?
        .line((Y0 + 180.5, low))?
        .line((Y0 + 180.5, top))?
        .line((Y0 + 305.5, top))?
        .line((Y0 + 305.5, low))?
        .line((Y0 + 369.5, low))?
        .line((Y0 + 384.5, high))?
        .line((y3 - 12.5, high))?
        .arc((y3 - 12.5, corner), (y3, corner))?
        .line((y3, axis))?
        .line((y2, axis))?
        .extruded(x, T)?;
    // The service flange: a bend of 45° about the line x = XR + RO + R, z = 113.2 over the wall's
    // middle, and a plate on from it at 45°, 125 wide and 61.5 long, its far corners rounded by
    // 12.5; a hole of radius 13.5 at 31 along it and four of radius 2.5 at 17 and 49.
    let (cx, cz) = (XR + RO + R, top);
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let (ta, tb) = (Y0 + 180.5, Y0 + 305.5);
    let knee = Path::new(p(0.0, ta, 0.0), x, z, (XR + R, cz))
        .line((XR + RO, cz))?
        .arc((cx, cz), (cx - R * h, cz + R * h))?
        .line((cx - RO * h, cz + RO * h))?
        .arc((cx, cz), (XR + R, cz))?
        .extruded(y, tb - ta)?;
    let (slope, normal) = (p(h, 0.0, h), p(-h, 0.0, h));
    let foot = p(cx - R * h, 0.0, cz + R * h);
    let length = 61.5;
    let tab = Path::new(foot, slope, y, (0.0, ta))
        .line((length - 12.5, ta))?
        .arc((length - 12.5, ta + 12.5), (length, ta + 12.5))?
        .line((length, tb - 12.5))?
        .arc((length - 12.5, tb - 12.5), (length - 12.5, tb))?
        .line((0.0, tb))?
        .line((0.0, ta))?
        .extruded(normal, T)?;
    let mut tab_cuts = vec![tab];
    let through = |s: f64, yy: f64, r: f64| {
        make_cylinder_brep(foot.add(slope.scale(s)).add(y.scale(yy)).sub(normal.scale(6.0)), normal, r, 14.0)
    };
    tab_cuts.push(through(31.0, Y0 + 243.0, 13.5)?);
    for s in [17.0, 49.0] {
        for yy in [Y0 + 224.0, Y0 + 262.0] {
            tab_cuts.push(through(s, yy, 2.5)?);
        }
    }
    let tab = boolean_operation_nary(&tab_cuts, BooleanOperation::Subtract)?;

    Ok(boolean_operation_nary(&[hat, left, bend, wall, knee, tab], BooleanOperation::Union)?)
}
