import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.hairline_slot

def solid (_ : Unit) : Res Solid := .ok (cube 10 \ block (vec 5 (-1) 5) (vec 5.000001 11 11))

end Bench.tangent.hairline_slot
