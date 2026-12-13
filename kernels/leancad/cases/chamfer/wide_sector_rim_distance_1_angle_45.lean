import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.wide_sector_rim_distance_1_angle_45

def solid (_ : Unit) : Res Solid := ballSector (ratio 144 25) 1 45

end Bench.chamfer.wide_sector_rim_distance_1_angle_45
