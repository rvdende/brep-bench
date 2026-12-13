import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.spline.revolved_cubic_dome

def solid (_ : Unit) : Res Net.Shape :=
  let f := Net.bez #[pt 9 0 0, pt 12 0 4, pt 9 0 10, pt 0 0 10]
  .ok ⟨(Net.Turned.line (0, 0) (9, 0)).skins {} ++ #[0.0, 1.0].map fun half => ⟨fun u v =>
    let p := f v; let t := Net.pi * (u + half); pt (p.x * t.cos) (p.x * t.sin) p.z, .spline⟩, fun _ => 1, true⟩

end Bench.spline.revolved_cubic_dome
