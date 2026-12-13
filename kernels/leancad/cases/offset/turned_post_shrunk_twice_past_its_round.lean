import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.turned_post_shrunk_twice_past_its_round

def solid (_ : Unit) : Res Solid := do (← turnedPost 1).shrunk 2

end Bench.offset.turned_post_shrunk_twice_past_its_round
