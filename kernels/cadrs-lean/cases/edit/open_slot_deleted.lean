import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.open_slot_deleted

def solid (_ : Unit) : Res Solid :=
(cuts (block o (vec 20 10 10)) [block (vec 8 (-1) (-1)) (vec 12 5 11), drill 10 5 2 (-1) 11]).edited (without (cylinders +++ lying (vec 1 0 0) 8 +++ lying (vec (-1) 0 0) (-12) +++ lying (vec 1 0 0) 12 +++ lying (vec (-1) 0 0) (-8)))

end Bench.edit.open_slot_deleted
