//! The rail round the gunwale: the band between the sheer and the rail's underside, inside the
//! rail's outer side, its rims rounded 0.2.
use super::bow_profiles;
use super::tools::{arc, cell, line, normals, prism, Seg, K};
use crate::bench::{common, cylinder, p3, union, v3, P3, V3};
use crate::Refusal;
use cadrs_kernel::{BodyId, EdgeId, Kernel};

pub const SHEER_CENTRE: [f64; 2] = [-23.0812226811, 113.72480466156];
pub const SHEER_RADIUS: f64 = 103.08213815102;
/// The ramp's and the foredeck's normals.
pub const RAMP: [f64; 3] = [-0.8167244002192078, 0.0, 0.5770279491381468];
pub const FOREDECK: [f64; 3] = [-0.28720688576101716, 0.0, 0.9578685738510573];

/// A point of the section plane y = −20.
pub fn sp(x: f64, z: f64) -> P3 {
    p3(x, -20.0, z)
}

/// The arc about `c` in the section plane from `a` to `b`, the way their angles run.
pub fn circle(c: P3, r: f64, a: P3, b: P3) -> Seg {
    arc(c, V3::x(), V3::z(), r, (a.z - c.z).atan2(a.x - c.x), (b.z - c.z).atan2(b.x - c.x))
}

/// The edges of a rail body along its upper (`top`) or lower rims: where a face looking up
/// (or down) meets one that doesn't, the upright edges and the bow's cut end left out.
fn rims(k: &K, body: BodyId, top: bool, xmax: f64) -> Result<Vec<EdgeId>, Refusal> {
    let mut picks = Vec::new();
    for e in k.edges(body)? {
        if e.is_seam() || ((e.start.x - xmax).abs() < 1e-7 && (e.end.x - xmax).abs() < 1e-7) {
            continue;
        }
        if (e.start.x - e.end.x).abs() < 1e-7 && (e.start.y - e.end.y).abs() < 1e-7 {
            continue;
        }
        let Some(ns) = normals(k, body, &e)? else { continue };
        if ns[0].cross(&ns[1]).norm() < 1e-6 {
            continue;
        }
        if !ns.iter().any(|n| if top { n.z > 0.4 } else { n.z < -0.4 }) || ns.iter().all(|n| n.z.abs() > 0.4) {
            continue;
        }
        picks.push(e.id);
    }
    Ok(picks)
}

/// The rail with its rims rounded, and the same band sharp.
pub fn continuous(k: &mut K) -> Result<(BodyId, BodyId), Refusal> {
    let xmin = -29.17649931161;
    let xmax = 34.0;
    let big = p3(-57.94942370201, -330.6868313859, 8.0);
    let mid = p3(6.268561066884, 25.512539121029, 8.0);
    let stern = p3(-27.05649931161, -9.120436814916, 8.0);
    let (rb, rm, rs) = (320.92692986437, 41.01497309429, 2.12);
    let tangent = |a: P3, r: f64, b: P3| a + (b - a).normalize() * r;
    let join = tangent(big, rb, mid);
    let rear = tangent(big, rb, stern);
    let front = p3(xmax, mid.y - (rm * rm - (xmax - mid.x).powi(2)).sqrt(), 8.0);
    let start = p3(xmin, stern.y, 8.0);
    // The short way round from `a` to `b`.
    let plan = |c: P3, r: f64, a: P3, b: P3| {
        let mut aa = (a.y - c.y).atan2(a.x - c.x);
        let mut bb = (b.y - c.y).atan2(b.x - c.x);
        if bb - aa > std::f64::consts::PI {
            aa += std::f64::consts::TAU;
        }
        if aa - bb > std::f64::consts::PI {
            bb += std::f64::consts::TAU;
        }
        arc(c, V3::x(), V3::y(), r, aa, bb)
    };
    let side = vec![plan(stern, rs, start, rear), plan(big, rb, rear, join), plan(mid, rm, join, front)];
    let mut profile = side.clone();
    profile.push(line(front, p3(front.x, -front.y, 8.0)));
    profile.extend(side.iter().rev().map(Seg::mirrored));
    profile.push(line(p3(start.x, -start.y, 8.0), start));
    let outside = prism(k, &profile, V3::z(), 24.0)?;

    let (cx, cz) = (SHEER_CENTRE[0], SHEER_CENTRE[1]);
    let n = V3::from(RAMP);
    let fore = V3::from(FOREDECK);
    let contour = |d: f64, r: f64, round: f64| -> Vec<Seg> {
        let centre = sp(cx, cz);
        let gap = n.dot(&centre.coords) - (d + round);
        let foot = centre - n * gap;
        let fillet = foot + v3(-n.z, 0.0, n.x) * ((r - round).powi(2) - gap.powi(2)).sqrt();
        let join = centre + (fillet - centre).normalize() * r;
        let end = fillet - n * round;
        let left = sp(xmin, cz - (r * r - (xmin - cx).powi(2)).sqrt());
        let right = sp(xmax, (d - n.x * xmax) / n.z);
        vec![circle(centre, r, left, join), circle(fillet, round, join, end), line(end, right)]
    };
    let mut top = contour(4.4026905107586485, SHEER_RADIUS, 2.0);
    let mut bottom = contour(2.7026905107585595, SHEER_RADIUS + 1.7, 3.0);
    for (curves, c, r, d) in [
        (&mut top, sp(10.797214604128387, 19.446266249520868), 2.0, 17.52593293781024),
        (&mut bottom, sp(11.538404141692, 18.415722719741), 1.5, 15.8259329378074),
    ] {
        let last = curves.pop().unwrap();
        curves.push(line(last.start(), c + n * r));
        curves.push(circle(c, r, c + n * r, c + fore * r));
        curves.push(line(c + fore * r, sp(xmax, (d - fore.x * xmax) / fore.z)));
    }
    let mut band = top.clone();
    band.push(line(top.last().unwrap().end(), bottom.last().unwrap().end()));
    band.extend(bottom.iter().rev().map(Seg::reversed));
    band.push(line(bottom[0].start(), top[0].start()));
    let plate = prism(k, &band, V3::y(), 40.0)?;
    let aft_space = [
        ([1.0, 0.0, 0.0], -40.0),
        ([1.0, 0.0, 0.0], 6.0),
        ([0.0, 1.0, 0.0], -40.0),
        ([0.0, 1.0, 0.0], 40.0),
        ([0.0, 0.0, 1.0], 0.0),
        ([0.0, 0.0, 1.0], 40.0),
    ];
    let mut supports = Vec::new();
    for centre in [
        p3(0.5250219254374002, 63.32482544083301, 18.245162074951487),
        p3(-1.604318518721385, -63.00761345551, 17.662476605839352),
    ] {
        let carrier = cylinder(k, centre - fore * 50.0, fore, 79.2, 100.0)?;
        let aft = cell(k, &aft_space, p3(0.0, 0.0, 20.0))?;
        supports.push(union(k, aft, carrier)?);
    }
    let port = supports[1];
    let nose = bow_profiles::extended_support(k)?;
    let aft = cell(k, &aft_space, p3(0.0, 0.0, 20.0))?;
    let support = union(k, aft, nose)?;
    let band = common(k, outside, plate)?;
    let band = common(k, band, supports[0])?;
    let band = common(k, band, support)?;
    let raw = common(k, band, port)?;
    if std::env::var("BENCHY_STAGE").as_deref() == Ok("band") {
        return Ok((band, band));
    }
    let picks = rims(k, band, true, xmax)?;
    let upper = super::model::round(k, band, &picks, 0.2, "before-port upper rims")?;
    let clipped = common(k, upper, port)?;
    let picks = rims(k, clipped, false, xmax)?;
    let rounded = super::model::round(k, clipped, &picks, 0.2, "after-port lower rims")?;
    Ok((rounded, raw))
}
