import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.turned_post_cone_turned_rounds_deleted

def solid (_ : Unit) : Res Solid := do (← turnedPost 1).edited (without tori)

end Bench.edit.turned_post_cone_turned_rounds_deleted
