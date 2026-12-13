import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.napkin_ring_grown

def solid (_ : Unit) : Res Solid := (ball o 5 \ drill 0 0 3 (-6) 6).grown 1

end Bench.offset.napkin_ring_grown
