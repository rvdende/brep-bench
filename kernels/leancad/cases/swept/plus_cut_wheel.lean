import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.plus_cut_wheel

def solid (_ : Unit) : Res Net.Shape :=
  let m : Net.Motion := (Net.Motion.turning (pt 0 0 0) (pt 0 0 1) 0 (3 * pi)).andThen (Net.Motion.turning (pt (-50) 0 0) (pt 0 0 1) 0 (2 * pi))
  .ok (Net.rod (pt (-50) 0 (-8)) (pt (-50) 0 (-2)) 40 \ m.drawn plusTool #[] 8 true)

end Bench.swept.plus_cut_wheel
