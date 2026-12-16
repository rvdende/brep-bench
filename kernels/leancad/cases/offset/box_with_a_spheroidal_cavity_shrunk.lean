import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.box_with_a_spheroidal_cavity_shrunk

def round_ (a c : Surd) : Solid :=
  let r := up a
  prim [(.quad (vec 0 0 0) (vec 0 0 1) (a * a) 0 (-(a * a) / (c * c)), false)] (some ⟨(-r, -r, -(up c)), (r, r, up c)⟩)

def solid (_ : Unit) : Res Solid := (block (vec (-10) (-10) (-10)) (vec 10 10 10) \ round_ 6 3).shrunk 1

end Bench.offset.box_with_a_spheroidal_cavity_shrunk
