import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.reuleaux_tetrahedron

def solid (_ : Unit) : Res Solid := .ok <|
  ball o 10 ∩ ball (vec 10 0 0) 10 ∩ ball (vec 5 (5 * root 3) 0) 10 ∩
    ball (vec 5 (ratio 5 3 * root 3) (ratio 10 3 * root 6)) 10

end Bench.boolean.reuleaux_tetrahedron
