import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.spherical_sector_rim_two_distances

def solid (_ : Unit) : Res Solid :=
(ball o 5 ∩ prim [(.cone o zAxis (ratio 16 9), false)] none).bevelled (fun _ => true) cones (.two 2 1)

end Bench.chamfer.spherical_sector_rim_two_distances
