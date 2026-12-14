import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.coil_spring_pushed_aslant_through_plate

-- A ball slid along a line draws a tube about it: so the spring's is what is within 0.4 of the lines through its helix.
def solid (_ : Unit) : Res Net.Shape :=
  let spring := (Net.Motion.riding fun t => let f := helix 2 1.5 (6 * Net.pi * t); { f with o := f.o + pt 0 0 (-12) }).pipe (pt 0 0 0) 0.4 6
  .ok (Net.box (pt (-15) (-15) 0) (pt 15 15 4) \ (Net.Motion.slide (pt 3 1 18)).steady spring true)

end Bench.swept.coil_spring_pushed_aslant_through_plate
