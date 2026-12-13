import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.ball_flat_deleted

def solid (_ : Unit) : Res Solid := (ball o 5 ∩ halfSpace zAxis 3).edited (without planes)

end Bench.edit.ball_flat_deleted
