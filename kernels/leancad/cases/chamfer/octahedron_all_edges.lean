import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.octahedron_all_edges

def solid (_ : Unit) : Res Solid := (octahedron 10).chamferAll (root 6) true

end Bench.chamfer.octahedron_all_edges
