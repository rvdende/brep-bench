import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.ball_tipped_cone_shelled_open_past_its_tip

def solid (_ : Unit) : Res Solid := do (← ballTipped).hollowed 1.5 (facing (-zAxis) 0)

end Bench.shell.ball_tipped_cone_shelled_open_past_its_tip
