import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.side_notch_deleted

def solid (_ : Unit) : Res Solid := (block o (vec 20 10 10) \ drill 10 0 3 (-1) 11).edited (without cylinders)

end Bench.edit.side_notch_deleted
