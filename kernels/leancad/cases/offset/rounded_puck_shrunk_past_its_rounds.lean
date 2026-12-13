import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.rounded_puck_shrunk_past_its_rounds

def solid (_ : Unit) : Res Solid := do (← puck 2 2).shrunk 3

end Bench.offset.rounded_puck_shrunk_past_its_rounds
