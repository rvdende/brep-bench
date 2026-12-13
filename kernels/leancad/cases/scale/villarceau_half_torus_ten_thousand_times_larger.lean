import cases.util
open LeanKernel Solid Bench

namespace Bench.scale.villarceau_half_torus_ten_thousand_times_larger

def solid (_ : Unit) : Res Solid := .ok (ring o zAxis 50000 30000 ∩ halfSpace (vec (-3) 0 4) 0)

end Bench.scale.villarceau_half_torus_ten_thousand_times_larger
