import cases.util
open LeanKernel Solid Bench

namespace Bench.shell.bored_frustum_sealed_below_its_opening_at_three_point_one_times_the_size

def solid (_ : Unit) : Res Solid := (frustum o (vec 0 0 12.4) 18.6 9.3 \ drill 0 0 3.1 (-1) 13).shell 3.1 top

end Bench.shell.bored_frustum_sealed_below_its_opening_at_three_point_one_times_the_size
