import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.ball_tipped_cone_hollowed_past_its_tip

def solid (_ : Unit) : Res Solid := do (← ballTipped).hollowed 1.5 fun _ => false

end Bench.shell.ball_tipped_cone_hollowed_past_its_tip
