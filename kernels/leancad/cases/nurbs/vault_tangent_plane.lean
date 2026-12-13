import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.nurbs.vault_tangent_plane

def solid (_ : Unit) : Res Net.Shape :=
  let top : Skin := ⟨fun u v =>
    let t := (2 * v - 1) * (12.0 / 15).asin; pt (24 * u - 12) (15 * t.sin) (1 + 15 * t.cos), .cyl (pt 0 0 1) (pt 1 0 0) 15⟩
  .ok ⟨Net.under #[#[top]] 0, fun _ => 1, true⟩

end Bench.nurbs.vault_tangent_plane
