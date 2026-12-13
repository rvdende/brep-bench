import cases.util
open LeanKernel Solid Bench

namespace Bench.cnc.pocket_with_an_island

def solid (_ : Unit) : Res Solid := do
  let pocket ← drawnRound [((20, 20), 12), ((140, 20), 12), ((140, 90), 12), ((20, 90), 12)] (-12) 5
  let hole := fun (x, y) => revolve [(0, -14), (4, -10), (4, 5), (0, 5)] |>.moved (vec x y 0)
  let holes ← [(8, 8), (152, 8), (152, 102), (8, 102)].mapM hole
  return cuts (block (vec 0 0 (-20)) (vec 160 110 0)) ([pocket \ drill 60 55 15 (-13) 6, drill 60 55 9 (-6) 5] ++ holes)

end Bench.cnc.pocket_with_an_island
