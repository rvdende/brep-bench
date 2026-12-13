import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.torus_turned_across_block

def solid (_ : Unit) : Res Net.Shape :=
  let g := Frame.along (pt 5 0 0) (pt 0 (degF 25).sin (degF 25).cos)
  .ok (ringPart 1 0 60 \ milled 0 140 (Net.turned g ((Array.range 2).map fun k => .arc (2.5, 0) 2 (pi * k.real) (pi * (k.real + 1)))))

end Bench.swept.torus_turned_across_block
