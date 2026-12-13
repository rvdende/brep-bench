import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.octahedron_all_edges_mitered

def solid (_ : Unit) : Res Solid := (octahedron 10).chamferAll (root 6) false

end Bench.chamfer.octahedron_all_edges_mitered
