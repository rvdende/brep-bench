import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.sweep.narrowing_bend

def solid (_ : Unit) : Res Net.Shape :=
  -- What a square draws that much less than the section's own to each side, from one part of the bend to another.
  let duct := fun (d a b : Float) => Net.guided ((#[(1, 1), (-1, 1), (-1, -1), (1, -1)] : Array (Float × Float)).map fun ((x, z) : Float × Float) =>
    ((fun s => let t := a + (b - a) * s; let h := 9 - 3 * t - d; let w := pi / 2 * t
               pt ((30 + x * h) * w.cos) ((30 + x * h) * w.sin) (z * h)) : Path))
  .ok (duct 0 0 1 \ duct 2 (-0.05) 1.05)

end Bench.sweep.narrowing_bend
