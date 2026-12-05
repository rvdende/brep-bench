//! A bottle cap on the z axis: the panel, radius 14.75 from z = 10.4 to 11.6, over the skirt from
//! radius 13.85 to 14.75 down to z = 0; 90 flat-topped knurl teeth out to 15.05 round the skirt from
//! z = 1 to 10.2; and an internal thread of pitch 2.7 inside the skirt from z = 2 to 8.8.
use crate::sketch::polygon;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, kept, prism, revolve, screwed, Profile, ProfileEdge};
use cad_kernel::geom::{Frame, V};
use cad_kernel::topo::Brep;
use std::f64::consts::TAU;

const INSIDE: f64 = 13.85;
const OUTSIDE: f64 = 14.75;
const HEIGHT: f64 = 11.6;
const PANEL: f64 = 1.2;

/// The knurl's ring: in the plane z = 1, the skirt's circle with the 90 teeth standing on every
/// other half pitch of it, less the circle 0.15 inside the skirt's outside, raised to z = 10.2.
fn knurl() -> Result<Brep, String> {
    let (teeth, peak, from, to) = (90, OUTSIDE + 0.3, 1., HEIGHT - 1.4);
    let step = TAU / teeth as f64;
    let at = |r: f64, a: f64| -> V { [r * a.cos(), r * a.sin(), from] };
    let mut outline = Vec::new();
    for k in 0..teeth {
        let a = step * k as f64;
        let frame = Frame::new([0., 0., from], [0., 0., 1.], [1., 0., 0.]);
        outline.push(ProfileEdge::Arc { frame, r: OUTSIDE, span: Some([a, a + step / 2.]) });
        let tooth = [at(OUTSIDE, a + 0.5 * step), at(peak, a + 0.625 * step), at(peak, a + 0.875 * step),
                     at(OUTSIDE, a + step)];
        outline.extend(tooth.windows(2).map(|w| ProfileEdge::Line { a: w[0], b: w[1] }));
    }
    // the hole, walked the other way about
    let mut loops = vec![outline];
    loops.extend(disc([0., 0., from], [0., 0., -1.], OUTSIDE - 0.15).loops);
    Ok(prism(&Profile { origin: [0., 0., from], normal: [0., 0., 1.], loops, names: vec![] }, 0., to - from)?)
}

/// The thread's ridge inside the skirt: its trapezoid in the half-plane y = 0, centred on z = −0.7
/// (the heights 2 + 2.7(k + φ/2π) there), reaching 0.25 into the skirt so that the join does not
/// meet it face to face, screwed a turn past each end and cut square at z = 2 and 8.8.
fn thread() -> Result<Brep, String> {
    let (pitch, crest, from, to) = (2.7, INSIDE - 1.05, 2., 8.8);
    let base = INSIDE + 0.25;
    let w = |r: f64| pitch / 4. + (r - crest) * 2. / 3f64.sqrt();
    let z = from - pitch;
    let section = polygon(&[[base, 0., z - w(base) / 2.], [crest, 0., z - w(crest) / 2.],
                            [crest, 0., z + w(crest) / 2.], [base, 0., z + w(base) / 2.]]);
    let turns = (to - from + 2. * pitch) / pitch;
    let ridge = screwed(&section, [0.; 3], [0., 0., 1.], TAU * turns, pitch * turns)?;
    let ridge = kept(&ridge, [0., 0., from], [0., 0., 1.], 0.)?;
    Ok(kept(&ridge, [0., 0., to], [0., 0., -1.], 0.)?)
}

pub fn build() -> Result<Brep, String> {
    let under = HEIGHT - PANEL;
    let section = polygon(&[[0., 0., under], [INSIDE, 0., under], [INSIDE, 0., 0.], [OUTSIDE, 0., 0.],
                            [OUTSIDE, 0., HEIGHT], [0., 0., HEIGHT]]);
    let shell = revolve(&section, [0.; 3], [0., 0., 1.], TAU)?;
    let cap = combined(&shell, &knurl()?, Op::Union, 0.)?;
    Ok(combined(&cap, &thread()?, Op::Union, 0.)?)
}
