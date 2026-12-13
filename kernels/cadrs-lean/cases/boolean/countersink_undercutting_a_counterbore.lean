import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.countersink_undercutting_a_counterbore

def solid (_ : Unit) : Res Solid := .ok <|
  let x : Surd := ratio 599 10
  cuts (drill 0 0 100 (-20) 20) [drill 0 0 60 0 20, drill x 0 (ratio 7 2) (-15) 0,
    frustum (vec x 0 0) (vec x 0 (-4)) 4 0]

end Bench.boolean.countersink_undercutting_a_counterbore
