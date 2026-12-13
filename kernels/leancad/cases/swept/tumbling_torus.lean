import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.tumbling_torus

def solid (_ : Unit) : Res Net.Shape := .ok (tumbled 0.25 (-1) (pt 0 0.5 0.5) (pt 1 0 0) (-75) 75 3 2 0.5 2)

end Bench.swept.tumbling_torus
