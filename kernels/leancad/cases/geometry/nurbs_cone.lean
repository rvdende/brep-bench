import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.geometry.nurbs_cone

def solid (_ : Unit) : Res Net.Shape :=
.ok ⟨#[Net.Turned.line (0, 0) (5, 0), .line (5, 0) (0, 10)].flatMap (·.skins {}), fun _ => 1, true⟩

end Bench.geometry.nurbs_cone
