import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.half_pipe_inward

def solid (_ : Unit) : Res Solid := Sheet.thickened halfPipe 0 2

end Bench.thicken.half_pipe_inward
