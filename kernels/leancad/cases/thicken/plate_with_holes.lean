import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.plate_with_holes

def solid (_ : Unit) : Res Solid :=
  let outline := cuts (block (vec (-10) (-10) (-1)) (vec 10 10 1)) [drill (-5) 0 3 (-1) 1, drill 5 0 3 (-1) 1]
  Sheet.thickened ⟨halfSpace zAxis 0, outline⟩ 1 1

end Bench.thicken.plate_with_holes
