import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.boss_deleted

def solid (_ : Unit) : Res Solid :=
(drill 0 0 8 (-4) 0 ∪ drill 0 0 3 0 8).edited (without (lying zAxis 8 +++ fun s => match s with | .cyl _ _ r2 => r2 = 9 | _ => false))

end Bench.edit.boss_deleted
