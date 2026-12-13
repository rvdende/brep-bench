import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.geometry.periodic_bspline_ring

def solid (_ : Unit) : Res Net.Shape :=
  let l := Net.closedSpans 2 #[pt 13 0 3, pt 7 0 3, pt 7 0 (-3), pt 13 0 (-3)]
  .ok ⟨#[0.0, 1.0].flatMap fun half => l.map fun f => ⟨fun u v =>
    let p := f v; let t := Net.pi * (u + half); pt (p.x * t.cos) (p.x * t.sin) p.z, .spline⟩, fun _ => 1, true⟩

end Bench.geometry.periodic_bspline_ring
