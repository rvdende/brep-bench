import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.parabolic_cylinder_rim

def solid (_ : Unit) : Res Net.Shape :=
  let z := pt 0 0 1
  .ok ⟨spun (Net.line (pt 0 0 0) (pt 5 0 0)) (.plane (pt 0 0 0) z) ++ spun (Net.line (pt 5 0 0) (pt 5 0 8)) (.cyl (pt 0 0 0) z 5) ++
    spun (Net.bez #[pt 5 0 8, pt 5 0 10, pt 3 0 10]) ++ spun (Net.line (pt 3 0 10) (pt 0 0 10)) (.plane (pt 0 0 10) z), fun _ => 1, true⟩

end Bench.fillet.parabolic_cylinder_rim
