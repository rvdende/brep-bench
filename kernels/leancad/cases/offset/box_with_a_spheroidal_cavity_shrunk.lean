import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.box_with_a_spheroidal_cavity_shrunk

def solid (_ : Unit) : Res Net.Shape :=
.ok (Net.box (pt (-9) (-9) (-9)) (pt 9 9 9) \ ⟨spheroidSkins 6 3 1, fun p => spheroidFar 6 3 p - 1, false⟩)

end Bench.offset.box_with_a_spheroidal_cavity_shrunk
