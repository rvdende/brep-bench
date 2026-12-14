import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.nurbs_ball_grown

def solid (_ : Unit) : Res Net.Shape := .ok ((Net.bounded (splineBall o).sheets.flatten).offset 2)

end Bench.offset.nurbs_ball_grown
