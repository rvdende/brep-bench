import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.slant_cut_cylinder_grown

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((slantCut 45).offset 1)

end Bench.offset.slant_cut_cylinder_grown
