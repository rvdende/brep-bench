//! NIST's Complex Test Case 3, a sheet-metal bracket, built feature by feature from numbers read
//! off the reference (none at run time): a sheet 1.90754 thick bent to inside radii of 6.35.
//!
//! A hat section along x (x = −241.3 to 0): two feet on z = 0, a wall up from each, and a shelf
//! across at z = 76.2, one sketch of lines and arcs in (y, z) extruded. The walls' and upper
//! bends' corners are notched back to x = −232.41 and −8.89, the feet are chamfered, notched and
//! drilled (the back foot's notch with its mouth rounded too), and the shelf is pierced: each a
//! sketch extruded and cut away. A flange is bent up off each x edge of the shelf: at x = −241.3
//! a plain one with its top corners cut at 45°, at x = 0 one with a profiled top whose middle
//! bends on by 45° into a tab with rounded corners, a large hole and four small ones; each
//! piece of sheet and each bend is its own sketch extruded, and they are united face to face.
use crate::bench::{block, cut_each, cylinder, p3, union_each, v3, P3};
use crate::shared::integration::Path;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

/// The sheet's thickness, its inside bend radius and the outside one.
const T: f64 = 1.90754;
const R: f64 = 6.35;
const RO: f64 = R + T;

/// The block from `min`, `dx` by `dy` by `dz`.
fn boxed(k: &mut DefaultKernel, min: P3, dx: f64, dy: f64, dz: f64) -> Result<BodyId, Refusal> {
    block(k, min, p3(min.x + dx, min.y + dy, min.z + dz))
}

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let (x, y, z) = (v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), v3(0.0, 0.0, 1.0));
    // Along y: the feet's outer edges, the four bend axes, the shelf's ends at full width.
    let (y1, y2, y3, y4, y5) = (43.47972, 58.08726, 426.38726, 440.9948, 485.4448);
    let (ya, yb) = (59.98972, 425.45508);
    // The bend axes' heights, the shelf's faces, where the walls' corner notches start.
    let (z1, z2, shelf, notch) = (RO, 69.85, 76.2, 57.27954);

    // The hat section in (y, z), run along its outside and back along its inside.
    let hat = Path::new(p3(-241.3, 0.0, 0.0), y, z, (0.0, 0.0))
        .line((y1, 0.0))
        .arc((y1, z1), (y1 + RO, z1))
        .line((y1 + RO, z2))
        .arc((y2, z2), (y2, shelf))
        .line((y3, shelf))
        .arc((y3, z2), (y3 + R, z2))
        .line((y3 + R, z1))
        .arc((y4, z1), (y4, 0.0))
        .line((y5, 0.0))
        .line((y5, T))
        .line((y4, T))
        .arc((y4, z1), (y4 - R, z1))
        .line((y4 - R, z2))
        .arc((y3, z2), (y3, shelf + T))
        .line((y2, shelf + T))
        .arc((y2, z2), (y2 - RO, z2))
        .line((y2 - RO, z1))
        .arc((y1, z1), (y1, T))
        .line((0.0, T))
        .line((0.0, 0.0))
        .extruded(k, x, 241.3)?;

    let mut cuts = vec![hat];
    // The walls' and upper bends' corners, back to x = −232.41 and −8.89 above z = 57.27954, out
    // to where the shelf has its full width.
    for (x0, x1) in [(-8.89, 10.0), (-251.3, -232.41)] {
        cuts.push(boxed(k, p3(x0, -10.0, notch), x1 - x0, ya + 10.0, 40.0)?);
        cuts.push(boxed(k, p3(x0, yb, notch), x1 - x0, y5 + 10.0 - yb, 40.0)?);
    }
    // The feet: corners chamfered by 12.7, a notch 127 wide and 31.75 deep with inner corners of
    // radius 6.35, and a hole of radius 5.5626 near each end; the back foot is the front one
    // turned about.
    let below = p3(0.0, 0.0, -5.0);
    for (edge, inward) in [(0.0, 1.0), (y5, -1.0)] {
        let at = |xx: f64, d: f64| (xx, edge + inward * d);
        for (corner, dir) in [(0.0, -1.0), (-241.3, 1.0)] {
            cuts.push(
                Path::new(below, x, y, at(corner + dir * 12.7, 0.0))
                    .line(at(corner, 12.7))
                    .line(at(corner - dir * 5.0, 12.7))
                    .line(at(corner - dir * 5.0, -5.0))
                    .line(at(corner + dir * 12.7, -5.0))
                    .line(at(corner + dir * 12.7, 0.0))
                    .extruded(k, z, 10.0)?,
            );
        }
        cuts.push(
            Path::new(below, x, y, at(-57.15, -5.0))
                .line(at(-57.15, 25.4))
                .arc(at(-63.5, 25.4), at(-63.5, 31.75))
                .line(at(-177.8, 31.75))
                .arc(at(-177.8, 25.4), at(-184.15, 25.4))
                .line(at(-184.15, -5.0))
                .line(at(-57.15, -5.0))
                .extruded(k, z, 10.0)?,
        );
        for xx in [-19.05, -222.25] {
            cuts.push(cylinder(k, p3(xx, edge + inward * 19.05, -5.0), z, 5.5626, 10.0)?);
        }
    }
    // The back foot's notch has its mouth corners rounded by 6.35 as well.
    for (corner, dir) in [(-184.15, -1.0), (-57.15, 1.0)] {
        let c = (corner + dir * R, y5 - R);
        cuts.push(
            Path::new(below, x, y, (c.0, y5 + 2.0))
                .line((c.0, y5))
                .arc(c, (corner, c.1))
                .line((corner - dir * 2.0, c.1))
                .line((corner - dir * 2.0, y5 + 2.0))
                .line((c.0, y5 + 2.0))
                .extruded(k, z, 10.0)?,
        );
    }
    // The shelf's openings: four holes of radius 7.9375, one of 19.05, one of 25.4, and two
    // slots 19.05 wide with round ends.
    let under = shelf - 5.0;
    for yy in [96.774, 141.224, 185.674, 230.124] {
        cuts.push(cylinder(k, p3(-38.1, yy, under), z, 7.9375, 12.0)?);
    }
    cuts.push(cylinder(k, p3(-63.0174, 331.5208, under), z, 19.05, 12.0)?);
    cuts.push(cylinder(k, p3(-151.9174, 356.9208, under), z, 25.4, 12.0)?);
    for xx in [-126.5174, -190.0174] {
        cuts.push(boxed(k, p3(xx - 9.525, 122.0724, under), 19.05, 88.9, 12.0)?);
        for yy in [122.0724, 210.9724] {
            cuts.push(cylinder(k, p3(xx, yy, under), z, 9.525, 12.0)?);
        }
    }
    let hat = cut_each(k, cuts[0], &cuts[1..])?;

    // The flange off the shelf's edge at x = −241.3: the bend up about the line x = −241.3,
    // z = shelf + T + R, and a wall up to z = 128.90754, its section in (x, z) extruded along y;
    // then its top corners cut at 45° from z = 103.50754.
    let axis = shelf + T + R;
    let left = Path::new(p3(0.0, ya, 0.0), x, z, (-241.3, shelf))
        .line((-241.3, shelf + T))
        .arc((-241.3, axis), (-241.3 - R, axis))
        .line((-241.3 - R, 128.90754))
        .line((-241.3 - RO, 128.90754))
        .line((-241.3 - RO, axis))
        .arc((-241.3, axis), (-241.3, shelf))
        .extruded(k, y, yb - ya)?;
    let mut left_cuts = vec![left];
    for (end, inward) in [(ya, 1.0), (yb, -1.0)] {
        let at = |d: f64, h: f64| (end + inward * d, h);
        left_cuts.push(
            Path::new(p3(-255.0, 0.0, 0.0), y, z, at(0.0, 103.50754))
                .line(at(25.4, 128.90754))
                .line(at(25.4, 135.0))
                .line(at(-5.0, 135.0))
                .line(at(-5.0, 103.50754))
                .line(at(0.0, 103.50754))
                .extruded(k, x, 12.0)?,
        );
    }
    let left = cut_each(k, left_cuts[0], &left_cuts[1..])?;

    // The flange off the edge at x = 0: the same bend, turned about, along the whole edge, and a
    // wall whose outline in (y, z) has rounded top corners, two raised ends and a middle that
    // stops at z = 113.56594, where the tab's bend starts.
    let bend = Path::new(p3(0.0, ya, 0.0), x, z, (0.0, shelf))
        .arc((0.0, axis), (RO, axis))
        .line((R, axis))
        .arc((0.0, axis), (0.0, shelf + T))
        .line((0.0, shelf))
        .extruded(k, y, yb - ya)?;
    let (low, high, top, corner) = (100.96754, 116.20754, 113.56594, 103.50754);
    let wall = Path::new(p3(R, 0.0, 0.0), y, z, (ya, axis))
        .line((ya, corner))
        .arc((72.68972, corner), (72.68972, high))
        .line((102.38486, high))
        .line((117.62486, low))
        .line((181.12486, low))
        .line((181.12486, top))
        .line((308.12486, top))
        .line((308.12486, low))
        .line((371.62486, low))
        .line((386.86486, high))
        .line((412.75508, high))
        .arc((412.75508, corner), (yb, corner))
        .line((yb, axis))
        .line((ya, axis))
        .extruded(k, x, T)?;
    // The tab: a bend of 45° about the line x = RO + R, z = 113.56594 over the wall's middle,
    // and a plate on from it at 45°, 127 wide, its far corners rounded by 12.7.
    let (cx, cz) = (RO + R, top);
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let knee = Path::new(p3(0.0, 181.12486, 0.0), x, z, (R, cz))
        .line((RO, cz))
        .arc((cx, cz), (cx - R * h, cz + R * h))
        .line((cx - RO * h, cz + RO * h))
        .arc((cx, cz), (R, cz))
        .extruded(k, y, 127.0)?;
    // In the tab's own plane: s from the bend's end up the slope, and y. Its lower face passes
    // through the bend's inside end; its length is to x = 53.402246443 on that face.
    let (slope, normal) = (v3(h, 0.0, h), v3(-h, 0.0, h));
    let foot = p3(cx - R * h, 0.0, cz + R * h);
    let length = (53.402246443 - (cx - R * h)) / h;
    let tab = Path::new(foot, slope, y, (0.0, 181.12486))
        .line((length - 12.7, 181.12486))
        .arc((length - 12.7, 193.82486), (length, 193.82486))
        .line((length, 295.42486))
        .arc((length - 12.7, 295.42486), (length - 12.7, 308.12486))
        .line((0.0, 308.12486))
        .line((0.0, 181.12486))
        .extruded(k, normal, T)?;
    let mut tab_cuts = vec![tab];
    let mut through =
        |xx: f64, yy: f64, zz: f64, r: f64| cylinder(k, p3(xx, yy, zz) - normal * 6.0, normal, r, 12.0);
    tab_cuts.push(through(31.849631753, 244.62486, 139.788287874, 13.5255)?);
    for (xx, zz) in [(20.6225, 131.259), (43.0732, 153.709)] {
        for yy in [225.57486, 263.67486] {
            tab_cuts.push(through(xx, yy, zz, 2.38125)?);
        }
    }
    let tab = cut_each(k, tab_cuts[0], &tab_cuts[1..])?;

    union_each(k, hat, &[left, bend, wall, knee, tab])
}
