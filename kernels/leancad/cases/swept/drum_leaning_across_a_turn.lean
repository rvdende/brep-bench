import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.drum_leaning_across_a_turn

def solid (_ : Unit) : Res Net.Shape :=
  let d := pt (degF 25).sin 0 (degF 25).cos
  .ok ((Net.rod (pt 0 0 (-2.5)) (pt 0 0 2.5) 8 \ Net.rod (pt 0 0 (-3)) (pt 0 0 3) 3) \ ({ rise := 0, start := 0, stop := degF 100 } : Net.Screw).sweep (Net.rod (pt 5 1.2 0 - d.smul 1.5) (pt 5 1.2 0 + d.smul 1.5) 1))

end Bench.swept.drum_leaning_across_a_turn
