import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.shaft_round_groove_deleted

def solid (_ : Unit) : Res Solid := (drill 0 0 5 0 20 \ ring (vec 0 0 10) zAxis 5 1.5).edited (without tori)

end Bench.edit.shaft_round_groove_deleted
