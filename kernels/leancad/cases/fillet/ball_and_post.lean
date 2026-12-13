import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.ball_and_post

def solid (_ : Unit) : Res Solid := (ball o 10 ∪ drill 0 0 4 0 15).filleted (fun p => p.z = root 84) 2

end Bench.fillet.ball_and_post
