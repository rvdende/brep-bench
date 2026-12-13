import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.spherical_sector_rim_distance_2_angle_60

def solid (_ : Unit) : Res Solid := ballSector (ratio 16 9) 2 60

end Bench.chamfer.spherical_sector_rim_distance_2_angle_60
