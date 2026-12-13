import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.coin_turned_about_a_line_through_its_rim

def solid (_ : Unit) : Res Net.Shape :=
.ok (({ rise := 0, start := 0, stop := pi / 2 } : Net.Screw).sweep (Net.rod (pt 2 0 0) (pt 2 0.5 0) 2))

end Bench.swept.coin_turned_about_a_line_through_its_rim
