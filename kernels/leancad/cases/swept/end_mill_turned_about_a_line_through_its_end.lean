import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.end_mill_turned_about_a_line_through_its_end

def solid (_ : Unit) : Res Net.Shape :=
  .ok (Net.box (pt (-10) (-10) (-5)) (pt 10 10 0) \ (swing 0 120).steady (Net.rod (pt 1.5 0 (-2)) (pt 1.5 0 4) 3))

end Bench.swept.end_mill_turned_about_a_line_through_its_end
