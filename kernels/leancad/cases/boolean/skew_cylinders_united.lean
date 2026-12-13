import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.skew_cylinders_united

def solid (_ : Unit) : Res Solid := .ok <|
  let k : Surd := 30 * (root 46).inv
  Solid.cylinder (vec 0 0 (-15)) (vec 0 0 15) (ratio 15 2) ∪
    Solid.cylinder (vec (-10) (-8) 5) (vec (-10) (-8) 5 + (vec 6 3 (-1)).smul k) (ratio 15 2)

end Bench.boolean.skew_cylinders_united
