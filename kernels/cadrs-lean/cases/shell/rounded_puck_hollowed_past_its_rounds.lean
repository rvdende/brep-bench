import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.rounded_puck_hollowed_past_its_rounds

def solid (_ : Unit) : Res Solid := do (← puck 2 2).hollowed 3 fun _ => false

end Bench.shell.rounded_puck_hollowed_past_its_rounds
