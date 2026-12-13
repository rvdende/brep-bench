import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.cylinder_bored_to_a_thirty_thousandth_wall

def solid (_ : Unit) : Res Solid := .ok (drill 0 0 5 0 10 \ drill 0 0 4.99997 0 10)

end Bench.tangent.cylinder_bored_to_a_thirty_thousandth_wall
