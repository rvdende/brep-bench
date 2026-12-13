import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.chamfer.spline_boss_rim

def solid (_ : Unit) : Res Net.Shape := .ok (stacked #[bean, bean.map (atZ 5), bean.map fun f => atZ 6 (Net.Path.beside f (-1))])

end Bench.chamfer.spline_boss_rim
