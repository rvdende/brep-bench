import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.fill.coons_patch_of_four_lines

def solid (_ : Unit) : Res Net.Shape :=
.ok ⟨Net.under #[#[⟨fun u v => pt (10 * u) (10 * v) (5 + 10 * u * v), .spline⟩]] 0, fun _ => 1, true⟩

end Bench.fill.coons_patch_of_four_lines
