import cases.util
open LeanKernel Solid Bench

namespace Bench.parts.enclosure_with_corner_posts

def solid (_ : Unit) : Res Solid := do
  let box ← drawnRound [((-40, -25), 6), ((40, -25), 6), ((40, 25), 6), ((-40, 25), 6)] 0 25
  let shelled ← box.hollowed 2 top
  let corners : List (Surd × Surd) := [(34, 19), (-34, 19), (-34, -19), (34, -19)]
  return cuts (corners.foldl (fun s (x, y) => s ∪ drill x y 4 2 20) shelled) (corners.map fun (x, y) => drill x y 1.5 10 21)

end Bench.parts.enclosure_with_corner_posts
