import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.torus_shrunk

def solid (_ : Unit) : Res Solid := (ring o zAxis 10 3).sharply (-1.5) fun _ => false

end Bench.offset.torus_shrunk
