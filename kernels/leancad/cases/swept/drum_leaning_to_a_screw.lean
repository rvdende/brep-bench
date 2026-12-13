import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.drum_leaning_to_a_screw

def solid (_ : Unit) : Res Net.Shape :=
  let d := pt 0 (25 * pi / 180).sin (25 * pi / 180).cos
  .ok (ringPart 1 0 60 \ milled 1 140 (Net.rod (pt 10 0 0 - d.smul 1.5) (pt 10 0 0 + d.smul 1.5) 0.8))

end Bench.swept.drum_leaning_to_a_screw
