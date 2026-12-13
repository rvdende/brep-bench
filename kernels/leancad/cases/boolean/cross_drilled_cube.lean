import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.cross_drilled_cube

def solid (_ : Unit) : Res Solid := .ok <|
  let a : List Surd := [ratio 15 2, 15, ratio 45 2]
  let r : Surd := ratio 5 2
  cuts (cube 30) (a.map (fun y => Solid.cylinder (vec (-1) y 15) (vec 31 y 15) r) ++
    a.map (fun x => Solid.cylinder (vec x (-1) 15) (vec x 31 15) r) ++
    a.flatMap fun x => a.map fun y => drill x y r (-1) 31)

end Bench.boolean.cross_drilled_cube
