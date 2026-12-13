import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.drafted_cross_inside_corners_run_into_its_rounds

def solid (_ : Unit) : Res Net.Shape :=
  let k := (degF 2).tan
  let one := leaningBlock 60 20 40 k 8; let two := leaningBlock 20 60 40 k 8
  .ok ((one ∪ two).filled (Net.ways one two 8 true) 12)

end Bench.fillet.drafted_cross_inside_corners_run_into_its_rounds
