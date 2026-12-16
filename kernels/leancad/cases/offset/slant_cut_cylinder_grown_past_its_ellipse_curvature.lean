import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.slant_cut_cylinder_grown_past_its_ellipse_curvature

def ovalRod (a b : Surd) : Solid :=
  prim [(.tube (vec 0 0 0) (vec a 0 0) (vec 0 b 0), false), (.plane (vec 0 0 1) 10, false), (.plane (vec 0 0 (-1)) 0, false)] (some ⟨(-(up a), -(up b), 0), (up a, up b, 10)⟩)
def slantRod (cos sin : Surd) : Solid :=
  prim [(.cyl (vec 0 0 0) (vec 0 0 1) 9, false), (.plane (vec 0 0 (-1)) 10, false), (.plane (vec (-sin) 0 cos) 0, false)] (some ⟨(-3, -3, -10), (3, 3, 9)⟩)

def solid (_ : Unit) : Res Solid := (slantRod (root 2 / 2) (root 2 / 2)).grown (5 / 2)

end Bench.offset.slant_cut_cylinder_grown_past_its_ellipse_curvature
