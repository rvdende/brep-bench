import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.bar_end_turned_into_a_floor

def solid (_ : Unit) : Res Net.Shape :=
  let (s, c) := ((degF 20).sin, (degF 20).cos)
  let x := pt c 0 (-s); let y := pt 0 1 0
  let (p, q) := ((degF 5).cos, (degF 5).sin)
  .ok (ringPart 1 0 60 \ milled 0 140 (Net.boxIn ⟨pt 10 0 0, x.smul p + y.smul q, y.smul p - x.smul q, pt s 0 c⟩ (pt 0 (-2) 0) (pt 3 2 3)))

end Bench.swept.bar_end_turned_into_a_floor
