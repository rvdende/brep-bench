import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.cylinder_rim_to_dome

def solid (_ : Unit) : Res Solid := (drill 0 0 5 0 10).filleted (atHeight 10) 5

end Bench.fillet.cylinder_rim_to_dome
