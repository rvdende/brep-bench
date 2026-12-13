import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.torus_grown_to_its_hole

def solid (_ : Unit) : Res Solid := (ring o zAxis 4 2).sharply 2 fun _ => false

end Bench.offset.torus_grown_to_its_hole
