//! The boat put together: the hull under its sheer, its rail and its well; the wheelhouse, the
//! chimney, the cargo box, the openings and the fittings; the lettering.
use super::tools::{arc, cell, creases_on, edges, line, on, on_section, prism, sheet, surfaces, Seg, K};
use super::{hawse_bridge, hawse_profiles, hull, keel_glyphs, rails, stern_glyphs, wall_glyphs};
use crate::bench::{common, cut, cut_each, cylinder, p3, revolve, union, union_each, v3, P3, V3};
use crate::Refusal;
use cadrs_kernel::native::NurbsCurve;
use cadrs_kernel::{Axis, BodyId, EdgeId, Kernel, PathCurve, Pick, Plane, Profile, SplitTool, ThickenSpec};
use rails::{circle, sp, FOREDECK, RAMP, SHEER_CENTRE, SHEER_RADIUS};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// `body` with `picks` rounded to `radius`. With `BENCHY_SKIP` set (to see how far a boat with a
/// refused round gets) the round is left sharp and said on stderr.
pub fn round(k: &mut K, body: BodyId, picks: &[EdgeId], radius: f64, what: &str) -> Result<BodyId, Refusal> {
    if picks.is_empty() {
        return Err(Refusal::from(format!("{what}: no edge to round")));
    }
    match k.fillet(body, picks, radius) {
        Ok(r) => Ok(r.first()?),
        Err(e) if std::env::var("BENCHY_SKIP").is_ok() => {
            eprintln!("SKIPPED {what} ({} edges, r {radius}): {e}", picks.len());
            Ok(body)
        }
        Err(e) => Err(Refusal::from(format!("{what}: {e}"))),
    }
}

/// What `op` makes of `body`. With `BENCHY_SKIP` set a step the kernel refuses is left out and
/// said on stderr.
pub fn attempt(
    k: &mut K,
    what: &str,
    body: BodyId,
    op: impl FnOnce(&mut K) -> Result<BodyId, Refusal>,
) -> Result<BodyId, Refusal> {
    match op(k) {
        Ok(b) => Ok(b),
        Err(e) if std::env::var("BENCHY_SKIP").is_ok() => {
            eprintln!("SKIPPED {what}: {e}");
            Ok(body)
        }
        Err(e) => Err(Refusal::from(format!("{what}: {e}"))),
    }
}

/// The gunwale's top in section (the sheer's arc aft, the two rounds of 2 either end of the
/// ramp, the foredeck) and the rail's underside 1.7 below it, each closed over the boat.
fn sections() -> (Vec<Seg>, Vec<Seg>) {
    let bow = |x: f64| (17.52593293781024 + 0.28720688576101716 * x) / 0.9578685738510573;
    let centre = sp(SHEER_CENTRE[0], SHEER_CENTRE[1]);
    let aft_z = centre.z - (SHEER_RADIUS.powi(2) - (-31.0 - centre.x).powi(2)).sqrt();
    let aft = circle(centre, SHEER_RADIUS, sp(-31.0, aft_z), sp(4.160209751603, 14.307343595602));
    let lower = circle(
        sp(3.631671385571, 16.236241518156),
        2.0,
        sp(4.160209751603, 14.307343595602),
        sp(5.265120186009, 15.082185619879),
    );
    let upper = circle(
        sp(10.797214604128387, 19.446266249520868),
        2.0,
        sp(9.163765803691, 20.600322147795),
        sp(10.222800832607, 21.362003397221),
    );
    let profile = vec![
        aft,
        lower.clone(),
        line(lower.end(), upper.start()),
        upper.clone(),
        line(upper.end(), sp(32.0, bow(32.0))),
        line(sp(32.0, bow(32.0)), sp(32.0, 60.0)),
        line(sp(32.0, 60.0), sp(-31.0, 60.0)),
        line(sp(-31.0, 60.0), sp(-31.0, aft_z)),
    ];
    let (n, nb) = (V3::from(RAMP), V3::from(FOREDECK));
    let radius = SHEER_RADIUS + 1.7;
    let gap = n.dot(&centre.coords) - (2.7026905107585595 + 3.0);
    let foot = centre - n * gap;
    let fillet = foot + v3(-n.z, 0.0, n.x) * ((radius - 3.0).powi(2) - gap.powi(2)).sqrt();
    let join = centre + (fillet - centre).normalize() * radius;
    let end = fillet - n * 3.0;
    let upper_bottom = sp(11.538404141692, 18.415722719741);
    let upper_start = upper_bottom + n * 1.5;
    let upper_end = upper_bottom + nb * 1.5;
    let left = sp(-31.0, centre.z - (radius.powi(2) - (-31.0 - centre.x).powi(2)).sqrt());
    let right = sp(32.0, (15.8259329378074 - nb.x * 32.0) / nb.z);
    let underside = vec![
        circle(centre, radius, left, join),
        circle(fillet, 3.0, join, end),
        line(end, upper_start),
        circle(upper_bottom, 1.5, upper_start, upper_end),
        line(upper_end, right),
        line(right, sp(32.0, 60.0)),
        line(sp(32.0, 60.0), sp(-31.0, 60.0)),
        line(sp(-31.0, 60.0), left),
    ];
    (profile, underside)
}

/// The hawse pipes' pads: the hull's side inside each outline, thickened 0.3 outward.
fn hawse_bosses(k: &mut K) -> Result<Vec<BodyId>, Refusal> {
    let mut pads = Vec::new();
    for (i, outline) in hawse_profiles::outlines()?.into_iter().enumerate() {
        let sign = if i == 0 { -1.0 } else { 1.0 };
        let side = sheet(k, &hull::side(sign)?)?;
        let whole = k.faces(side)?[0].id;
        let axis = v3(0.7071067811866493, sign * 0.6984011233336535, -0.11061587104094556);
        // (A closed curve inside a face is no cut to cadrs's split by curves: the outline slid
        // through the side cuts it instead.)
        let tube = k.extrude_curves(&[PathCurve::Bspline(outline.to_bspline())], axis, -1.0, 1.0, 0)?.first()?;
        let split = k.split_faces(side, &[whole], &SplitTool::Body(tube))?.first()?;
        let centre = p3(24.198656672801327, sign * 4.574626653109219, 20.86803163687767);
        let pad = k.face_at(split, centre)?;
        let outward = k.face_normals_at(split, pad, &[centre])?[0].dot(&axis) > 0.0;
        let (along, against) = if outward { (0.3, 0.0) } else { (0.0, 0.3) };
        pads.push(k.thicken_surfaces(&ThickenSpec::of_faces(split, &[pad], along, against))?.first()?);
    }
    Ok(pads)
}

/// The hawse pipes' bridges over the foredeck and their bores, each side's.
fn hawse_tools(k: &mut K) -> Result<Vec<BodyId>, Refusal> {
    let mut tools = Vec::new();
    for (i, bridge) in hawse_bridge::tools(k)?.into_iter().enumerate() {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let axis = v3(0.7071067811866493, 0.6984011233336535 * side, -0.11061587104094556);
        let centre = p3(24.198656672801327, 4.574626653109219 * side, 20.86803163687767);
        tools.push(cylinder(k, centre - axis * 3.0, axis, 2.0, 6.0)?);
        tools.push(bridge);
    }
    Ok(tools)
}

/// The upright creases left where the rim's round ends: the well's two stern corners and its
/// stem, rounded 0.6.
fn vertical_corners(k: &mut K, body: BodyId) -> Result<BodyId, Refusal> {
    let picks = edges(k, body, |e| {
        let (a, b, mid) = (e.start, e.end, e.mid);
        let rises = (a.z - b.z).abs() > 1e-5;
        let at_stern = (-27.6..=-25.5).contains(&mid.x)
            && (7.5..=9.8).contains(&mid.y.abs())
            && (8.49..=11.5).contains(&mid.z)
            && rises;
        let at_bow = mid.x > 20.0 && a.y.abs() < 1e-5 && b.y.abs() < 1e-5 && mid.y.abs() < 1e-5 && rises;
        (at_stern || at_bow) && !e.smooth && e.faces.iter().all(Option::is_some)
    })?;
    round(k, body, &picks, 0.6, "upright corners")
}

/// The hull under its sheer with its rail, its hawse pads and its well.
pub fn shell(k: &mut K) -> Result<BodyId, Refusal> {
    let debug = std::env::var("BENCHY_DEBUG").is_ok();
    let hull = hull::outer(k)?;
    let outer = surfaces(k, hull)?;
    let (profile, underside) = sections();
    let over = prism(k, &underside, V3::y(), 40.0)?;
    let hull = cut(k, hull, over)?;
    if debug {
        eprintln!("hull under the rail {}", super::tools::volume(k, hull)?);
    }
    let (rail, _) = rails::continuous(k)?;
    let hull = union(k, hull, rail)?;
    // (next.BREP rounds the shoulder on the hull with the sharp rail and unites the round's
    // fill with the finished shell.)
    let shoulders = creases_on(k, hull, &outer, |e| on_section(&underside[..5], &e.mid))?;
    let hull = round(k, hull, &shoulders, 0.2, "hull rail shoulder")?;
    let pads = hawse_bosses(k)?;
    if debug {
        for &p in &pads {
            eprintln!("pad {}", super::tools::volume(k, p)?);
        }
    }
    let hull = union_each(k, hull, &pads)?;
    if debug {
        eprintln!("hull with rail and pads {}", super::tools::volume(k, hull)?);
    }
    let open = hull::open(k)?;
    let mut well = surfaces(k, open)?;
    let mut hull = attempt(k, "hull less its well", hull, |k| cut(k, hull, open))?;
    // (next.BREP unites the hawse tools with the well's before the cut; cadrs's union of them
    // is refused, so they are cut one after the other.)
    for tool in hawse_tools(k)? {
        well.extend(surfaces(k, tool)?);
        hull = attempt(k, "hull less a hawse bridge and bore", hull, |k| cut(k, hull, tool))?;
    }
    if debug {
        eprintln!("hull with its well {}", super::tools::volume(k, hull)?);
    }
    // (next.BREP rounds the rims first and mitres the corners' rounds into them.)
    let hull = vertical_corners(k, hull)?;
    let inner_rims = creases_on(k, hull, &well, |e| on_section(&profile[..5], &e.mid))?;
    round(k, hull, &inner_rims, 0.2, "inner rail round")
}

/// The wheelhouse's room, between the inner planes of its walls.
pub fn cabin_room(k: &mut K) -> Result<BodyId, Refusal> {
    cell(
        k,
        &[
            ([0.0, 0.0, 1.0], 8.5),
            ([0.0, 0.0, 1.0], 36.6136507064),
            ([-0.999657324976, 0.0, -0.02617694830785], 4.775097214215193),
            ([-0.996917333733, 0.0, 0.07845909572786], -8.299188357376673),
            ([0.05545101143225, -0.998118205779, 0.02617694830789], -5.152480459862143),
            ([0.05545101143225, 0.998118205779, 0.02617694830789], -5.152480459862143),
        ],
        p3(3.0, 0.0, 20.0),
    )
}

/// The chimney, about the upright line x = −4, y = 0: radius 3.02 up to 44.72 on a two-degree
/// cone, out to 3.5 through two rounds of 0.3, up to 47.7, a lip of 0.3 into the top z = 48;
/// and its bore, radius 1.5 down to z = 37.
pub fn chimney(k: &mut K) -> Result<(BodyId, BodyId), Refusal> {
    let at = |r: f64, z: f64| p3(-4.0 + r, 0.0, z);
    let (x, z) = (V3::x(), V3::z());
    let (r0, z0) = (3.31949250452, 44.71201909779);
    let (r1, z1) = (3.2, 45.3);
    let (join_r, join_z): (f64, f64) = (3.25974625226, 45.006009548895);
    let lower = arc(at(r0, z0), x, z, 0.3, PI - 2.0f64.to_radians(), (join_z - z0).atan2(join_r - r0));
    let upper = arc(at(r1, z1), x, z, 0.3, (join_z - z1).atan2(join_r - r1), 0.0);
    let lip = arc(at(3.2, 47.7), x, z, 0.3, 0.0, FRAC_PI_2);
    let bottom = at(2.75 + 2.0f64.to_radians().tan(), 38.0);
    let profile = [
        line(at(0.0, 38.0), bottom),
        line(bottom, lower.start()),
        lower,
        upper,
        line(at(3.5, 45.3), at(3.5, 47.7)),
        lip,
        line(at(3.2, 48.0), at(0.0, 48.0)),
        line(at(0.0, 48.0), at(0.0, 38.0)),
    ];
    let plane = Plane::new(p3(-4.0, 0.0, 0.0), x, -V3::y());
    let stack = revolve(k, &Profile::of(plane, vec![on(&plane, &profile)?]), Axis::new(p3(-4.0, 0.0, 0.0), z), None)?;
    let bore = cylinder(k, p3(-4.0, 0.0, 37.0), z, 1.5, 12.0)?;
    Ok((stack, bore))
}

/// The cargo box's coaming (|y| ≤ 6 from x = −18 to the wheelhouse, its back corners rounded
/// 1.285, from the deck to z = 15.5, its sides drafted 5°) and its hold.
pub fn hold(k: &mut K) -> Result<(BodyId, BodyId), Refusal> {
    let (r, back, front, half) = (1.285, -17.99837560406, -6.0, 5.998375604067);
    let z = 8.5;
    let p = |x: f64, y: f64| p3(x, y, z);
    let outline = [
        line(p(front, -half), p(front, half)),
        line(p(front, half), p(back + r, half)),
        arc(p(back + r, half - r), V3::y(), -V3::x(), r, 0.0, FRAC_PI_2),
        line(p(back, half - r), p(back, -half + r)),
        arc(p(back + r, -half + r), -V3::x(), -V3::y(), r, 0.0, FRAC_PI_2),
        line(p(back + r, -half), p(front, -half)),
    ];
    let upright = prism(k, &outline, V3::z(), 15.5 - z)?;
    let (sn, cs) = 5.0f64.to_radians().sin_cos();
    let side_d = 4.775149677103197;
    let back_d = 16.729486054195185;
    let drafted = cell(
        k,
        &[
            ([0.0, 0.0, 1.0], z),
            ([0.0, 0.0, 1.0], 15.5),
            ([1.0, 0.0, 0.0], front),
            ([-cs, 0.0, -sn], back_d),
            ([0.0, cs, -sn], side_d),
            ([0.0, -cs, -sn], side_d),
        ],
        p3(-12.0, 0.0, 10.0),
    )?;
    let zm = 12.0;
    let xm = -(back_d + sn * zm) / cs;
    let ym = (side_d + sn * zm) / cs;
    let corners = k.edges_at(drafted, &[p3(xm, ym, zm), p3(xm, -ym, zm)])?;
    let drafted = round(k, drafted, &corners, r, "coaming draft corners")?;
    let coaming = common(k, upright, drafted)?;
    let hold = cell(
        k,
        &[
            ([0.0, 0.0, 1.0], 6.5),
            ([0.0, 0.0, 1.0], 16.0),
            ([1.0, 0.0, 0.0], -15.99783683962),
            ([1.0, 0.0, 0.0], -8.994837046651),
            ([0.0, 1.0, 0.0], 3.997836839629),
            ([0.0, 1.0, 0.0], -3.997836839629),
        ],
        p3(-12.0, 0.0, 10.0),
    )?;
    Ok((coaming, hold))
}

/// An arch of `radius` about `centre` over its legs 35 down, on the plane square to `inward`,
/// slid `depth` along it.
fn tilted_arch(k: &mut K, centre: P3, inward: V3, radius: f64, depth: f64) -> Result<BodyId, Refusal> {
    let inward = inward.normalize();
    let up = (V3::z() - inward * inward.z).normalize();
    let along = up.cross(&inward).normalize();
    let point = |x: f64, z: f64| centre + along * x + up * z;
    let profile = [
        line(point(-radius, -35.0), point(radius, -35.0)),
        line(point(radius, -35.0), point(radius, 0.0)),
        arc(centre, along, up, radius, 0.0, PI),
        line(point(-radius, 0.0), point(-radius, -35.0)),
    ];
    prism(k, &profile, inward, depth)
}

/// A door's frame: the arch of `radius` about `centre` over legs that lean with the door's
/// jambs.
fn leaning_frame_arch(k: &mut K, centre: P3, inward: V3, side: f64, radius: f64, depth: f64) -> Result<BodyId, Refusal> {
    let inward = inward.normalize();
    let up = (V3::z() - inward * inward.z).normalize();
    let along = up.cross(&inward).normalize();
    let aft = v3(0.998118416142, 0.05610004451364 * side, 0.02474696677265).normalize();
    let fore = v3(-0.995376852441, -0.05320150821483 * side, 0.07996574984009).normalize();
    let a = centre - aft * radius;
    let b = centre - fore * radius;
    let down = |normal: V3| {
        let d = inward.cross(&normal).normalize();
        if d.z > 0.0 { -d } else { d }
    };
    let low_a = a + down(aft) * 50.0;
    let low_b = b + down(fore) * 50.0;
    let angle = |p: P3| {
        let q = p - centre;
        q.dot(&up).atan2(q.dot(&along))
    };
    let (aa, bb) = (angle(a), angle(b));
    let delta = (aa - bb).rem_euclid(TAU);
    let head = if (bb + delta * 0.5).sin() > 0.0 {
        arc(centre, along, up, radius, bb, bb + delta)
    } else {
        arc(centre, along, up, radius, aa + TAU - delta, aa)
    };
    prism(k, &[line(low_a, low_b), line(low_b, b), head, line(a, low_a)], inward, depth)
}

/// The rectangle |y| ≤ `half` + r, 0 ≤ t ≤ `height` with its corners rounded r = 0.5, in the
/// plane through `origin` spanned by `across` and `up`.
fn rounded_window(origin: P3, across: V3, up: V3, half: f64, low: f64, high: f64) -> Vec<Seg> {
    let at = |y: f64, t: f64| origin + across * y + up * t;
    let q = FRAC_PI_2;
    vec![
        line(at(-half, low - 0.5), at(half, low - 0.5)),
        arc(at(half, low), across, up, 0.5, -q, 0.0),
        line(at(half + 0.5, low), at(half + 0.5, high)),
        arc(at(half, high), across, up, 0.5, 0.0, q),
        line(at(half, high + 0.5), at(-half, high + 0.5)),
        arc(at(-half, high), across, up, 0.5, q, 2.0 * q),
        line(at(-half - 0.5, high), at(-half - 0.5, low)),
        arc(at(-half, low), across, up, 0.5, 2.0 * q, 3.0 * q),
    ]
}

/// What the wheelhouse's openings add (each door's frame proud of its wall, the back window's
/// bezel, the front window's frame) and what they cut (the doors, the round window, the front
/// window).
pub fn openings(k: &mut K) -> Result<(Vec<BodyId>, Vec<BodyId>), Refusal> {
    let (mut added, mut cuts) = (Vec::new(), Vec::new());
    for side in [1.0f64, -1.0] {
        let outward = v3(-0.05545101143225, 0.998118205779 * side, -0.02617694830789).normalize();
        let centre = p3(2.042772170971, 8.29949186583 * side, 27.433285144133);
        let frame = leaning_frame_arch(k, centre, -outward, side, 6.0, 5.0)?;
        let skin = cell(
            k,
            &[
                ([-0.05545101143225, 0.998118205779 * side, -0.02617694830789], 7.452480459860072),
                ([0.0, 1.0 * side, 0.0], 6.0),
                ([1.0, 0.0, 0.0], -10.0),
                ([1.0, 0.0, 0.0], 14.0),
                ([0.0, 0.0, 1.0], 8.5),
                ([0.0, 0.0, 1.0], 40.0),
            ],
            p3(2.0, 7.0 * side, 20.0),
        )?;
        added.push(common(k, frame, skin)?);
        let (d0, d1) = if side > 0.0 { (4.0, 10.0) } else { (-10.0, -4.0) };
        let jambs = cell(
            k,
            &[
                ([0.998118416142, 0.05610004451364 * side, 0.02474696677265], -1.3165790171329144),
                ([-0.995376852441, -0.05320150821483 * side, 0.07996574984009], -4.781150401344379),
                ([0.0, 1.0, 0.0], d0),
                ([0.0, 1.0, 0.0], d1),
                ([0.0, 0.0, 1.0], 8.5),
                ([0.0, 0.0, 1.0], 40.0),
            ],
            p3(2.0, 0.5 * (d0 + d1), 20.0),
        )?;
        let arch = tilted_arch(k, centre + outward * 0.5, -outward, 4.5, 6.0)?;
        cuts.push(common(k, arch, jambs)?);
    }
    let axis = v3(0.999657324976, 0.0, 0.02617694830785).normalize();
    let centre = p3(-7.790651624672, 0.0, 27.233302382696);
    added.push(cylinder(k, centre, axis, 6.0, 0.6)?);
    cuts.push(cylinder(k, centre - axis * 0.5, axis, 4.5, 3.5)?);
    let normal = v3(0.996917333733126, 0.0, -0.07845909572787);
    let vertical = v3(0.07845909572787, 0.0, 0.996917333733126);
    let bottom = p3(12.490533486586259, 0.0, 23.61410063150852);
    let top = p3(13.395159604432356, 0.0, 35.10846529454841);
    let height = (top - bottom).dot(&vertical);
    let frame = rounded_window(bottom, V3::y(), vertical, 6.25, 0.0, height);
    added.push(prism(k, &frame, -normal, 0.35)?);
    let (low, high) = (24.610933473784, 34.111648144249);
    let window = rounded_window(p3(8.5, 0.0, 0.0), V3::y(), V3::z(), 4.75, low + 0.5, high - 0.5);
    cuts.push(prism(k, &window, V3::x(), 8.0)?);
    Ok((added, cuts))
}

/// The console under the front window and the wheel on it: radius 5, 1.5 thick, sunk 0.5
/// between its rim and its hub of radius 1.25.
fn console(k: &mut K) -> Result<Vec<BodyId>, Refusal> {
    let n = v3(-0.9969173337331253, 0.0, 0.07845909572787993);
    let lower = cell(
        k,
        &[
            ([0.0, 0.0, 1.0], 8.5),
            ([0.0, 0.0, 1.0], 20.5),
            ([n.x, n.y, n.z], -5.80689502304432),
            ([n.x, n.y, n.z], -8.299188357376673),
            ([0.05545101143225, 0.998118205779, 0.02617694830789], -5.152480459862143),
            ([0.05545101143225, -0.998118205779, 0.02617694830789], -5.152480459862143),
        ],
        p3(8.5, 0.0, 14.0),
    )?;
    let axis = -n;
    let measured = p3(6.621934062350597, 0.0, 19.688932343923852);
    let front = measured + n * (-5.056895023043873 - n.dot(&measured.coords));
    let wheel = cylinder(k, front, axis, 5.0, 1.5)?;
    let cut_origin = front - axis * 0.1;
    let ring = cylinder(k, cut_origin, axis, 3.5, 0.6)?;
    let hub = cylinder(k, cut_origin - axis * 0.1, axis, 1.25, 0.8)?;
    let recess = cut(k, ring, hub)?;
    let wheel = cut(k, wheel, recess)?;
    Ok(vec![lower, wheel])
}

/// The stern's plaque: the transom's face inside a rounded rectangle, 0.1 proud, its letters
/// cut through.
pub fn plaque(k: &mut K) -> Result<BodyId, Refusal> {
    let controls = [
        [-25.0, 0.0],
        [-26.57777641107, 3.312625466187],
        [-29.69677916398, 9.861137584807],
        [-30.07483415706, 19.999488379495],
        [-30.02492292061, 26.66940917105],
        [-30.0, 30.0],
    ];
    let curve = NurbsCurve::new(
        3,
        vec![0.0, 0.0, 0.0, 0.0, 0.33885526461, 0.669860758304, 1.0, 1.0, 1.0, 1.0],
        controls.iter().map(|p| super::tools::hom(p3(p[0], -8.0, p[1]))).collect(),
    )?;
    let (a, b) = (curve.point(0.0), curve.point(1.0));
    let upper = p3(-20.0, -8.0, 30.0);
    let lower = p3(-20.0, -8.0, 0.0);
    let mut witness = curve.point(0.22);
    witness.y = 0.0;
    let body = prism(k, &[Seg::Nurbs(curve), line(b, upper), line(upper, lower), line(lower, a)], V3::y(), 16.0)?;
    let direction = v3(0.923685292969278, 0.0, 0.38315203190411556);
    let up = v3(-direction.z, 0.0, direction.x);
    let bottom = 15.280047115062693;
    let outline = rounded_window(p3(0.0, 0.0, 0.0) - direction * 25.0, V3::y(), up, 6.5, bottom + 0.5, bottom + 2.5);
    let domain = prism(k, &outline, direction, 4.0)?;
    let trimmed = common(k, body, domain)?;
    let face = k.face_at(trimmed, witness)?;
    let panel = k.thicken_surfaces(&ThickenSpec::of_faces(trimmed, &[face], 0.1, 0.0))?.first()?;
    let letters = stern_glyphs::cutters(k)?;
    cut_each(k, panel, &letters)
}

/// The rod holder's base rounded 0.2 where it stands on the deck.
pub fn stern_base_round(k: &mut K, body: BodyId) -> Result<BodyId, Refusal> {
    let up = v3(-0.2804565499669897, 0.0, 0.9598667217799633);
    let top = p3(-27.13424104042, 0.000000000891735, 12.474835774703);
    let picks = edges(k, body, |e| {
        let q = e.mid - top;
        let h = q.dot(&up);
        ((q - up * h).norm() - 1.75).abs() <= 1e-6 && h < -0.2 && h > -5.1 && !e.smooth && e.faces.iter().all(Option::is_some)
    })?;
    round(k, body, &picks, 0.2, "stern base round")
}

/// The console, the wheel and the rod holder's boss with its rim rounded.
pub fn fittings(k: &mut K) -> Result<Vec<BodyId>, Refusal> {
    let mut fitted = console(k)?;
    let up = v3(-0.2804565499669897, 0.0, 0.9598667217799633);
    let top = p3(-27.13424104042, 0.000000000891735, 12.474835774703);
    let boss = cylinder(k, top, -up, 1.75, 5.0)?;
    let rim = k.edges_at(boss, &[top + v3(0.0, 1.75, 0.0)])?;
    fitted.push(round(k, boss, &rim, 0.1, "rod holder's rim")?);
    Ok(fitted)
}

/// The rod holder's and the stern tube's bores, and the letters cut in the keel and the walls.
pub fn engravings(k: &mut K) -> Result<Vec<BodyId>, Refusal> {
    let up = v3(-0.2804565499669897, 0.0, 0.9598667217799633);
    let mut tools = vec![
        cylinder(k, p3(-24.89058864068, 0.000000000891746, 4.795902000464), up, 1.0, 10.0)?,
        cylinder(k, p3(-20.0, 0.0, 1.6), -V3::x(), 1.0, 9.0)?,
    ];
    tools.extend(keel_glyphs::cutters(k)?);
    tools.extend(wall_glyphs::cutters(k)?);
    Ok(tools)
}
