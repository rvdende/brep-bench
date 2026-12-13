import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.tumbling_cube

def solid (_ : Unit) : Res Net.Shape :=
.ok ((tumble 0.25 (-1) (pt 0 0.5 0.5) (pt 1 0 0) (-75) 75).drawn (Net.box (pt 2.4 (-0.6) 1.4) (pt 3.6 0.6 2.6)) #[] 2)

end Bench.swept.tumbling_cube
