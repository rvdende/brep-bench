import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.rectangular_pyramid_all_edges

def solid (_ : Unit) : Res Solid :=
(hull [vec (-10) (-6) 0, vec 10 (-6) 0, vec 10 6 0, vec (-10) 6 0, vec 0 0 12]).opened 1.5

end Bench.fillet.rectangular_pyramid_all_edges
