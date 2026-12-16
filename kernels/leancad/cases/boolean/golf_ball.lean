import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.golf_ball

def solid (_ : Unit) : Res Solid :=
  let g := (1 + root 5) / 2
    let corners : List P3 := [-1, 1].flatMap fun a => [-g, g].flatMap fun b => [vec 0 a b, vec a b 0, vec b 0 a]
    let near := fun (p q : P3) => (p - q).dot (p - q) = 4
    -- (Each edge and each face once: by its corners in the row's own order.)
    let edges := (Brep.pairs corners).filter fun (p, q) => near p q
    let faces := edges.flatMap fun (p, q) => ((corners.dropWhile (· != q)).drop 1).filterMap fun r =>
      if near p r && near q r then some (p + q + r) else none
    .ok ((ball o 10).cuts ((corners ++ edges.map (fun (e : P3 × P3) => e.1 + e.2) ++ faces).map fun (d : P3) => ball (d.smul (10.6 / √(d.dot d))) 1.2))

end Bench.boolean.golf_ball
