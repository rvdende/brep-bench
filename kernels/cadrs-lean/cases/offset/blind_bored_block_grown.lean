import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.blind_bored_block_grown

def solid (asked : String → Rat → Rat) : Res Solid := do
  let x := Surd.ofRat (asked "length" 20 / 2)
  let y := Surd.ofRat (asked "width" 20 / 2)
  let z := Surd.ofRat (asked "height" 10)
  let r := Surd.ofRat (asked "fillet" 0)
  let whole := block (vec (-x) (-y) 0) (vec x y z)
  let rounded ← if r.sign > 0 then whole.opened r else .ok whole
  return ← (rounded \ drill 0 0 (Surd.ofRat (asked "diameter" 6 / 2)) (z - Surd.ofRat (asked "depth" 8)) (z + 1)).grown (Surd.ofRat (asked "growth" 4))

end Bench.offset.blind_bored_block_grown
