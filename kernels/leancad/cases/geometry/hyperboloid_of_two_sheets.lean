import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.hyperboloid_of_two_sheets

-- ρ² = 16 (z²/9 - 1), above its vertex.
def solid (_ : Unit) : Res Solid := .ok (quadric (-16) 0 (ratio 16 9) 3 6)

end Bench.geometry.hyperboloid_of_two_sheets
