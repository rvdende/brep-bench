import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)

namespace Bench.sweep.coil_united_with_a_leaning_rod

def solid (_ : Unit) : Res Net.Shape :=
  let coil := ({ rise := 2.5, start := 0, stop := 4 * pi } : Net.Screw).thread #[.arc (7, 0.75) 0.5 0 (2 * pi)]
  let a := pt 2.5 (-6.5) 0.5; let d := (pt (-1) 2.5 1).unit
  .ok (coil ∪ Net.rod a (a + d.smul 15) 2)

end Bench.sweep.coil_united_with_a_leaning_rod
