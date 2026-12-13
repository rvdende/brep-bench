import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.plate_cross_drilled_through_its_holes

def solid (_ : Unit) : Res Solid := .ok <|
  cuts (block o (vec 14 8 4)) [drill (ratio 7 2) 4 (ratio 5 4) (-1) 5, drill (ratio 21 2) 4 (ratio 5 4) (-1) 5,
    Solid.cylinder (vec (-1) (ratio 9 2) 2) (vec 15 (ratio 9 2) 2) (ratio 7 5)]

end Bench.boolean.plate_cross_drilled_through_its_holes
