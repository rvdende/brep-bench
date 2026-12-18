import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.slotted_panel

def solid (_ : Unit) : Res Solid :=
  let n := fun (k : Nat) => Surd.ofRat k
  let slot := fun (i j : Nat) =>
    let (x, y) := (n (12 + 16 * i), n (12 + 12 * j))
    block (vec (x - 4) (y - 2) (-1)) (vec (x + 4) (y + 2) 4) ∪ drill (x - 4) y 2 (-1) 4 ∪ drill (x + 4) y 2 (-1) 4
  .ok (cuts (block o (vec 200 120 3)) ((List.range 12).flatMap fun i => (List.range 9).map fun j => slot i j))

end Bench.boolean.slotted_panel
