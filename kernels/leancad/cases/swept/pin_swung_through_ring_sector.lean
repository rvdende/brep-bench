import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.pin_swung_through_ring_sector

def solid (_ : Unit) : Res Solid :=
  -- (It passes through the slab of its thickness, out to the ball that the corners of its far end reach, all across
  -- the part: it starts and ends clear of it.)
    .ok (ringBlock \ (block (vec (-13) (-13) (-1 / 2)) (vec 13 13 (1 / 2)) ∩ prim [(.sphere o (11 * 11 + 1 / 4), false)] (some ⟨(-12, -12, -12), (12, 12, 12)⟩)))

end Bench.swept.pin_swung_through_ring_sector
