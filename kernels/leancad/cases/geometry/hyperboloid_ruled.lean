import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.hyperboloid_ruled

-- The rulings' waist is 5/√2 and they lean 45°: ρ² = 25/2 + z²/2.
def solid (_ : Unit) : Res Solid := .ok (quadric (ratio 25 2) 0 (ratio 1 2) (-5) 5)

end Bench.geometry.hyperboloid_ruled
