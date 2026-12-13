import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.spherical_sector_rim_distance_3_angle_30

def solid (_ : Unit) : Res Solid := ballSector (ratio 16 9) 3 30

end Bench.chamfer.spherical_sector_rim_distance_3_angle_30
