import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.cone_hollowed_to_a_thousandth_wall

def solid (_ : Unit) : Res Solid := .ok (frustum o (vec 0 0 10) 5 0 \ frustum o (vec 0 0 10) 4.999 0)

end Bench.tangent.cone_hollowed_to_a_thousandth_wall
