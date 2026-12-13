import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.drum_plunged_aslant_into_plate

def solid (_ : Unit) : Res Net.Shape :=
.ok (Net.box (pt 0 (-5) 0) (pt 20 5 4) \ (Net.Motion.slide (pt 2.4 0 (8 * (0.91 : Float).sqrt))).steady (Net.rod (pt 6 0 (-5)) (pt 14 0 (-5)) 2))

end Bench.swept.drum_plunged_aslant_into_plate
