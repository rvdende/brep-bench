import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.ball_tipped_cone_shrunk_past_its_tip

def solid (_ : Unit) : Res Solid := do (← ballTipped).shrunk 1.5

end Bench.offset.ball_tipped_cone_shrunk_past_its_tip
