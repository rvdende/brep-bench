import cases.util
open LeanKernel Solid Bench

namespace Bench.scale.micron_cylinders_crossed

def solid (_ : Unit) : Res Solid :=
.ok (Solid.cylinder (vec (-0.01) 0 0) (vec 0.01 0 0) 0.003 ∩ Solid.cylinder (vec 0 (-0.01) 0) (vec 0 0.01 0) 0.003)

end Bench.scale.micron_cylinders_crossed
