import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.hemisphere_rim_distance_1_angle_45

def solid (_ : Unit) : Res Solid := hemisphere.bevelled (atHeight 0) planes (bevel 1 45)

end Bench.chamfer.hemisphere_rim_distance_1_angle_45
