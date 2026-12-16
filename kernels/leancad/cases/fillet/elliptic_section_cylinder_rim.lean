import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.elliptic_section_cylinder_rim

def solid (_ : Unit) : Res Solid := (Solid.cylinder (vec 0 0 0) (vec 0 0 10) (5)).blended (fun p => p.z == (10 : Surd)) (fun | .plane .. => true | _ => false) (.two (1) (3)) (Surd.ofRat (1 / 2))

end Bench.fillet.elliptic_section_cylinder_rim
