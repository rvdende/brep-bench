import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.barrel_shrunk

def solid (_ : Unit) : Res Solid := (ball o 5 ∩ halfSpace zAxis 3 ∩ halfSpace (-zAxis) 3).sharply (-1) fun _ => false

end Bench.offset.barrel_shrunk
