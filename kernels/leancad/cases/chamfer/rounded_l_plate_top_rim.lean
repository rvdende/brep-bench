import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.rounded_l_plate_top_rim

def solid (_ : Unit) : Res Solid := do
  let plate ← drawnRound [((0, 0), 5), ((60, 0), 5), ((60, 20), 5), ((20, 20), 5), ((20, 40), 5), ((0, 40), 5)] 0 12
  plate.bevelled (atHeight 12) (facing zAxis 12) (.two 2 2)

end Bench.chamfer.rounded_l_plate_top_rim
