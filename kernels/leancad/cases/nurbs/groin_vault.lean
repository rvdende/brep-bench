import cases.util
open LeanKernel Solid Bench

namespace Bench.nurbs.groin_vault

def solid (_ : Unit) : Res Solid :=
  let way := fun (a : P3) => Solid.cylinder (vec 0 0 1 - a.smul 20) (vec 0 0 1 + a.smul 20) 15
  .ok (block (vec (-12) (-12) 0) (vec 12 12 20) ∩ way (vec 1 0 0) ∩ way (vec 0 1 0))

end Bench.nurbs.groin_vault
