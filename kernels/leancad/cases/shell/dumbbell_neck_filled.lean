import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.dumbbell_neck_filled

def solid (_ : Unit) : Res Solid := dumbbell.hollowed 1.5 top

end Bench.shell.dumbbell_neck_filled
