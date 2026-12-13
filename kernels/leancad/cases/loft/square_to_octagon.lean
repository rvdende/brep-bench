import cases.util
open LeanKernel Solid Bench

namespace Bench.loft.square_to_octagon

def solid (_ : Unit) : Res Solid :=
  let square := [vec (-20) (-20) 0, vec 20 (-20) 0, vec 20 20 0, vec (-20) 20 0]
  let top : List P2 := [(6, -14), (14, -6), (14, 6), (6, 14), (-6, 14), (-14, 6), (-14, -6), (-6, -14)]
  .ok (hull (square ++ top.map fun (x, y) => vec x y 30))

end Bench.loft.square_to_octagon
