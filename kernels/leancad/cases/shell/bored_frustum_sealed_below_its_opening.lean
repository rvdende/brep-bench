import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.bored_frustum_sealed_below_its_opening

def solid (_ : Unit) : Res Solid := (frustum o (vec 0 0 4) 6 3 \ drill 0 0 1 (-1) 5).shell 1 top

end Bench.shell.bored_frustum_sealed_below_its_opening
