import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.angle_bracket_sharp

def solid (_ : Unit) : Res Solid := do
  let sheet := block o (vec 10 8 10)
  return (← sheet.sharply 1 fun s => !(facing (-zAxis) 0 s || facing (vec (-1) 0 0) 0 s)) \ sheet

end Bench.thicken.angle_bracket_sharp
