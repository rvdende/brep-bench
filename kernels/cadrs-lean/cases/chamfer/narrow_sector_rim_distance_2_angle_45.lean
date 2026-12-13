import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.narrow_sector_rim_distance_2_angle_45

def solid (_ : Unit) : Res Solid := ballSector (ratio 9 16) 2 45

end Bench.chamfer.narrow_sector_rim_distance_2_angle_45
