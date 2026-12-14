import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.worm_wheel_hobbed_by_its_worm

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((worm 40 0 10 0 (-20) 20).hobs (Net.drum {} 32 (-6) 6) 30)

end Bench.swept.worm_wheel_hobbed_by_its_worm
