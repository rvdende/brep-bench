import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.drilled_plate

def solid (_ : Unit) : Res Solid := .ok <|
  cuts (block o (vec 100 20 10)) ((List.range 9).map fun k => drill (Surd.ofRat (10 * (k + 1 : Nat))) 10 2 (-1) 11)

end Bench.boolean.drilled_plate
