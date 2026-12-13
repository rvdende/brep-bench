import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.box_hairline_cavity

def solid (_ : Unit) : Res Solid := bench10.shell 3.99 top

end Bench.shell.box_hairline_cavity
