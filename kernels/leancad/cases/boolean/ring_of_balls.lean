import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.ring_of_balls

def solid (_ : Unit) : Res Solid := .ok <|
  let h : Surd := ratio 1 2
  let s : Surd := root 3 * h
  let quarter : List P2 := [(1, 0), (s, h), (h, s)]
  let all := quarter ++ quarter.map (fun (x, y) => (-y, x)) ++ quarter.map (fun (x, y) => (-x, -y)) ++
    quarter.map fun (x, y) => (y, -x)
  unions (all.map fun (x, y) => ball (vec (10 * x) (10 * y) 0) 3)

end Bench.boolean.ring_of_balls
