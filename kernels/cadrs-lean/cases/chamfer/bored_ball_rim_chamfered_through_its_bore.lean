import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.bored_ball_rim_chamfered_through_its_bore

def solid (_ : Unit) : Res Solid :=
(ball o 5 \ drill 0 0 2 (-6) 6).bevelled (atHeight (root 21)) cylinders (.two (2 * root 21) 1)

end Bench.chamfer.bored_ball_rim_chamfered_through_its_bore
