//! NIST's Complex Test Case 5, a turned and milled part, built feature by feature from numbers
//! read off the reference (none at run time). The file is written in inches: the part is built
//! in inches, as its numbers are given here, and scaled to millimetres last.
//!
//! A flange of radius 11 and thickness 1 with flats at x = ±10.375 (its outline extruded), a hub
//! of radius 6 up to z = 5 with its top chamfered 0.25 (its meridian revolved) and a rib 5.5
//! wide along x over the flange and through the hub, crowned by a cylinder of radius 8 about
//! y = 0, z = −5.75 and milled flat at z = 2.15 (its section extruded), united; every concave
//! edge where rib, hub and flange meet rounded to 0.25 in one Fillet. A blind bore of radius 5
//! from below, its mouth chamfered 0.375. On the hub a milled block (z = 5 to 11) with a foot
//! round of 0.25: a strip 5 wide ending on an arc of radius 5 about (0, −2), and a bar 7 wide and
//! 2 thick leaning 12.5°; on it a shaft of radius 1.25 to z = 19, its foot rounded 0.25 and its
//! end chamfered 0.25 (its meridian revolved). Then the cuts: ten counterbored bolt holes, a slot
//! in each end of the rib with two pointed drill holes in its floor, three pointed cross holes
//! into each end of the bar, and two engraved glyphs, the file's own lines and arcs.
//!
//! A workaround: the block's foot round turns the block's sharp upright corners mitred, which
//! cadrs's Fillet does not (it rolls round such a corner in a torus), so the block is what its
//! walls' slabs have in common, each wall's section drawn with its foot round and extruded
//! along the wall (or revolved, for the arc).
use crate::bench::{common, cone, cut, cut_each, cylinder, p3, union, union_each, P3, V3};
use crate::shared::fillet::fillet;
use crate::shared::integration::Path;
use crate::Refusal;
use cadrs_kernel::{Axis, BodyId, DefaultKernel, Kernel, Pick};

const X: V3 = V3::new(1.0, 0.0, 0.0);
const Y: V3 = V3::new(0.0, 1.0, 0.0);
const Z: V3 = V3::new(0.0, 0.0, 1.0);

/// A glyph's outline on the face x = 2.5, in (y, z): straight pieces and arcs (centre, radius,
/// anticlockwise seen from +x), each from a point to a point, as the reference's face runs them.
type Piece = (Option<((f64, f64), f64, bool)>, (f64, f64), (f64, f64));
const GLYPHS: &[&[Piece]] = &[
    &[
        (None, (1.69265687496519, 10.3778546282353), (1.25, 10.3778546282353)),
        (None, (1.25, 10.3778546282353), (1.25, 10.5)),
        (None, (1.25, 10.5), (1.72882250607604, 10.5)),
        (Some(((1.72882250607604, 10.3716150881575), 0.128384911842476, false)), (1.72882250607604, 10.5), (1.81598732463879, 10.2773549163259)),
        (None, (1.81598732463879, 10.2773549163259), (1.37896266253378, 9.87322690934665)),
        (Some(((1.3900459011481, 9.86124147768439), 0.0163244831560621, true)), (1.37896266253378, 9.87322690934665), (1.39141162828604, 9.84497422408407)),
        (None, (1.39141162828604, 9.84497422408407), (1.84055118110236, 9.84497422408408)),
        (None, (1.84055118110236, 9.84497422408408), (1.84055118110236, 9.72165670944015)),
        (None, (1.84055118110236, 9.72165670944015), (1.3884701524474, 9.72165670944015)),
        (Some(((1.3884701524474, 9.86012686188755), 0.138470152447399, false)), (1.3884701524474, 9.72165670944015), (1.3019458459733, 9.96823573066334)),
        (None, (1.3019458459733, 9.96823573066334), (1.70704814902472, 10.3409583707626)),
        (Some(((1.69265687496519, 10.3565998629558), 0.02125476527953, true)), (1.70704814902472, 10.3409583707626), (1.69265687496519, 10.3778546282353)),
    ],
    &[
        (None, (1.71610194229913, 8.51346033194547), (1.25, 8.51346033194547)),
        (None, (1.25, 8.51346033194547), (1.25, 8.63560570371012)),
        (None, (1.25, 8.63560570371012), (1.71610194229913, 8.63560570371012)),
        (None, (1.71610194229913, 8.63560570371012), (1.71610194229913, 9.25332500108906)),
        (Some(((1.6607600871795, 9.25785189772627), 0.0555266937719736, true)), (1.71610194229913, 9.25332500108906), (1.60523339340753, 9.25785189772627)),
        (None, (1.60523339340753, 9.25785189772627), (1.60523339340753, 8.87884556052007)),
        (Some(((1.42761669670376, 8.90713003020326), 0.179854669589688, false)), (1.60523339340753, 8.87884556052007), (1.25, 8.87884556052007)),
        (None, (1.25, 8.87884556052007), (1.25, 9.47728991360805)),
        (Some(((1.41518652340094, 9.47728991360805), 0.165186523400941, false)), (1.25, 9.47728991360805), (1.41518652340094, 9.64247643700899)),
        (None, (1.41518652340094, 9.64247643700899), (1.84055118110236, 9.64247643700899)),
        (None, (1.84055118110236, 9.64247643700899), (1.84055118110236, 9.51915892236507)),
        (None, (1.84055118110236, 9.51915892236507), (1.41518652340094, 9.51915892236507)),
        (Some(((1.41518652340094, 9.47614471654209), 0.0430142058229741, true)), (1.41518652340094, 9.51915892236507), (1.37217231757797, 9.47614471654209)),
        (None, (1.37217231757797, 9.47614471654209), (1.37217231757796, 8.8969531470689)),
        (Some(((1.42749160634977, 8.90404780639419), 0.055772375789099, true)), (1.37217231757796, 8.8969531470689), (1.48305433937623, 8.8992165953875)),
        (None, (1.48305433937623, 8.8992165953875), (1.48305433937623, 9.25558844940766)),
        (Some(((1.66154633987058, 9.26912872059931), 0.179004841231785, false)), (1.48305433937623, 9.25558844940766), (1.84055118110236, 9.26912872059931)),
        (None, (1.84055118110236, 9.26912872059931), (1.84055118110236, 8.26112626314114)),
        (None, (1.84055118110236, 8.26112626314114), (1.71610194229913, 8.26112626314114)),
        (None, (1.71610194229913, 8.26112626314114), (1.71610194229913, 8.51346033194547)),
    ],
];

/// The polyline through `points` (r, z), closed and turned a whole turn about the upright line
/// through `foot`.
fn turned(k: &mut DefaultKernel, foot: P3, points: &[(f64, f64)]) -> Result<BodyId, Refusal> {
    let mut path = Path::new(foot, X, Z, points[0]);
    for &to in &points[1..] {
        path = path.line(to);
    }
    path.turned(k, Axis::new(foot, Z))
}

/// A drill of radius `r` from `mouth` along `along` (a unit vector) for `depth` to its shoulder,
/// then a 118° point (the kernel's cone); it starts `lead` before the mouth.
fn drill(k: &mut DefaultKernel, mouth: P3, along: V3, r: f64, depth: f64, lead: f64) -> Result<[BodyId; 2], Refusal> {
    let shank = cylinder(k, mouth - along * lead, along, r, depth + lead)?;
    let point = cone(k, mouth + along * depth, along, r, 0.0, r / 59f64.to_radians().tan())?;
    Ok([shank, point])
}

/// A wall of the block with its foot round, as a slab: everything behind the wall, from z = 5 to
/// 11. The wall passes through `foot` at z = 5 leaning `lean` (radians, toward its outside going
/// up when positive), its outside toward `out` (a horizontal unit vector); the slab runs 20
/// each way along the wall and 20 behind it.
fn wall(k: &mut DefaultKernel, foot: P3, out: V3, lean: f64) -> Result<BodyId, Refusal> {
    let along = Z.cross(&out);
    // the wall's outward normal in (d, h), the round's centre 0.25 off the wall and off z = 5
    let (nd, nh) = (lean.cos(), -lean.sin());
    let cd = 0.25 * (1.0 - nh) / nd;
    let (td, th) = (cd - 0.25 * nd, 0.25 - 0.25 * nh);
    let top = 6.0 * lean.tan();
    Path::new(foot - along * 20.0, out, Z, (top, 6.0))
        .line((td, th))
        .arc((cd, 0.25), (cd, 0.0))
        .line((-20.0, 0.0))
        .line((-20.0, 6.0))
        .line((top, 6.0))
        .extruded(k, along, 40.0)
}

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let o = p3(0.0, 0.0, 0.0);

    // The flange, its outline (the circle of radius 11 cut by the flats at x = ±10.375) extruded,
    // and the hub turned on it.
    let yf = (121.0f64 - 10.375 * 10.375).sqrt();
    let flange = Path::new(o, X, Y, (10.375, -yf))
        .line((10.375, yf))
        .arc((0.0, 0.0), (-10.375, yf))
        .line((-10.375, -yf))
        .arc((0.0, 0.0), (10.375, -yf))
        .extruded(k, Z, 1.0)?;
    let hub = turned(k, o, &[(0.0, 0.5), (6.0, 0.5), (6.0, 4.75), (5.75, 5.0), (0.0, 5.0)])?;
    // The rib along x: its walls at y = ±2.75, its crown the cylinder of radius 8 about the line
    // y = 0, z = −5.75, milled flat at z = 2.15.
    let crown = |y: f64| -5.75 + (64.0 - y * y).sqrt();
    let flat = (64.0f64 - 7.9 * 7.9).sqrt();
    let rib = Path::new(p3(-10.375, 0.0, 0.0), Y, Z, (-2.75, 0.5))
        .line((2.75, 0.5))
        .line((2.75, crown(2.75)))
        .arc((0.0, -5.75), (flat, 2.15))
        .line((-flat, 2.15))
        .arc((0.0, -5.75), (-2.75, crown(2.75)))
        .line((-2.75, 0.5))
        .extruded(k, X, 20.75)?;
    let body = union_each(k, flange, &[hub, rib])?;
    // Every concave edge where rib, hub and flange meet, rounded to 0.25 in one Fillet: the
    // feet of the rib's walls and of the hub on the flange's top (z = 1, inside its rim and its flats), and
    // the edges the rib makes on the hub (on its cylinder of radius 6, below its chamfer).
    let junction = |p: &P3| {
        let r = p.x.hypot(p.y);
        ((p.z - 1.0).abs() < 1e-7 && r < 10.9) || ((r - 6.0).abs() < 1e-7 && p.z > 1.0 && p.z < 4.0)
    };
    let edges = k.edges_where(body, &|e| {
        junction(&e.start) && junction(&e.mid) && junction(&e.end) && e.mid.x.abs() < 10.37
    })?;
    let body = fillet(k, body, &edges, 0.25)?;
    // the blind bore from below, chamfered at its mouth
    let bore = turned(k, o, &[(0.0, -0.5), (5.875, -0.5), (5.0, 0.375), (5.0, 4.0), (0.0, 4.0)])?;
    let body = cut(k, body, bore)?;

    // The block: a strip under the arc and a leaning bar, each wall with its foot round.
    let lean = 12.5f64.to_radians();
    let centre = p3(0.0, -2.0, 0.0);
    let disc = Path::new(centre, X, Z, (5.0, 11.0))
        .line((5.0, 5.25))
        .arc((5.25, 5.25), (5.25, 5.0))
        .line((0.0, 5.0))
        .line((0.0, 11.0))
        .line((5.0, 11.0))
        .turned(k, Axis::new(centre, Z))?;
    let right = wall(k, p3(2.5, 0.0, 5.0), X, 0.0)?;
    let left = wall(k, p3(-2.5, 0.0, 5.0), -X, 0.0)?;
    let strip = common(k, disc, right)?;
    let strip = common(k, strip, left)?;
    // The bar's front wall passes 2 in front of the back one, which stands on y = −3.33 at z = 5;
    // both lean 12.5° toward +y going up.
    let front = -3.33 + 2.0 / lean.cos();
    let mut bar = wall(k, p3(0.0, front, 5.0), Y, lean)?;
    for (x, out) in [(3.5, X), (-3.5, -X)] {
        let side = wall(k, p3(x, 0.0, 5.0), out, 0.0)?;
        bar = common(k, bar, side)?;
    }
    let both = union(k, strip, bar)?;
    let back = wall(k, p3(0.0, -3.33, 5.0), -Y, -lean)?;
    let block = common(k, both, back)?;

    // The shaft with its foot round on the block's top and its chamfered end.
    let shaft = Path::new(o, X, Z, (1.25, 18.75))
        .line((1.25, 11.25))
        .arc((1.5, 11.25), (1.5, 11.0))
        .line((0.0, 11.0))
        .line((0.0, 19.0))
        .line((1.0, 19.0))
        .line((1.25, 18.75))
        .turned(k, Axis::new(o, Z))?;
    let whole = union_each(k, body, &[block, shaft])?;

    // The cuts.
    let mut cuts = Vec::new();
    // ten bolt holes on the circle of radius 8.75, counterbored from z = 0.5
    for n in [1, 2, 3, 4, 5, 7, 8, 9, 10, 11] {
        let a = (30.0 * n as f64).to_radians();
        cuts.push(turned(
            k,
            p3(8.75 * a.cos(), 8.75 * a.sin(), 0.0),
            &[(0.0, -0.5), (0.375, -0.5), (0.375, 0.5), (0.75, 0.5), (0.75, 1.5), (0.0, 1.5)],
        )?);
    }
    for sx in [1.0, -1.0] {
        // the end slot: 1.5 wide, its floor at z = 1.8, a round end about (±8, 0)
        cuts.push(
            Path::new(p3(0.0, 0.0, 1.8), X * sx, Y * sx, (8.0, -0.75))
                .line((11.0, -0.75))
                .line((11.0, 0.75))
                .line((8.0, 0.75))
                .turn((8.0, 0.0), 180.0)
                .extruded(k, Z, 1.0)?,
        );
        for x in [8.0, 9.25] {
            cuts.extend(drill(k, p3(sx * x, 0.0, 1.8), -Z, 0.15625, 1.2, 0.3)?);
        }
        // the cross holes into the bar's end, on the plane midway between its leaning walls
        for h in [6.75, 8.125, 9.5] {
            let y = -3.33 + 1.0 / lean.cos() + (h - 5.0) * lean.tan();
            cuts.extend(drill(k, p3(sx * 3.5, y, h), -X * sx, 0.21095, 1.2, 0.3)?);
        }
    }
    // the glyphs, 0.08 deep into the face x = 2.5
    for glyph in GLYPHS {
        let mut outline = Path::new(p3(2.7, 0.0, 0.0), Y, Z, glyph[0].1);
        for &(arc, _, to) in glyph.iter() {
            outline = match arc {
                None => outline.line(to),
                Some((c, _, ccw)) => outline.wind(c, to, ccw),
            };
        }
        cuts.push(outline.extruded(k, -X, 0.28)?);
    }
    let cut = cut_each(k, whole, &cuts)?;

    // inches to millimetres
    Ok(k.scale(cut, o, 25.4)?.first()?)
}
