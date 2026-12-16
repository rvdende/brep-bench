import cases.util
open LeanKernel Solid Bench

namespace Bench.scale.micro_cylinder_rim_rounded_unequally

def solid (_ : Unit) : Res Solid := (Solid.cylinder (vec 0 0 0) (vec 0 0 (Surd.ofRat (1 / 10))) (Surd.ofRat (1 / 20))).blended (fun p => p.z == ((Surd.ofRat (1 / 10)) : Surd)) (fun | .plane .. => true | _ => false) (.two (Surd.ofRat (1 / 100)) (Surd.ofRat (3 / 100))) (Surd.ofRat (1 / 2))

end Bench.scale.micro_cylinder_rim_rounded_unequally
