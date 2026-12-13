import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.cylinder_grown

def solid (_ : Unit) : Res Solid := (drill 0 0 5 0 10).grown 1

end Bench.offset.cylinder_grown
