//! The brep-bench runner for Workpiece (https://github.com/geop-cad/Workpiece).
//!
//!     brep-bench-workpiece CASE OUT.stl [OUT.step]
//!     brep-bench-workpiece --version
//!
//! The case `CASE` (`boolean/napkin-ring`) is built by its file, `src/cases/boolean/napkin_ring.rs`,
//! in a [`Scene`]: a world of Workpiece's own (`workpiece_core::Standalone`), in which primitives,
//! sketches and revolves are run as the operations of Workpiece's editor are, and booleans,
//! blends, sweeps, offsets and the like are called from Workpiece's kernel crates
//! (`workpiece-boolean`, `workpiece-shape`). Given `OUT.step`, the solid is written there by
//! Workpiece's own STEP writer (`workpiece_ops_step::export`, AP214, in millimetres), and nothing is
//! measured or meshed. Otherwise, or where the writer declines (the reply then says why in
//! `step_error`), the solid is checked (written to a topology of its own and validated there),
//! measured exactly (`workpiece_boolean::measure`) and meshed into OUT.stl, and one line of JSON
//! is printed. A case the kernel declines is a refusal, in its words. The runner never reads the
//! case's description.
use std::process::ExitCode;

#[allow(dead_code)]
mod blends;
#[allow(dead_code)]
mod edits;
#[allow(dead_code)]
mod mesh;
#[allow(dead_code)]
mod misc;
#[allow(dead_code)]
mod offsets;
mod prelude;
#[allow(dead_code)]
mod scene;
#[allow(dead_code)]
mod shared;
#[allow(dead_code)]
mod sweeps;

use scene::Scene;
use shared::Built;
use workpiece_boolean::Solid;

/// How a case failed to make its solid.
#[derive(Debug)]
pub enum Grade {
    /// The kernel declined, saying why.
    Refused(String),
    /// Setting the case up failed (a primitive or a curve the case itself asked for).
    Crashed(String),
    /// The result is not what the case asks for (not used by an implementation).
    #[allow(dead_code)]
    Wrong(String),
}

/// A case's implementation: it builds the case's solid in the scene, or says why not.
type Build = fn(&mut Scene) -> Built;

mod params;

/// One module per case file, and `CASES`, written by `build.rs`.
mod cases {
    use super::Build;
    include!(concat!(env!("OUT_DIR"), "/cases.rs"));
}

/// A JSON string.
fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn refused(why: &str) -> String {
    format!("{{\"status\":\"refused\",\"reason\":{}}}", quoted(why))
}

/// The triangles of `solid`, fine enough that they enclose what the solid does to well within the
/// harness's 2%: refined, a few times at most, where they do not.
fn triangles(solid: &Solid, volume: f64) -> Vec<[workpiece_core::math::Point3; 3]> {
    let (lo, hi) = solid.extent();
    let size = hi - lo;
    let mut sag = (size.length() * 1e-3).min(size.min_element() * 0.02);
    let mut triangles = mesh::triangles(solid, sag);
    for _ in 0..5 {
        let enclosed: f64 = triangles
            .iter()
            .map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0)
            .sum();
        if (enclosed - volume).abs() <= volume.abs() * 8e-3 {
            break;
        }
        let least = (size.length() * 1e-4).min(size.min_element() * 0.004);
        let off = (enclosed - volume).abs() / volume.abs();
        let finer = (sag * (4e-3 / off).clamp(0.3, 0.5)).max(least);
        if finer >= sag {
            break;
        }
        sag = finer;
        triangles = mesh::triangles(solid, sag);
    }
    triangles
}

/// The reply for the solid built. With `out_step`, the solid is written there as STEP, the product
/// called `name`, and that is the whole answer; where the writer declines, the reply says why
/// (`step_error`) and the runner goes on as without it: the solid checked, measured and meshed.
fn answer(solid: &Solid, out: &str, out_step: Option<&str>, name: &str) -> String {
    let bodies = [(name.to_owned(), solid.clone())];
    let step_error = match out_step.map(|path| {
        (
            path,
            workpiece_ops_step::export(name, &bodies, workpiece_core::Unit::Millimetre),
        )
    }) {
        None => String::new(),
        Some((path, Ok(text))) => match std::fs::write(path, text) {
            Ok(()) => return "{\"status\":\"ok\"}".into(),
            Err(e) => format!(
                ",\"step_error\":{}",
                quoted(&format!("{path} not written: {e}"))
            ),
        },
        Some((_, Err(e))) => format!(",\"step_error\":{}", quoted(&format!("{e:#}"))),
    };
    let (volume, area) = match scene::sound(solid) {
        Ok(measures) => measures,
        Err(why) => return refused(&format!("the result is not a valid solid: {why}")),
    };
    if let Err(e) = mesh::write_stl(std::path::Path::new(out), &triangles(solid, volume)) {
        return refused(&format!("{out} not written: {e}"));
    }
    format!(
        "{{\"status\":\"ok\",\"volume\":{volume:e},\"area\":{area:e},\"faces\":{{\"other\":{}}},\"valid\":true{step_error}}}",
        solid.faces.len()
    )
}

/// Under the harness (`BREP_BENCH_WARM` set; SPEC.md, "A runner"), stops the runner until the
/// harness continues it: once it has loaded and found its case, and once it has answered, so that
/// the harness times the kernel alone, between the two.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn pause() {
    if std::env::var_os("BREP_BENCH_WARM").is_some() {
        use std::io::Write;
        let _ = std::io::stdout().flush();
        unsafe extern "C" {
            fn raise(signal: std::ffi::c_int) -> std::ffi::c_int;
        }
        #[cfg(target_os = "linux")]
        const SIGSTOP: std::ffi::c_int = 19;
        #[cfg(target_os = "macos")]
        const SIGSTOP: std::ffi::c_int = 17;
        // SAFETY: raise only sends a signal to this process
        unsafe { raise(SIGSTOP) };
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn pause() {}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--version") {
        println!(
            "workpiece {} (brep-bench runner {})",
            env!("KERNEL_VERSION"),
            env!("CARGO_PKG_VERSION")
        );
        return ExitCode::SUCCESS;
    }
    let (case, out, out_step) = match &args[..] {
        [_, case, out] => (case, out, None),
        [_, case, out, step] => (case, out, Some(step.as_str())),
        _ => {
            eprintln!("usage: brep-bench-workpiece CASE OUT.stl [OUT.step]");
            return ExitCode::from(2);
        }
    };
    let Some(&(_, build)) = cases::CASES.iter().find(|(id, _)| id == case) else {
        eprintln!("no implementation of `{case}`");
        return ExitCode::from(2);
    };
    pause();
    // The runner's own clock (SPEC.md, "A runner"): from the first pause's end until the kernel
    // has answered, its solid built and written, or its refusal in hand.
    let since = std::time::Instant::now();
    let mut scene = Scene::new();
    let reply = match build(&mut scene) {
        Ok(solid) => {
            let name = case.rsplit('/').next().unwrap_or(case);
            answer(&solid, out, out_step, name)
        }
        Err(Grade::Refused(why)) => refused(&why),
        Err(Grade::Crashed(why) | Grade::Wrong(why)) => {
            eprintln!("{why}");
            return ExitCode::FAILURE;
        }
    };
    let seconds = since.elapsed().as_secs_f64();
    let reply = match reply.strip_suffix('}') {
        Some(open) => format!("{open},\"seconds\":{seconds:e}}}"),
        None => reply,
    };
    println!("{reply}");
    pause();
    ExitCode::SUCCESS
}
