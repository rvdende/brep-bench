import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.diamond_plug_square_bore

def solid (_ : Unit) : Res Solid := .ok <|
  (block (vec (-2) (-2) 0) (vec 2 2 1) \ block (vec (-1) (-1) 0) (vec 1 1 1)) ∪
    extrude [(ratio 3 2, 0), (0, ratio 3 2), (ratio (-3) 2, 0), (0, ratio (-3) 2)] 0 1

end Bench.boolean.diamond_plug_square_bore
