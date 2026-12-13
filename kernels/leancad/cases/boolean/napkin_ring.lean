import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.napkin_ring

def solid (_ : Unit) : Res Solid := .ok (ball o 5 \ drill 0 0 3 (-6) 6)

end Bench.boolean.napkin_ring
