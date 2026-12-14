import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.capsule_open_base

def solid (_ : Unit) : Res Solid := (drill 0 0 5 0 10 ∪ ball (vec 0 0 10) 5).hollowed 1 (facing (-zAxis) 0)

end Bench.shell.capsule_open_base
