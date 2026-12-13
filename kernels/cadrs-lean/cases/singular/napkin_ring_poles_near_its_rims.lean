import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.napkin_ring_poles_near_its_rims

def solid (_ : Unit) : Res Solid := .ok (ball o 5 \ drill 0 0 3 (-6) 6)

end Bench.singular.napkin_ring_poles_near_its_rims
