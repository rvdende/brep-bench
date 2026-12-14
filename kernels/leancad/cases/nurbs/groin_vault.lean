import cases.util
import LeanKernel.Plainer
open LeanKernel Solid Bench

namespace Bench.nurbs.groin_vault

-- A block under its arch, as the spline it is given as, and the same turned a quarter.
def solid (_ : Unit) : Res Solid := do
  let arch : Spline := ⟨1, 2, #[0, 0, 1, 1], #[0, 0, 0, 1, 1, 1],
    (#[-12, 12] : Array Surd).map fun x => #[(vec x (-12) 10, 1), (vec x 0 26, 3 / 5), (vec x 12 10, 1)]⟩
  let barrel := block (vec (-12) (-12) 0) (vec 12 12 26) ∩ (← arch.side o)
  return barrel ∩ (← barrel.turned 0 1)

end Bench.nurbs.groin_vault
