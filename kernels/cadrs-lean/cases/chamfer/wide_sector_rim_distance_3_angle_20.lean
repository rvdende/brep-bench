import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.wide_sector_rim_distance_3_angle_20

def solid (_ : Unit) : Res Solid := ballSector (ratio 144 25) 3 20

end Bench.chamfer.wide_sector_rim_distance_3_angle_20
