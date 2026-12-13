import cases.util
open LeanKernel Solid Bench

namespace Bench.thicken.v_bracket_sharp

def solid (_ : Unit) : Res Solid := do
  -- The wedge between the floor and the wall, sharp at the crease, cut square at the sheet's ends.
  let wedge := (extrude [(0, 0), (10, 0), (5, 5 * root 3)] (-8) 0)
  let sheet := fun s => !(facing (vec 0 (-1) 0) 0 s || facing (vec (-root 3) 1 0) 0 s)
  let wall := vec 5 (5 * root 3) 0
  -- (Each slab ends square to its own face.)
  let ends := halfSpace (vec 1 0 0) 10 ∩ halfSpace (vec 1 (root 3) 0) (wall.dot (vec 1 (root 3) 0))
  ((← wedge.sharply 1 sheet) \ wedge ∩ ends).upright

end Bench.thicken.v_bracket_sharp
