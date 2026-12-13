import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.spherical_sector_rim_distance_1_angle_45

def solid (_ : Unit) : Res Solid := ballSector (ratio 16 9) 1 45

end Bench.chamfer.spherical_sector_rim_distance_1_angle_45
