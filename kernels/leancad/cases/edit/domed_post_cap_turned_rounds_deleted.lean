import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.domed_post_cap_turned_rounds_deleted

def solid (_ : Unit) : Res Solid := do (← domedPost).edited (without tori)

end Bench.edit.domed_post_cap_turned_rounds_deleted
