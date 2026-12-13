import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.ball_on_post_two_distances

def solid (_ : Unit) : Res Solid := (drill 0 0 3 0 10 ∪ ball (vec 0 0 10) 5).bevelled (atHeight 6) cylinders (.two 2 1)

end Bench.chamfer.ball_on_post_two_distances
