/-
Shapes more than one case starts from.
-/
import LeanKernel
open LeanKernel Solid

namespace Bench

def o : P3 := vec 0 0 0
def zAxis : P3 := vec 0 0 1
def washerOutline : List P2 := [(6, 0), (10, 0), (10, 4), (6, 4)]
def cube (a : Surd) : Solid := block o (vec a a a)
def blockA : Solid := block o (vec 10 10 10)
def blockB : Solid := block (vec 5 5 0) (vec 15 15 10)
def drill (x y r lo hi : Surd) : Solid := Solid.cylinder (vec x y lo) (vec x y hi) r
def chainOfThreeBalls : Solid := ball o 5 ∪ ball (vec 7 0 0) 4 ∪ ball (vec 10 4 0) 3
def bars : Solid × Solid := (Solid.cylinder (vec (-15) 0 0) (vec 15 0 0) 5, Solid.cylinder (vec 0 (-15) 0) (vec 0 15 0) 5)
def octahedron (a : Surd) : Solid :=
  let s : List Surd := [1, -1]
  prim (s.flatMap fun x => s.flatMap fun y => s.map fun z => (.plane (vec x y z) a, false))
    (some ((Box.point o).grow (up a)))

end Bench
