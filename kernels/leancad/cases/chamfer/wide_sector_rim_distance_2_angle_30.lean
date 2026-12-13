import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.wide_sector_rim_distance_2_angle_30

def solid (_ : Unit) : Res Solid := ballSector (ratio 144 25) 2 30

end Bench.chamfer.wide_sector_rim_distance_2_angle_30
