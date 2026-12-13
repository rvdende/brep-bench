import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.slant_cut_cylinder_grown

def solid (_ : Unit) : Res Solid := (drill 0 0 3 (-10) 10 ∩ halfSpace (vec (-1) 0 1) 0).grown 1

end Bench.offset.slant_cut_cylinder_grown
