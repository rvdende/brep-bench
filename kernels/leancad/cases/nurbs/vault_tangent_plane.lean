import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.nurbs.vault_tangent_plane

def solid (_ : Unit) : Res Solid := do
  let vault : Spline := ⟨1, 2, #[0, 0, 1, 1], #[0, 0, 0, 1, 1, 1],
    (#[-12, 12] : Array Surd).map fun x => #[(vec x (-12) 10, 1), (vec x 0 26, 3 / 5), (vec x 12 10, 1)]⟩
  let whole := block (vec (-12) (-12) 0) (vec 12 12 26) ∩ (← vault.side o)
  return whole \ block (vec (-20) (-20) 16) (vec 20 20 30)

end Bench.nurbs.vault_tangent_plane
