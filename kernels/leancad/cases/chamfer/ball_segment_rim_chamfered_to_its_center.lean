import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.ball_segment_rim_chamfered_to_its_center

def solid (_ : Unit) : Res Solid := (ball o 5 ∩ halfSpace zAxis 3).bevelled (atHeight 3) planes (.two 4 1)

end Bench.chamfer.ball_segment_rim_chamfered_to_its_center
