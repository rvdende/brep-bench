import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.tee_of_two_cylinders

def solid (_ : Unit) : Res Net.Shape :=
  let bar := Net.rod (pt (-20) 0 0) (pt 20 0 0) 6; let stem := Net.rod (pt 0 0 0) (pt 0 0 15) 3
  .ok ((bar ∪ stem).filled (Net.ways bar stem 1 true) 1.5)

end Bench.fillet.tee_of_two_cylinders
