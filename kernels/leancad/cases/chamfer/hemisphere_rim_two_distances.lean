import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.hemisphere_rim_two_distances

def solid (_ : Unit) : Res Solid := hemisphere.bevelled (atHeight 0) planes (.two 2 1)

end Bench.chamfer.hemisphere_rim_two_distances
