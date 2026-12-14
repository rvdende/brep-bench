import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.half_pipe_outward

def solid (_ : Unit) : Res Solid := Sheet.thickened halfPipe 1 0

end Bench.thicken.half_pipe_outward
