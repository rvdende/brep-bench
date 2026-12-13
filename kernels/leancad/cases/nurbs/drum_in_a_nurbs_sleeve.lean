import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.nurbs.drum_in_a_nurbs_sleeve

def solid (_ : Unit) : Res Net.Shape :=
  let l := #[(0.0, 0.0), (5, 0), (5, 2), (7, 2), (7, 8), (5, 8), (5, 10), (0, 10)]
  .ok ⟨(Array.range 7).flatMap fun i => (Net.Turned.line l[i]! l[i + 1]!).skins {}, fun _ => 1, true⟩

end Bench.nurbs.drum_in_a_nurbs_sleeve
