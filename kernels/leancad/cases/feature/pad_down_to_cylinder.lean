import cases.util
open LeanKernel Solid Bench

namespace Bench.feature.pad_down_to_cylinder

-- (Run on down to the axis, inside the cylinder.)
def solid (_ : Unit) : Res Solid :=
.ok (Solid.cylinder (vec (-20) 0 0) (vec 20 0 0) 10 ∪ block (vec (-3) (-3) 0) (vec 3 3 15))

end Bench.feature.pad_down_to_cylinder
