import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.hemisphere_rim_distance_2_angle_45

def solid (_ : Unit) : Res Solid := hemisphere.bevelled (atHeight 0) planes (bevel 2 45)

end Bench.chamfer.hemisphere_rim_distance_2_angle_45
