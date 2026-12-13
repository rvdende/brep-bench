import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.square_bar_on_its_edge_swung

def solid (_ : Unit) : Res Solid :=
  let bar := fun (t : P2 → P2) => extrude ([(4, 0), (6, 2), (8, 0), (6, -2)].map t) 0 3
  .ok ((revolve [(4, 0), (8, 0), (8, 3), (4, 3)]).sector 0 1 ∪ bar id ∪ bar fun (x, y) => (-y, x))

end Bench.swept.square_bar_on_its_edge_swung
