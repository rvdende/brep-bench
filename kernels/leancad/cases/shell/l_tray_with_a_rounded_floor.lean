import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.l_tray_with_a_rounded_floor

def solid (_ : Unit) : Res Solid := do
  let block ← drawnRound [((0, 0), 5), ((60, 0), 5), ((60, 20), 5), ((20, 20), 5), ((20, 40), 5), ((0, 40), 5)] 0 20
  let rounded ← block.filleted (atHeight 0) 4
  rounded.hollowed 2 top

end Bench.shell.l_tray_with_a_rounded_floor
