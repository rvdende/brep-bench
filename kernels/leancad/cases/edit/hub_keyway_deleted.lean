import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.hub_keyway_deleted

def solid (_ : Unit) : Res Solid :=
  let floor := lying (vec 0 (-1) 0) 5 +++ lying (vec 1 0 0) 1 +++ lying (vec (-1) 0 0) 1
  (cuts (drill 0 0 10 0 20) [drill 0 0 4 0 20, block (vec (-1) (-5) 0) (vec 1 0 20)]).edited (without floor)

end Bench.edit.hub_keyway_deleted
