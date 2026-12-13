import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.shaft_flat_deleted

def solid (_ : Unit) : Res Solid := (drill 0 0 5 0 20 ∩ halfSpace (vec 0 (-1) 0) 4).edited (without (lying (vec 0 (-1) 0) 4))

end Bench.edit.shaft_flat_deleted
