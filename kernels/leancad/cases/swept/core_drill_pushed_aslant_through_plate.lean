import cases.util
open LeanKernel Solid Bench

namespace Bench.swept.core_drill_pushed_aslant_through_plate

def solid (_ : Unit) : Res Solid :=
  -- (A tube slid along its own axis passes through the tube run on from where it starts to where it stops, which is
  -- through the plate: the core within it stays.)
  let on := vec (sind 30) 0 (cosd 30)
  let bar := Solid.cylinder (vec 0 0 2 - on.smul 18) (vec 0 0 2 + on.smul 18)
  .ok (block (vec (-10) (-10) 0) (vec 10 10 4) \ (bar 2.5 \ bar 1.5))

end Bench.swept.core_drill_pushed_aslant_through_plate
