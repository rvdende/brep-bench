import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.box_open_top_outward

def solid (_ : Unit) : Res Solid := do return (← bench10.wrapped 1 top) ∩ halfSpace zAxis 6

end Bench.shell.box_open_top_outward
