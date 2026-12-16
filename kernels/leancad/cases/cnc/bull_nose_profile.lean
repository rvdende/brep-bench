import cases.util
open LeanKernel Solid Bench

namespace Bench.cnc.bull_nose_profile

def solid (_ : Unit) : Res Solid :=
  do
    let at_ := fun (r : Surd) (a : Nat) => ((60 + r * cosd a, 60 + r * sind a) : P2)
    let d := √(2500 - 1200 * √3)
    -- Round the lobes one way and the valleys the other, from where each touches the next.
    let touch := fun (a b : P2) => ((a.1 + (b.1 - a.1) * 12 / d, a.2 + (b.2 - a.2) * 12 / d) : P2)
    let lap := (List.range 6).flatMap fun k =>
      let lobe := at_ 30 (60 * k); let valley := at_ 40 (60 * k + 30); let next := at_ 30 (60 * (k + 1))
      [Go.round lobe true (touch lobe valley), .round valley false (touch next valley)]
    let here := vec 102 60
    return block (vec 0 0 (-16)) (vec 120 120 0) \
      (← carried (0, 0) [.to (2.5, 0), .arc (2.5, 1.5) true (4, 1.5), .to (4, 25), .to (0, 25)] (here 5)
        ([-4, -8, -10].flatMap (fun z => .to (here z) :: lap ++ [.round (at_ 30 0) true (102, 60)]) ++ [.to (here 5)]))

end Bench.cnc.bull_nose_profile
