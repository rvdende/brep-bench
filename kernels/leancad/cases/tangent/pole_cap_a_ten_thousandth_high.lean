import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.pole_cap_a_ten_thousandth_high

def solid (_ : Unit) : Res Solid := .ok (ball o 5 ∩ halfSpace (vec 0 0 (-1)) (-4.9999))

end Bench.tangent.pole_cap_a_ten_thousandth_high
