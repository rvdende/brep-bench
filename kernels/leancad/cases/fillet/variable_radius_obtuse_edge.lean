import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.variable_radius_obtuse_edge

def solid (_ : Unit) : Res Net.Shape :=
.ok (sectioned 0 10 (fun z => let r := 1 + 3 * z / 10; let k := (3.0 : Float).sqrt
  let h := (Array.range 6).map fun i => let a := degF (60 * i.real); pt (6 * a.cos) (6 * a.sin) 0
  (Net.sides #[pt (6 - r / (2 * k)) (r / 2) 0, h[1]!, h[2]!, h[3]!, h[4]!, h[5]!, pt (6 - r / (2 * k)) (-r / 2) 0]).set! 6 (arcOf (pt (6 - 2 * r / k) 0 0) r (-30) 30)) (pt 0 0 0))

end Bench.fillet.variable_radius_obtuse_edge
