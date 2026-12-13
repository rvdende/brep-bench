import cases.util
open LeanKernel Solid Bench

namespace Bench.chamfer.cube_all_edges_mitered

def solid (_ : Unit) : Res Solid := (cube 10).chamferAll 2 false

end Bench.chamfer.cube_all_edges_mitered
