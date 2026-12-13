import cases.util
open LeanKernel Solid Bench

namespace Bench.cnc.flat_end_mill_profile

def solid (_ : Unit) : Res Solid := do
  -- What passes within 3 of the rounded cross, 9 deep: its corners rounded to 6 + 3 and 6 - 3.
  let cross := fun (t out in_ : Surd) => drawnRound [((45 - t, 10 - t), out), ((75 + t, 10 - t), out), ((75 + t, 30 - t), in_),
    ((100 + t, 30 - t), out), ((100 + t, 60 + t), out), ((75 + t, 60 + t), in_), ((75 + t, 80 + t), out), ((45 - t, 80 + t), out),
    ((45 - t, 60 + t), in_), ((20 - t, 60 + t), out), ((20 - t, 30 - t), out), ((45 - t, 30 - t), in_)] (-9) 5
  return block (vec 0 0 (-15)) (vec 120 90 0) \ ((← cross 3 9 3) \ (← cross (-3) 3 9))

end Bench.cnc.flat_end_mill_profile
