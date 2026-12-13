import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.box_walls_meeting

def solid (_ : Unit) : Res Solid := bench10.shell 4 top

end Bench.shell.box_walls_meeting
