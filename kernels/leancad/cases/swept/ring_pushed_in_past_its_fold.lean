import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.ring_pushed_in_past_its_fold

def solid (_ : Unit) : Res Net.Shape := .ok (pushedRing 65)

end Bench.swept.ring_pushed_in_past_its_fold
