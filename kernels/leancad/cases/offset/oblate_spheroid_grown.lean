import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.oblate_spheroid_grown

def round_ (a c : Surd) : Solid :=
  let r := up a
  prim [(.quad (vec 0 0 0) (vec 0 0 1) (a * a) 0 (-(a * a) / (c * c)), false)] (some ⟨(-r, -r, -(up c)), (r, r, up c)⟩)

def solid (_ : Unit) : Res Solid := (round_ 6 3).grown 1

end Bench.offset.oblate_spheroid_grown
