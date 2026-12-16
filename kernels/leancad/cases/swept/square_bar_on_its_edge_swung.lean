import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.square_bar_on_its_edge_swung

def solid (_ : Unit) : Res Solid :=
  (extrude [(4, 0), (6, -2), (8, 0), (6, 2)] 0 3).turn o (vec 0 0 1) (1, 0) (0, 1)

end Bench.swept.square_bar_on_its_edge_swung
