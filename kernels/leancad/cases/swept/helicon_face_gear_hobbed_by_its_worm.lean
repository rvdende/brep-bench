import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.helicon_face_gear_hobbed_by_its_worm

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((worm 30 10 10 0 0 52).hobs (lathed #[(40, -6), (52, -6), (52, 2), (40, 2)]) 30)

end Bench.swept.helicon_face_gear_hobbed_by_its_worm
