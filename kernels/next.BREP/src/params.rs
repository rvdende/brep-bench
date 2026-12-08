//! A parameterized case's numbers (SPEC.md, "A parameterized case"): the harness gives them as one
//! flat JSON object of numbers by name in `BREP_BENCH_PARAMS`. A name it does not give keeps the
//! value the implementation passes, the case's public one, so that run by hand, with nothing set,
//! an implementation builds the case's public instance.

pub fn param(name: &str, public: f64) -> f64 {
    let text = std::env::var("BREP_BENCH_PARAMS").unwrap_or_default();
    let body = text.trim().trim_start_matches('{').trim_end_matches('}');
    for pair in body.split(',').filter(|p| !p.trim().is_empty()) {
        let (key, value) = pair.split_once(':').expect("BREP_BENCH_PARAMS: a flat object");
        if key.trim().trim_matches('"') == name {
            return value.trim().parse().expect("BREP_BENCH_PARAMS: a number");
        }
    }
    public
}
