import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.box_paper_thin

def solid (_ : Unit) : Res Solid := bench10.shell 0.001 top

end Bench.shell.box_paper_thin
