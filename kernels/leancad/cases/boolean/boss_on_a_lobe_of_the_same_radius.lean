import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.boss_on_a_lobe_of_the_same_radius

def solid (_ : Unit) : Res Solid := .ok <|
  let m : Surd := 30 - 2 * root 39                 -- the blends' centres
  let t : P2 := (m + ratio 3 8 * (30 - m), ratio 25 4)   -- where one touches a lobe
  let waist := extrude [(-t.1, -t.2), (t.1, -t.2), (30, 0), (t.1, t.2), (-t.1, t.2), (-30, 0)] 0 10
  -- (Above each side only the corners beyond the blends' centres are the waist's.)
  let gap := fun (s : Surd) => extrude [(-m, 4 * s), (m, 4 * s), (m, 7 * s), (-m, 7 * s)] 0 10
  let blend := fun (x y : Surd) => drill x y 6 0 10
  let plate := unions [cuts waist [gap 1, gap (-1), blend m 10, blend (-m) 10, blend m (-10), blend (-m) (-10)],
    drill 30 0 10 0 10, drill (-30) 0 10 0 10]
  plate ∪ drill 30 0 10 0 30

end Bench.boolean.boss_on_a_lobe_of_the_same_radius
