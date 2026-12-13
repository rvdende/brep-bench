import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.shaft_two_flats_deleted

def solid (_ : Unit) : Res Solid :=
(drill 0 0 5 0 20 ∩ block (vec (-4) (-6) (-1)) (vec 4 6 21)).edited (without (lying (vec 1 0 0) 4 +++ lying (vec (-1) 0 0) 4))

end Bench.edit.shaft_two_flats_deleted
