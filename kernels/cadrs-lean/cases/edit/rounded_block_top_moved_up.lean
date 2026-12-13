import cases.util
open LeanKernel Solid Bench

namespace Bench.edit.rounded_block_top_moved_up

def solid (_ : Unit) : Res Solid := do
  (← (block o (vec 40 30 10)).filleted (fun p => p.y = 30 && p.z = 10) 3).edited fun s => do
    match s with
    | .cyl c a r2 => return some (.cyl (c + vec 0 0 6) a r2)
    -- (The round was drawn within a plane between its two straight edges.)
    | .plane n d => if !n.y.isZero && !n.z.isZero then return some (.plane n (d + 6 * n.z)) else moving zAxis 10 6 s
    | _ => moving zAxis 10 6 s

end Bench.edit.rounded_block_top_moved_up
