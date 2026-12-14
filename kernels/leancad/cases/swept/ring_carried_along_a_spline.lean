import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ring_carried_along_a_spline

def solid (_ : Unit) : Res Net.Shape :=
  let g := Frame.along (pt 0 0 0.5) (pt 0 1 0)
  let ring := Net.turned g ((Array.range 4).map fun k => .arc (1.5, 0) 0.5 (pi * (k.real / 2 + 0.13)) (pi * (k.real / 2 + 0.63)))
  let m := Net.Motion.riding (ride sCurve)
  .ok (splineBlock \ m.drawn ring (m.tube (ringAt g 1.5) 0.5 4) 4)

end Bench.swept.ring_carried_along_a_spline
