import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.ball_segment_rim_two_distances

def solid (_ : Unit) : Res Solid := (ball o 5 ∩ halfSpace zAxis 3).bevelled (atHeight 3) planes (.two 2 1)

end Bench.chamfer.ball_segment_rim_two_distances
