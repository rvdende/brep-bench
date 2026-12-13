import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.rib_end_rounded_a_hair_under_half_its_width

def solid (_ : Unit) : Res Solid := (block o (vec 4 8 5)).filleted (fun p => p.y = 8 && (p.x = 0 || p.x = 4)) 1.99999995

end Bench.fillet.rib_end_rounded_a_hair_under_half_its_width
