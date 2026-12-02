//! NIST's Complex Test Case 5, built from its features with the dimensions read off the reference
//! (which is written in inches; the solid is built in inches and scaled to millimetres last).
//!
//! A flange of radius 11 and thickness 1 with flats at x = ±10.375 (its outline extruded), a hub
//! of radius 6 up to z = 5 (chamfered 0.25) with a blind bore of radius 5 from below (chamfered
//! 0.375), and a shaft of radius 1.25 from z = 11 to 19. A rib 5.5 wide runs along x over the
//! flange and through the hub, crowned by a cylinder of radius 8 and flat at z = 2.15; every
//! concave edge where rib, hub and flange meet is filleted by 0.25. A milled block stands on the
//! hub (z = 5 to 11) with a foot round of 0.25: a strip 5 wide ending on an arc of radius 5 about
//! (0, −2), and a bar 7 wide and 2 thick leaning 12.5° between two parallel planes. Then the
//! cuts: ten counterbored bolt holes, a slot in each end of the rib with two pointed drill holes
//! in its floor, three pointed cross holes into each side of the bar, and three engraved glyphs.
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{
    boolean_operation, boolean_operation_nary, extrude_profile_brep, fillet_edges, make_arc,
    make_line, revolve_profile_brep, transform_brep,
    AffineTransform, BooleanOperation, BooleanOptions, BrepSolid, NurbsCurve, Vec3,
};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The scale at which the hub's edge against the rib's crown is filleted: at full size (inches)
/// the kernel's blend of that edge misses one of its own floors (1e-7, absolute) by half as much
/// again and refuses.
const SMALL: f64 = 0.1;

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

/// The polyline through `points` (r, z) closed and turned a whole turn about the vertical line
/// through `foot`.
fn turned(foot: Vec3, points: &[(f64, f64)]) -> Result<BrepSolid, Refusal> {
    let at = |(r, z): (f64, f64)| p(foot.x + r, foot.y, z);
    let mut section = Vec::new();
    for k in 0..points.len() {
        section.push(make_line(at(points[k]), at(points[(k + 1) % points.len()]))?);
    }
    Ok(revolve_profile_brep(&section, foot, p(0.0, 0.0, 1.0), TAU)?)
}

/// A drill of radius `r` from `mouth` along `along` (a unit vector) for `depth` to its shoulder,
/// then a 118° point; it starts `lead` before the mouth.
fn drill(mouth: Vec3, along: Vec3, r: f64, depth: f64, lead: f64) -> Result<BrepSolid, Refusal> {
    // any direction square to the drill's
    let side = if along.z.abs() > 0.5 { p(1.0, 0.0, 0.0) } else { p(0.0, 0.0, 1.0) };
    let tip = depth + r / 59f64.to_radians().tan();
    let at = |q: f64, t: f64| mouth.add(side.scale(q)).add(along.scale(t));
    let section = [
        make_line(at(0.0, -lead), at(r, -lead))?,
        make_line(at(r, -lead), at(r, depth))?,
        make_line(at(r, depth), at(0.0, tip))?,
        make_line(at(0.0, tip), at(0.0, -lead))?,
    ];
    Ok(revolve_profile_brep(&section, mouth, along, TAU)?)
}

/// A wall of the block with its foot round, as a slab: everything behind the wall, from z = 5 to
/// 11. The wall passes through `foot` at z = 5 leaning `lean` (radians, toward its outside going
/// up when positive), its outside toward `out` (a horizontal unit vector); the slab runs 20
/// each way along the wall and 20 behind it.
fn wall(foot: Vec3, out: Vec3, lean: f64) -> Result<BrepSolid, Refusal> {
    let z = p(0.0, 0.0, 1.0);
    let along = z.cross(out);
    let at = |d: f64, h: f64| foot.add(out.scale(d)).add(z.scale(h - 5.0)).sub(along.scale(20.0));
    // the wall's outward normal in (d, h), the round's centre 0.25 off the wall and off z = 5
    let (nd, nh) = (lean.cos(), -lean.sin());
    let cd = 0.25 * (1.0 - nh) / nd;
    let (td, th) = (cd - 0.25 * nd, 5.25 - 0.25 * nh);
    let top = (11.0 - 5.0) * lean.tan();
    let section: Vec<NurbsCurve> = vec![
        make_line(at(top, 11.0), at(td, th))?,
        make_arc(at(cd, 5.25), out, z, 0.25, PI - lean, 1.5 * PI)?,
        make_line(at(cd, 5.0), at(-20.0, 5.0))?,
        make_line(at(-20.0, 5.0), at(-20.0, 11.0))?,
        make_line(at(-20.0, 11.0), at(top, 11.0))?,
    ];
    Ok(extrude_profile_brep(&section, along, 40.0)?)
}

fn all(parts: &[BrepSolid], operation: BooleanOperation) -> Result<BrepSolid, Refusal> {
    Ok(boolean_operation_nary(parts, operation)?)
}

pub fn build() -> Result<BrepSolid, Refusal> {
    let (x, y, z) = (p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), p(0.0, 0.0, 1.0));
    let o = p(0.0, 0.0, 0.0);

    // The turned body: flange, hub and bore.
    // The flange, its outline (the circle of radius 11 cut by the flats at x = ±10.375) extruded,
    // and the hub turned on it.
    let yf = (121.0f64 - 10.375 * 10.375).sqrt();
    let a = yf.atan2(10.375);
    let outline = [
        make_line(p(10.375, -yf, 0.0), p(10.375, yf, 0.0))?,
        make_arc(o, x, y, 11.0, a, PI - a)?,
        make_line(p(-10.375, yf, 0.0), p(-10.375, -yf, 0.0))?,
        make_arc(o, x, y, 11.0, PI + a, TAU - a)?,
    ];
    let flange = extrude_profile_brep(&outline, z, 1.0)?;
    let hub = turned(o, &[(0.0, 0.5), (6.0, 0.5), (6.0, 4.75), (5.75, 5.0), (0.0, 5.0)])?;
    let core = boolean_operation(&flange, &hub, BooleanOperation::Union, &BooleanOptions::default())?;
    // The rib along x, crowned by the cylinder of radius 8 about the line y = 0, z = −5.75 and flat at
    // z = 2.15, and the fillets of 0.25 on every concave edge where rib, hub and flange meet.
    //
    // The kernel blends the foot and upright edges of that junction as one group, the hub's edge
    // against the rib's flat, and the hub's edge against its crown, but not all together (where
    // the upright fillet runs into the one over the crown, and where the flat meets the crown),
    // so the junction is what three bodies have in common: one with a rib too tall, its foot and
    // upright edges filleted, and two with a rib too wide, one flat and one crowned right across,
    // the hub's edge against the top filleted. Where the upright fillet meets the crowned one the
    // first body gives the upright fillet's wall and the crowned body cuts it off under its own
    // fillet, and the fillets over the flat and the crown mitre, as in NIST's solid.
    let crown = |yy: f64| -5.75 + (64.0 - yy * yy).sqrt();
    let at = |yy: f64, zz: f64| p(-10.375, yy, zz);
    let join = |a: &BrepSolid, b: &BrepSolid| boolean_operation(a, b, BooleanOperation::Union, &BooleanOptions::default());
    let scaled = |b: &BrepSolid, k: f64| -> Result<BrepSolid, Refusal> {
        Ok(transform_brep(b, AffineTransform::new([k, 0.0, 0.0, 0.0, 0.0, k, 0.0, 0.0, 0.0, 0.0, k, 0.0, 0.0, 0.0, 0.0, 1.0])?, false)?)
    };

    // Too tall: a plain rib up to z = 3, its foot and upright edges and the hub's foot filleted.
    let tall = extrude_profile_brep(
        &[
            make_line(at(-2.75, 0.5), at(2.75, 0.5))?,
            make_line(at(2.75, 0.5), at(2.75, 3.0))?,
            make_line(at(2.75, 3.0), at(-2.75, 3.0))?,
            make_line(at(-2.75, 3.0), at(-2.75, 0.5))?,
        ],
        x,
        20.75,
    )?;
    let hub_x = (36.0f64 - 2.75 * 2.75).sqrt();
    let mut low = vec![p(0.0, 6.0, 1.0), p(0.0, -6.0, 1.0)];
    for sx in [1.0, -1.0] {
        for sy in [1.0, -1.0] {
            low.push(p(sx * 8.0, sy * 2.75, 1.0));
            low.push(p(sx * hub_x, sy * 2.75, 1.4));
        }
    }
    let too_tall = fillet_edges(&join(&core, &tall)?, &low, None, 0.25, false, None)?;

    // Too wide, twice (|y| <= 3.3): a rib flat at z = 2.15 with the hub's edge against the flat
    // filleted (a torus), and a rib crowned right across with the hub's edge against the crown
    // filleted. What they have in common has the rib's real top, and the two fillets mitred
    // where the flat meets the crown. The kernel blends the hub against the crown at a tenth of the
    // size (see SMALL), so that body is scaled down for its fillets and back.
    let fs = SMALL;
    let block_of = |top: f64| -> Result<BrepSolid, Refusal> {
        Ok(extrude_profile_brep(
            &[
                make_line(at(-3.3, 0.5), at(3.3, 0.5))?,
                make_line(at(3.3, 0.5), at(3.3, top))?,
                make_line(at(3.3, top), at(-3.3, top))?,
                make_line(at(-3.3, top), at(-3.3, 0.5))?,
            ],
            x,
            20.75,
        )?)
    };
    let flat_topped = fillet_edges(&join(&core, &block_of(2.15)?)?, &[p(6.0, 0.0, 2.15), p(-6.0, 0.0, 2.15)], None, 0.25, false, None)?;
    let a0 = (crown(3.3) + 5.75).atan2(3.3);
    let round_topped = extrude_profile_brep(
        &[
            make_line(at(-3.3, 0.5), at(3.3, 0.5))?,
            make_line(at(3.3, 0.5), at(3.3, crown(3.3)))?,
            make_arc(at(0.0, -5.75), y, z, 8.0, a0, PI - a0)?,
            make_line(at(-3.3, crown(3.3)), at(-3.3, 0.5))?,
        ],
        x,
        20.75,
    )?;
    let mut crowned_body = scaled(&join(&core, &round_topped)?, fs)?;
    // (the hub's seam at +x parts the edge there in two; at −x it is one edge)
    let on_crown = |sx: f64, sy: f64| p(sx * 32f64.sqrt(), sy * 2.0, crown(2.0)).scale(fs);
    crowned_body = fillet_edges(&crowned_body, &[on_crown(1.0, 1.0), on_crown(1.0, -1.0)], None, 0.25 * fs, false, None)?;
    crowned_body = fillet_edges(&crowned_body, &[on_crown(-1.0, 1.0)], None, 0.25 * fs, false, None)?;
    let crowned_body = scaled(&crowned_body, 1.0 / fs)?;
    // a ring over the hub's foot fillet, which the wide bodies have not got
    let ring = turned(o, &[(5.5, 0.9), (6.5, 0.9), (6.5, 1.4), (5.5, 1.4)])?;
    let solid = all(&[too_tall, join(&flat_topped, &ring)?, join(&crowned_body, &ring)?], BooleanOperation::Intersect)?;
    // the blind bore from below, chamfered at its mouth
    let bore = turned(o, &[(0.0, -0.5), (5.875, -0.5), (5.0, 0.375), (5.0, 4.0), (0.0, 4.0)])?;
    let filleted = boolean_operation(&solid, &bore, BooleanOperation::Subtract, &BooleanOptions::default())?;

    // The block: a strip under the arc and a leaning bar, each wall with its foot round.
    let lean = 12.5f64.to_radians();
    let centre = p(0.0, -2.0, 0.0);
    let rat = |r: f64, h: f64| p(r, -2.0, h);
    let round = [
        make_line(rat(5.0, 11.0), rat(5.0, 5.25))?,
        make_arc(rat(5.25, 5.25), x, z, 0.25, PI, 1.5 * PI)?,
        make_line(rat(5.25, 5.0), rat(0.0, 5.0))?,
        make_line(rat(0.0, 5.0), rat(0.0, 11.0))?,
        make_line(rat(0.0, 11.0), rat(5.0, 11.0))?,
    ];
    let disc = revolve_profile_brep(&round, centre, z, TAU)?;
    let strip = all(
        &[disc, wall(p(2.5, 0.0, 5.0), x, 0.0)?, wall(p(-2.5, 0.0, 5.0), x.scale(-1.0), 0.0)?],
        BooleanOperation::Intersect,
    )?;
    // The bar's front wall passes 2 in front of the back one, which stands on y = −3.33 at z = 5;
    // both lean 12.5° toward +y going up.
    let front = -3.33 + 2.0 / lean.cos();
    let bar = all(
        &[wall(p(0.0, front, 5.0), y, lean)?, wall(p(3.5, 0.0, 5.0), x, 0.0)?, wall(p(-3.5, 0.0, 5.0), x.scale(-1.0), 0.0)?],
        BooleanOperation::Intersect,
    )?;
    let both = boolean_operation(&strip, &bar, BooleanOperation::Union, &BooleanOptions::default())?;
    let block = boolean_operation(&both, &wall(p(0.0, -3.33, 5.0), y.scale(-1.0), -lean)?, BooleanOperation::Intersect, &BooleanOptions::default())?;

    // The shaft with its foot round on the block's top and its chamfered end.
    let srat = |r: f64, h: f64| p(r, 0.0, h);
    let shaft_section = [
        make_line(srat(1.25, 18.75), srat(1.25, 11.25))?,
        make_arc(srat(1.5, 11.25), x, z, 0.25, PI, 1.5 * PI)?,
        make_line(srat(1.5, 11.0), srat(0.0, 11.0))?,
        make_line(srat(0.0, 11.0), srat(0.0, 19.0))?,
        make_line(srat(0.0, 19.0), srat(1.0, 19.0))?,
        make_line(srat(1.0, 19.0), srat(1.25, 18.75))?,
    ];
    let shaft = revolve_profile_brep(&shaft_section, o, z, TAU)?;
    let topped = boolean_operation(&block, &shaft, BooleanOperation::Union, &BooleanOptions::default())?;
    let whole = boolean_operation(&filleted, &topped, BooleanOperation::Union, &BooleanOptions::default())?;

    // The cuts.
    let mut parts = vec![whole];
    // ten bolt holes on the circle of radius 8.75, counterbored from z = 0.5
    for k in [1, 2, 3, 4, 5, 7, 8, 9, 10, 11] {
        let a = k as f64 * PI / 6.0;
        parts.push(turned(
            p(8.75 * a.cos(), 8.75 * a.sin(), 0.0),
            &[(0.0, -0.5), (0.375, -0.5), (0.375, 0.5), (0.75, 0.5), (0.75, 1.5), (0.0, 1.5)],
        )?);
    }
    for sx in [1.0, -1.0] {
        // the end slot: 1.5 wide, its floor at z = 1.8, a round end about (±8, 0)
        let s = |xx: f64, yy: f64| p(sx * xx, yy, 1.8);
        let slot = [
            make_line(s(8.0, -sx * 0.75), s(11.0, -sx * 0.75))?,
            make_line(s(11.0, -sx * 0.75), s(11.0, sx * 0.75))?,
            make_line(s(11.0, sx * 0.75), s(8.0, sx * 0.75))?,
            make_arc(s(8.0, 0.0), x.scale(sx), y.scale(sx), 0.75, -FRAC_PI_2 - PI, -FRAC_PI_2)?,
        ];
        parts.push(extrude_profile_brep(&slot, z, 1.0)?);
        for xx in [8.0, 9.25] {
            parts.push(drill(p(sx * xx, 0.0, 1.8), z.scale(-1.0), 0.15625, 1.2, 0.3)?);
        }
        // the cross holes into the bar's side, on the plane midway between its leaning walls
        for h in [6.75, 8.125, 9.5] {
            let yy = -3.33 + 1.0 / lean.cos() + (h - 5.0) * lean.tan();
            parts.push(drill(p(sx * 3.5, yy, h), x.scale(-sx), 0.21095, 1.2, 0.3)?);
        }
    }
    // the glyphs, 0.08 deep into the face x = 2.5
    for glyph in GLYPHS {
        let g = |(yy, zz): (f64, f64)| p(2.7, yy, zz);
        let mut outline = Vec::new();
        for &(arc, from, to) in glyph.iter() {
            match arc {
                None => outline.push(make_line(g(from), g(to))?),
                Some((c, r, ccw)) => {
                    let (a, b) = ((from.1 - c.1).atan2(from.0 - c.0), (to.1 - c.1).atan2(to.0 - c.0));
                    if ccw {
                        let b = if b <= a { b + TAU } else { b };
                        outline.push(make_arc(g(c), y, z, r, a, b)?);
                    } else {
                        let a = if a <= b { a + TAU } else { a };
                        outline.push(make_arc(g(c), y, z, r, b, a)?.reversed()?);
                    }
                }
            }
        }
        parts.push(extrude_profile_brep(&outline, x.scale(-1.0), 0.28)?);
    }
    let cut = all(&parts, BooleanOperation::Subtract)?;

    // inches to millimetres
    let s = 25.4;
    let scale = AffineTransform::new([
        s, 0.0, 0.0, 0.0, //
        0.0, s, 0.0, 0.0, //
        0.0, 0.0, s, 0.0, //
        0.0, 0.0, 0.0, 1.0,
    ])?;
    Ok(transform_brep(&cut, scale, false)?)
}
