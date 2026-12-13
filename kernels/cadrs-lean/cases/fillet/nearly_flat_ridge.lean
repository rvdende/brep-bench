import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.nearly_flat_ridge

def solid (_ : Unit) : Res Solid :=
(extrude [(0, 0), (8, 0), (8, 5), (4, 5 + 4 * tanDeg 0.5), (0, 5)] 0 6).filleted (fun p => p.x = 4 && p.y.sign > 0) 180

end Bench.fillet.nearly_flat_ridge
