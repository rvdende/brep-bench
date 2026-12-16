import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.bar_turned_facing_the_axis

def solid (_ : Unit) : Res Solid :=
  do
    let bar ← (block (vec 0 (-2) (-3)) (vec 3 2 3)).placed (vec 10 0 0) (vec (cosd 20) 0 (-(sind 20))) (vec 0 1 0) (vec (sind 20) 0 (cosd 20))
    return ringBlock \ (← bar.turn o (vec 0 0 1) (degrees (-140)) (degrees 140))

end Bench.swept.bar_turned_facing_the_axis
