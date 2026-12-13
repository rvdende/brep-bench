import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.cylinder_rim

def solid (_ : Unit) : Res Solid := (drill 0 0 5 0 10).filleted (atHeight 10) 1

end Bench.fillet.cylinder_rim
