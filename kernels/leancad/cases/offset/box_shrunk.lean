import cases.util
open LeanKernel Solid Bench

namespace Bench.offset.box_shrunk

def solid (_ : Unit) : Res Solid := bench10.sharply (-1) fun _ => false

end Bench.offset.box_shrunk
