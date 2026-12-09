//! The hull and the deck well cut from it.
use super::nets::{HULL, HULL_KNOTS_U, HULL_KNOTS_V, WELL, WELL_KNOTS_U, WELL_KNOTS_V};
use super::tools::{
    arc, cell, edges, extended_curve, extended_surface, hom, line, prism, ruled, sheet, Seg, Side, H, K,
};
use crate::bench::{boolean, common, p3, v3, P3, V3};
use crate::Refusal;
use cadrs_kernel::native::{NurbsCurve, NurbsSurface, Surface};
use cadrs_kernel::{BodyId, BoolOp, FillCurve, FillSpec, Kernel};
use std::f64::consts::FRAC_PI_2;

/// The hull's side, mirrored for `sign` = −1.
pub fn side(sign: f64) -> Result<NurbsSurface, Refusal> {
    let poles = HULL.iter().map(|row| row.iter().map(|&[x, y, z]| hom(p3(x, sign * y, z))).collect()).collect();
    Ok(NurbsSurface::new(3, 3, HULL_KNOTS_U.to_vec(), HULL_KNOTS_V.to_vec(), poles)?)
}

/// The edge of a sheet at the height `z`.
fn rim(k: &K, body: BodyId, z: f64) -> Result<FillCurve, Refusal> {
    let level = |p: &P3| (p.z - z).abs() < 1e-6;
    let edge = k
        .edges(body)?
        .into_iter()
        .find(|e| level(&e.start) && level(&e.mid) && level(&e.end))
        .ok_or("a sheet has no edge at that height")?;
    Ok(FillCurve::Edge { body, edge: edge.id })
}

/// The two sides, the transom ruled between their stern ends, the keel and the top, sewn.
pub fn sewn(k: &mut K) -> Result<BodyId, Refusal> {
    let (starboard, port) = (side(1.0)?, side(-1.0)?);
    let transom = NurbsSurface::new(
        1,
        3,
        vec![0.0, 0.0, 1.0, 1.0],
        HULL_KNOTS_V.to_vec(),
        vec![port.cps[0].clone(), starboard.cps[0].clone()],
    )?;
    let (starboard, port, transom) = (sheet(k, &starboard)?, sheet(k, &port)?, sheet(k, &transom)?);
    let mut faces = vec![starboard, port, transom];
    for z in [0.0, 30.0] {
        let curves = vec![rim(k, port, z)?, rim(k, transom, z)?, rim(k, starboard, z)?];
        faces.push(k.fill(&FillSpec { curves, source: 1 })?.first()?);
    }
    Ok(k.sew_solid(&faces, 1e-6)?.first()?)
}

/// The hull with its stem and its two transom corners rounded 2.
pub fn outer(k: &mut K) -> Result<BodyId, Refusal> {
    let hull = sewn(k)?;
    let corners = edges(k, hull, |e| (e.start.z - e.end.z).abs() > 25.0)?;
    if corners.len() != 3 {
        return Err(Refusal::from(format!("hull expected three corners, got {}", corners.len())));
    }
    Ok(k.fillet(hull, &corners, 2.0)?.first()?)
}

/// What bounds the well aft: the transom's inner profile over the deck, slid across the boat.
pub fn inner_stern_limit(k: &mut K) -> Result<BodyId, Refusal> {
    let profile = NurbsCurve::new(
        3,
        vec![
            0.292540530324,
            0.292540530324,
            0.292540530324,
            0.292540530324,
            0.33885526461,
            0.33885526461,
            0.342134843652,
            0.342134843652,
            0.342134843652,
            0.342134843652,
        ],
        [
            [-26.70258992952, 9.206513678876],
            [-26.83408351714, 9.63482338652],
            [-26.95363770071, 10.0611412883],
            [-27.06733654718, 10.515530330814],
            [-27.07479441425, 10.545592715886],
            [-27.08219182292, 10.575669545068],
        ]
        .iter()
        .map(|&[x, z]| hom(p3(x, -20.0, z)))
        .collect(),
    )?;
    let profile = extended_curve(&profile, false, 0.05)?;
    let (t0, t1) = profile.range();
    let (low, top) = (profile.point(t0), profile.point(t1));
    let centre = p3(-25.746626656513858, -20.0, 9.500000000012);
    let deck = p3(centre.x, -20.0, 8.5);
    let right = p3(40.0, -20.0, 8.5);
    let right_top = p3(40.0, -20.0, 60.0);
    let clearance = p3(top.x, -20.0, 60.0);
    let round = arc(centre, V3::x(), V3::z(), 1.0, -FRAC_PI_2, (low.z - centre.z).atan2(low.x - centre.x));
    prism(
        k,
        &[
            line(right, deck),
            round,
            Seg::Nurbs(profile),
            line(top, clearance),
            line(clearance, right_top),
            line(right_top, right),
        ],
        V3::y(),
        40.0,
    )
}

/// One side of the well: the body between its wall (run on past its four sides) and the plane
/// y = ∓20 across the boat.
pub fn well_half(k: &mut K, sign: f64) -> Result<BodyId, Refusal> {
    let poles = WELL.iter().map(|row| row.iter().map(|&[x, y, z]| hom(p3(x, sign * y, z))).collect()).collect();
    let wall = NurbsSurface::new(3, 3, WELL_KNOTS_U.to_vec(), WELL_KNOTS_V.to_vec(), poles)?;
    let wall = extended_surface(&wall, Side::UMin, 0.025)?;
    let wall = extended_surface(&wall, Side::UMax, 0.1)?;
    let wall = extended_surface(&wall, Side::VMin, 0.05)?;
    let wall = extended_surface(&wall, Side::VMax, 0.1)?;
    let across = |h: &H| H::new(h.x, -20.0 * sign * h.w, h.z, h.w);
    let mut back = wall.clone();
    for row in &mut back.cps {
        for h in row {
            *h = across(h);
        }
    }
    let ((u0, u1), (v0, v1)) = wall.range();
    let mut faces = vec![sheet(k, &wall)?, sheet(k, &back)?];
    for c in [wall.iso_u_curve(u0), wall.iso_u_curve(u1), wall.iso_v_curve(v0), wall.iso_v_curve(v1)] {
        faces.push(ruled(k, &c, across)?);
    }
    Ok(k.sew_solid(&faces, 1e-6)?.first()?)
}

/// The well's floor and what is over it: the deck, the ramp up to the foredeck and the foredeck,
/// the ramp meeting the deck in a sharp corner and the foredeck in a round of 1.
fn above(k: &mut K) -> Result<BodyId, Refusal> {
    let dp = |x: f64, z: f64| p3(x, -20.0, z);
    let ramp_normal = v3(-0.8167244002192078, 0.0, 0.5770279491381468);
    let forward_normal = v3(-0.2872068857610172, 0.0, 0.9578685738510571);
    let low = dp(5.482111651436, 9.5);
    let high = dp(10.856747283248, 13.641213725189);
    let ramp_start = low - ramp_normal;
    let ramp_end = high + ramp_normal;
    let along = v3(ramp_normal.z, 0.0, -ramp_normal.x);
    let foot = ramp_start + along * ((8.5 - ramp_start.z) / along.z);
    let forward_start = high + forward_normal;
    let forward_d = forward_normal.dot(&v3(27.921970854318023, 0.0, 19.802027304172213));
    let forward = |x: f64| (forward_d - forward_normal.x * x) / forward_normal.z;
    let section = [
        line(dp(-40.0, 8.5), foot),
        line(foot, ramp_end),
        arc(
            high,
            V3::x(),
            V3::z(),
            1.0,
            ramp_normal.z.atan2(ramp_normal.x),
            forward_normal.z.atan2(forward_normal.x),
        ),
        line(forward_start, dp(40.0, forward(40.0))),
        line(dp(40.0, forward(40.0)), dp(40.0, 60.0)),
        line(dp(40.0, 60.0), dp(-40.0, 60.0)),
        line(dp(-40.0, 60.0), dp(-40.0, 8.5)),
    ];
    prism(k, &section, V3::y(), 40.0)
}

/// The well between its walls over its floor, sharp, running on aft past the transom.
pub fn open_sharp(k: &mut K) -> Result<BodyId, Refusal> {
    let (a, b) = (well_half(k, 1.0)?, well_half(k, -1.0)?);
    let above = above(k)?;
    boolean(k, BoolOp::Intersect, a, &[b, above])
}

/// The well's tool: its walls rounded 1 into its floor and the ramp into the deck (a ball at
/// the corner where the three meet), ended aft by the transom's limit and cut off under the
/// sheer's clearance.
pub fn open(k: &mut K) -> Result<BodyId, Refusal> {
    let open = open_sharp(k)?;
    let body = k.get(open)?.clone();
    let wall = |f: &Option<cadrs_kernel::FaceId>| {
        f.is_some_and(|f| matches!(&body.faces()[f.0 as usize].surf, Surface::Nurbs(s) if s.du == 3 && s.dv >= 2))
    };
    let creases = edges(k, open, |e| {
        let floor = (wall(&e.faces[0]) != wall(&e.faces[1])) && e.mid.z > 8.4 && e.mid.z < 18.0 && e.mid.x < 27.0;
        let ramp = (e.start.z - 8.5).abs() < 1e-7 && (e.end.z - 8.5).abs() < 1e-7 && (e.start.y + e.end.y).abs() < 1e-6 && e.mid.x > 0.0;
        floor || ramp
    })?;
    let open = k.fillet(open, &creases, 1.0)?.first()?;
    if std::env::var("BENCHY_STAGE").as_deref() == Ok("open_round") {
        return Ok(open);
    }
    let limit = inner_stern_limit(k)?;
    let cap = cell(
        k,
        &[
            ([-0.35, 0.0, 1.0], 21.0),
            ([1.0, 0.0, 0.0], -50.0),
            ([1.0, 0.0, 0.0], 50.0),
            ([0.0, 1.0, 0.0], -30.0),
            ([0.0, 1.0, 0.0], 30.0),
            ([0.0, 0.0, 1.0], -10.0),
        ],
        p3(0.0, 0.0, 10.0),
    )?;
    boolean(k, BoolOp::Intersect, open, &[limit, cap])
}
