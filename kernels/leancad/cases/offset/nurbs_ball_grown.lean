import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.nurbs_ball_grown

def solid (_ : Unit) : Res Solid := do (← (splineBall o).side o).grown 2

end Bench.offset.nurbs_ball_grown
