import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.bore_a_micron_from_the_wall

def solid (_ : Unit) : Res Solid := .ok (drill 0 0 5 0 10 \ drill 0.999999 0 4 (-1) 11)

end Bench.tangent.bore_a_micron_from_the_wall
