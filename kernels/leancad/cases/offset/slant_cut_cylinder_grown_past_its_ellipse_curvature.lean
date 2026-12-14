import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.slant_cut_cylinder_grown_past_its_ellipse_curvature

def solid (_ : Unit) : Res Net.Shape :=
  .ok ((slantCut 45).offset 2.5)

end Bench.offset.slant_cut_cylinder_grown_past_its_ellipse_curvature
