import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.prolate_spheroid_hollowed

def round_ (a c : Surd) : Solid :=
  let r := up a
  prim [(.quad (vec 0 0 0) (vec 0 0 1) (a * a) 0 (-(a * a) / (c * c)), false)] (some ⟨(-r, -r, -(up c)), (r, r, up c)⟩)

def solid (_ : Unit) : Res Solid := do return round_ 3 6 \ (← (round_ 3 6).shrunk 1)

end Bench.shell.prolate_spheroid_hollowed
