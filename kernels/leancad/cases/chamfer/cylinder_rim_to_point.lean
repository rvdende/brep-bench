import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.cylinder_rim_to_point

def solid (_ : Unit) : Res Solid := (drill 0 0 5 0 10).bevelled (atHeight 10) planes (.two 5 5)

end Bench.chamfer.cylinder_rim_to_point
