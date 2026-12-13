import cases.util
open LeanKernel Solid Bench

namespace Bench.parts.pocketed_tray

def solid (_ : Unit) : Res Solid :=
  let tray := block (vec (-36) 0 (-24)) (vec 36 16 24) \ block (vec (-33) (-1) (-21)) (vec 33 13 21)
  let at_ := [(26, 14), (-26, 14), (-26, -14), (26, -14)]
  let rod := fun (r : Surd) ((x, z) : P2) => Solid.cylinder (vec x 5 z) (vec x 13 z) r
  .ok (cuts (unions (tray :: at_.map (rod 5))) (at_.map (rod 2)))

end Bench.parts.pocketed_tray
