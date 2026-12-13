import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.capsule_open_at_its_dome

def solid (_ : Unit) : Res Solid := (drill 0 0 5 0 10 ∪ ball (vec 0 0 10) 5).hollowed 1 fun s => s.kind = "sphere"

end Bench.shell.capsule_open_at_its_dome
