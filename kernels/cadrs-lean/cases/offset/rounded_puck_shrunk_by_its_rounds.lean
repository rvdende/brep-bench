import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.rounded_puck_shrunk_by_its_rounds

def solid (_ : Unit) : Res Solid := do (← puck 2 2).shrunk 2

end Bench.offset.rounded_puck_shrunk_by_its_rounds
