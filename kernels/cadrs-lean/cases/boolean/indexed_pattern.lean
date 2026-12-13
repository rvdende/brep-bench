import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.indexed_pattern

def solid (_ : Unit) : Res Solid := .ok <|
  let h : Surd := ratio 1 2
  let s : Surd := root 3 * h
  cuts (drill 0 0 20 (-5) 0) ([(1, 0), (h, s), (-h, s), (-1, 0), (-h, -s), (h, -s)].map fun ((c, s) : P2) =>
    drill (12 * c) (12 * s) 2 (-6) 1)

end Bench.boolean.indexed_pattern
