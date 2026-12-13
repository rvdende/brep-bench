import LeanKernel
/-!
What the boat's parts are drawn with (`kernels/cadrs/src/shared/benchy/tools.rs`): outlines of
lines, arcs and splines in space slid into prisms, and sheets on nets of poles.
-/
open LeanKernel Net
open scoped FloatConst
namespace Bench.Benchy

def pt (x y z : Float) : Pt := ⟨x, y, z⟩
def rad (a : Float) : Float := a * Net.pi / 180

/-! ### The tables -/

inductive Tree where
  | num (x : Float)
  | list (l : Array Tree)
deriving Inhabited

/-- A decimal, its digits as one whole number. -/
def number (s : String) : Float := Id.run do
  let mut n := 0; let mut point := false; let mut after := 0; let mut neg := false
  let mut exp := false; let mut e := 0; let mut eneg := false
  for c in s.toList do
    if exp then
      if c = '-' then eneg := true else if c.isDigit then e := e * 10 + (c.toNat - 48)
    else if c = '-' then neg := true
    else if c = '.' then point := true
    else if c = 'e' then exp := true
    else if c.isDigit then
      n := n * 10 + (c.toNat - 48)
      if point then after := after + 1
  let down := after + (if eneg then e else 0); let up := if eneg then 0 else e
  let x := Float.ofScientific (n * 10 ^ up) true down
  return if neg then -x else x

/-- A table's text as lists in lists. -/
def tree (s : String) : Tree := Id.run do
  let mut stack : Array (Array Tree) := #[#[]]
  let mut word := ""
  for c in s.toList do
    if c = '[' || c = ']' || c = ' ' || c = '\n' then
      if word != "" then
        let x := number word
        stack := stack.modify (stack.size - 1) (·.push (.num x)); word := ""
      if c = '[' then stack := stack.push #[]
      if c = ']' then
        let l := stack.back!
        stack := stack.pop
        stack := stack.modify (stack.size - 1) (·.push (.list l))
    else word := word.push c
  return (stack[0]!)[0]!

def Tree.items : Tree → Array Tree | .list l => l | .num _ => #[]
def Tree.value : Tree → Float | .num x => x | .list _ => 0
def Tree.values (t : Tree) : Array Float := t.items.map Tree.value
def Tree.nat (t : Tree) : Nat := t.value.toUInt64.toNat
/-- A pole: a place, or a place times its weight and that. -/
def Tree.pole (t : Tree) : Pole :=
  let l := t.values
  if l.size < 4 then ⟨pt l[0]! l[1]! l[2]!, 1⟩ else ⟨(pt l[0]! l[1]! l[2]!).smul ((1.0 : Float) / l[3]!), l[3]!⟩
def Tree.poles (t : Tree) : Array Pole := t.items.map Tree.pole
def Tree.net (t : Tree) : Array (Array Pole) := t.items.map Tree.poles
/-- A curve: its degree, its knots and its poles. -/
def Tree.curve (t : Tree) : Nurbs := let l := t.items; ⟨l[0]!.nat, l[1]!.values, l[2]!.poles⟩

/-! ### Outlines -/

def line (a b : Pt) : Path := Net.line a b
/-- The arc about `c` from one angle to another, from `x` towards `y`. -/
def arc (c x y : Pt) (r a b : Float) : Path :=
  let x := x.unit; let y := y.unit
  fun t => let s := a + (b - a) * t; c + x.smul (r * s.cos) + y.smul (r * s.sin)
def start (f : Path) : Pt := f 0
def stop (f : Path) : Pt := f 1
def reversed (f : Path) : Path := fun t => f (1 - t)
def across (p : Pt) : Pt := pt p.x (-p.y) p.z
/-- The piece seen in the plane y = 0, run the other way. -/
def mirrored (f : Path) : Path := fun t => across (f (1 - t))

/-- Outlines in space slid by `depth` along `dir`, which is square to them. -/
def slid (l : Array Path) (dir : Pt) (depth : Float) : Shape :=
  let z := dir.unit; let x := z.across
  -- (Its own two ways lie along nothing in particular.)
  let x := (x.smul 0.8253 + (z.cross x).smul (1 - 0.8253 * 0.8253).sqrt)
  let f : Frame := ⟨l[0]! 0, x, z.cross x, z⟩
  prism f (l.map fun p t => let q := f.back (p t); pt q.x q.y 0) depth

/-- A part of a sheet, or some more than all of it. -/
def part (s : Skin) (a b c d : Float) : Skin := ⟨fun u v => s.at_ (a + (b - a) * u) (c + (d - c) * v), s.form⟩
def mirror (s : Skin) : Skin := ⟨fun u v => across (s.at_ u v), s.form.map across⟩

/-- A spline run on past its last end by `more` of its number, as its last span goes. -/
def longer (l : Array Path) (span more : Float) : Array Path :=
  l.modify (l.size - 1) fun f t => f ((1 + more / span) * t)

end Bench.Benchy
