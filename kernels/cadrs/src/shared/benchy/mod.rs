//! #3DBenchy from measured dimensions, profile curves and control nets: next.BREP's runner's
//! construction (`kernels/next.BREP/src/solids/benchy`, its numbers and its sequence of solids)
//! with cadrs's operations. Nothing is read at run time.
mod bow_profiles;
mod hawse_bridge;
mod hawse_profiles;
mod hull;
mod keel_glyphs;
mod model;
mod rails;
mod roof;
mod roof_corner_nets;
mod stern_glyphs;
mod wall_glyphs;
mod nets;
mod tools;

use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub use model::{cabin_room, chimney, engravings, fittings, hold, openings, plaque, shell, stern_base_round};
pub use roof::build as wheelhouse;

/// One part of the boat, named by `BENCHY_STAGE`, measured on stderr and refused, as it is not
/// the case's shape. (`BENCHY_SKIP` leaves out a step the kernel refuses, where a run otherwise
/// is refused there.)
pub fn stage(k: &mut DefaultKernel) -> Option<Refusal> {
    std::env::var("BENCHY_STAGE").ok()?;
    let measured = (|| -> Result<(), Refusal> {
        let body = staged(k)?;
        let m = cadrs_kernel::Kernel::mass_properties(k, body)?;
        eprintln!("measured: {m:?}");
        if let Some(path) = std::env::var_os("BREP_BODY") {
            std::fs::write(path, cadrs_kernel::Kernel::write_body(k, body)?).expect("the body file writes");
        }
        let issues = k.get(body)?.check_with(cadrs_kernel::native::CheckLevel::Full);
        eprintln!("issues: {} {:?}", issues.len(), issues.iter().take(3).map(|i| i.to_string()).collect::<Vec<_>>());
        Ok(())
    })();
    Some(measured.err().unwrap_or_else(|| Refusal::from("a part of the boat, measured on stderr, not the case's shape")))
}

fn staged(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    match std::env::var("BENCHY_STAGE").ok().as_deref() {
        Some("hull_sharp") => hull::sewn(k),
        Some("hull") => hull::outer(k),
        Some("well_half") => hull::well_half(k, 1.0),
        Some("stern_limit") => hull::inner_stern_limit(k),
        Some("open_sharp") => hull::open_sharp(k),
        Some("open") | Some("open_round") => hull::open(k),
        Some("bow_support") => bow_profiles::extended_support(k),
        Some("band") | Some("rail") | Some("rail_upper") => Ok(rails::continuous(k)?.0),
        Some("rail_raw") => Ok(rails::continuous(k)?.1),
        Some("bridge_bore") => {
            let bridge = hawse_bridge::tools(k)?[1];
            let axis = crate::bench::v3(0.7071067811866493, 0.6984011233336535, -0.11061587104094556);
            let centre = crate::bench::p3(24.198656672801327, 4.574626653109219, 20.86803163687767);
            let bore = crate::bench::cylinder(k, centre - axis * 3.0, axis, 2.0, 6.0)?;
            if std::env::var("BENCHY_ARGS").is_ok() {
                return crate::bench::union(k, bore, bridge);
            }
            crate::bench::union(k, bridge, bore)
        }
        Some("bridge0") => Ok(hawse_bridge::tools(k)?[0]),
        Some("bridge1") => Ok(hawse_bridge::tools(k)?[1]),
        Some("keel_glyph") | Some("wall_glyph") | Some("stern_glyph") => {
            let all = match std::env::var("BENCHY_STAGE").unwrap().as_str() {
                "keel_glyph" => keel_glyphs::cutters(k)?,
                "wall_glyph" => wall_glyphs::cutters(k)?,
                _ => stern_glyphs::cutters(k)?,
            };
            let mut total = 0.0;
            for &b in &all {
                total += tools::volume(k, b)?;
            }
            eprintln!("{} cutters, volume {total}", all.len());
            Ok(all[0])
        }
        Some("shell") => model::shell(k),
        Some("roof") | Some("roof_lower") => roof::build(k),
        _ => crate::cases::integration::benchy::assemble(k),
    }
}
