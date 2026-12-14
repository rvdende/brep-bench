import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.cylinder_cut_at_thirty_degrees_grown

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((slantCut 30).offset 1)

end Bench.offset.cylinder_cut_at_thirty_degrees_grown
