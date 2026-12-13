import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.offset.oblate_spheroid_grown

def solid (_ : Unit) : Res Net.Shape := .ok ⟨spheroidSkins 6 3 1, fun _ => 1, true⟩

end Bench.offset.oblate_spheroid_grown
