import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.angle_bracket_rounded

def solid (_ : Unit) : Res Solid :=
(block o (vec 10 8 10)).wrapped 1 fun s => !(facing (-zAxis) 0 s || facing (vec (-1) 0 0) 0 s)

end Bench.thicken.angle_bracket_rounded
