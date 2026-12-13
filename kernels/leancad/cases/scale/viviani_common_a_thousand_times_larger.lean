import cases.util
open LeanKernel Solid Bench

namespace Bench.scale.viviani_common_a_thousand_times_larger

def solid (_ : Unit) : Res Solid := .ok ((ball o 10000 ∩ drill 5000 0 5000 (-12000) 12000))

end Bench.scale.viviani_common_a_thousand_times_larger
