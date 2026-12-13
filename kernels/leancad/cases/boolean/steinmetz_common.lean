import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.steinmetz_common

def solid (_ : Unit) : Res Solid := .ok (bars.1 ∩ bars.2)

end Bench.boolean.steinmetz_common
