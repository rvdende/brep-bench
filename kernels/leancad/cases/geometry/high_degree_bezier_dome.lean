import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.geometry.high_degree_bezier_dome

def solid (_ : Unit) : Res Net.Shape :=
  let z := (Array.range 16).map fun i => (Array.range 16).map fun j => (4 + (3 * i + 5 * j) % 7).real
  .ok ⟨Net.under (Net.splineNet 15 15 (Net.clamped 15) (Net.clamped 15) (domeNet (evenly 0 20 15) (evenly 0 20 15) z)) 0, fun _ => 1, true⟩

end Bench.geometry.high_degree_bezier_dome
