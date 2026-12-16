import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.elbow_tighter_than_its_tube

def solid (_ : Unit) : Res Solid :=
  do
    -- (About z.) What of the disc is past the axis turns on the other side, and stays within both legs: there a place `ρ` from
    -- the axis is no further than `18 + ρ` from the middle of either, as it is from the disc's own.
    let h := 2 * root 19
    return unions [(← revolvePath (0, -h) [.arc (18, 0) true (0, h)]).sector 0 1,
      cylinder (vec 18 (-40) 0) (vec 18 0 0) 20, cylinder (vec (-40) 18 0) (vec 0 18 0) 20]

end Bench.boolean.elbow_tighter_than_its_tube
