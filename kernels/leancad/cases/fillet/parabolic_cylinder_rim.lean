import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.parabolic_cylinder_rim

def solid (_ : Unit) : Res Solid := (Solid.cylinder (vec 0 0 0) (vec 0 0 10) (5)).blended (fun p => p.z == (10 : Surd)) (fun | .plane .. => true | _ => false) (.two (2) (2)) 1

end Bench.fillet.parabolic_cylinder_rim
