import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.spiroid_face_gear_hobbed_by_its_worm

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((worm 30 6 6 (degF 5).tan 0 52).hobs (lathed #[(40, -9), (52, -9), (52, -1.7), (40, -0.3)]) 30)

end Bench.swept.spiroid_face_gear_hobbed_by_its_worm
