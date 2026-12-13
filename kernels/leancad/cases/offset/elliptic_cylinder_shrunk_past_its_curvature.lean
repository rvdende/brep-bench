import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.elliptic_cylinder_shrunk_past_its_curvature

def solid (_ : Unit) : Res Net.Shape :=
  -- It does on the long axis, where `3 sin t` is what `2.5` along the normal takes off it.
  let t0 := ((25.0 / 6 * (25 / 6) - 9) / 16 : Float).sqrt.asin
  let l := #[0.0, 1, 2, 3].map fun (k : Float) => Net.Path.beside (fun u =>
    let half := if k < 2 then 0.0 else pi
    let t := half + t0 + (pi - 2 * t0) * ((if k < 2 then k else k - 2) + u) / 2; pt (5 * t.cos) (3 * t.sin) 0) (-2.5)
  .ok (stacked #[l.map (atZ 2.5), l.map (atZ 7.5)])

end Bench.offset.elliptic_cylinder_shrunk_past_its_curvature
