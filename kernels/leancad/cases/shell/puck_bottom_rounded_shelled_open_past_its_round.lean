import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.puck_bottom_rounded_shelled_open_past_its_round

def solid (_ : Unit) : Res Solid := do (← puck 2 0).hollowed 3 top

end Bench.shell.puck_bottom_rounded_shelled_open_past_its_round
