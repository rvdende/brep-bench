import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.fill.coons_patch_of_four_parabolas

def solid (_ : Unit) : Res Net.Shape :=
.ok ⟨Net.under #[#[⟨fun u v => pt (10 * u) (10 * v) (10 + 8 * u * (1 - u) * (1 - 2 * v) + 8 * v * (1 - v) * (1 - 2 * u)), .spline⟩]] 0, fun _ => 1, true⟩

end Bench.fill.coons_patch_of_four_parabolas
