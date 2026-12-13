import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.bored_ball_rim_two_distances

def solid (_ : Unit) : Res Solid := (ball o 5 \ drill 0 0 2 (-6) 6).bevelled (atHeight (root 21)) cylinders (.two 2 1)

end Bench.chamfer.bored_ball_rim_two_distances
