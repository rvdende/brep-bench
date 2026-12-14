import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.rod_spun_about_a_line_through_it

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((swing 0 120).steady (Net.rod (pt (-3) 0 0) (pt 5 0 0) 0.5))

end Bench.swept.rod_spun_about_a_line_through_it
