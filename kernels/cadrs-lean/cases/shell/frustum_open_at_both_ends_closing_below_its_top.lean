import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.frustum_open_at_both_ends_closing_below_its_top

def solid (_ : Unit) : Res Solid := (frustum o (vec 0 0 4) 6 3).shell 2.7 fun s => s.kind = "plane"

end Bench.shell.frustum_open_at_both_ends_closing_below_its_top
