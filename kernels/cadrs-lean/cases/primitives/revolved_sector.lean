import cases.util
open LeanKernel Solid Bench

namespace Bench.primitives.revolved_sector

def solid (_ : Unit) : Res Solid := .ok (sector (revolve washerOutline) 0 1)

end Bench.primitives.revolved_sector
