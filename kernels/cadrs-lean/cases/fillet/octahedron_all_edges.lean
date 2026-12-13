import cases.util
open LeanKernel Solid Bench

namespace Bench.fillet.octahedron_all_edges

def solid (_ : Unit) : Res Solid := (octahedron 10).opened 2

end Bench.fillet.octahedron_all_edges
