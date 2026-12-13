import cases.util
open LeanKernel Solid Bench

namespace Bench.parts.flange

def solid (_ : Unit) : Res Solid :=
  let hole := fun (a : Rat) => let (c, s) := degrees a; drill (24 * c) (24 * s) 3 (-1) 7
  .ok (cuts (drill 0 0 32 0 6 ∪ drill 0 0 15 6 16) (drill 0 0 8 (-1) 17 :: [0, 60, 120, 180, 240, 300].map hole))

end Bench.parts.flange
