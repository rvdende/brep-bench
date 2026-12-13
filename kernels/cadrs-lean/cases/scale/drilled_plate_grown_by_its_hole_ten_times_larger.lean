import cases.util
open LeanKernel Solid Bench

namespace Bench.scale.drilled_plate_grown_by_its_hole_ten_times_larger

def solid (_ : Unit) : Res Solid := (drilled 100 40 30).grown 30

end Bench.scale.drilled_plate_grown_by_its_hole_ten_times_larger
