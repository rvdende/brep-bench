import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.tall_frustum_sealed_below_its_opening

def solid (_ : Unit) : Res Solid := (frustum o (vec 0 0 8) 7 1).shell 2 top

end Bench.shell.tall_frustum_sealed_below_its_opening
