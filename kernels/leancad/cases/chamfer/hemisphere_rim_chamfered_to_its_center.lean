import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.hemisphere_rim_chamfered_to_its_center

def solid (_ : Unit) : Res Solid := hemisphere.bevelled (atHeight 0) planes (.two 5 1)

end Bench.chamfer.hemisphere_rim_chamfered_to_its_center
