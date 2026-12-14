import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.cnc.ball_end_surface_raster

-- The moves from one pass to the next, the plunge and the rise are all off the plate.
def solid (_ : Unit) : Res Net.Shape :=
  let y := pt 0 1 0
  -- The middle of the mill's ball at each point of each pass; one it goes straight on through is no corner.
  let passes := (Array.range 41).map fun j => (Array.range 23).foldl (init := (#[] : Array Pt)) fun l i =>
    let (x, y) := (5 * i.real - 5, 2 * j.real)
    let p := pt x y (-5 + 4 * (pi * x / 50).sin * (pi * y / 40).sin + 3)
    if l.size > 1 && ((p - l.back!).unit - (l.back! - l[l.size - 2]!).unit).len < 1e-12 then l.pop.push p else l.push p
  let down := fun (a b : Pt) => (y.cross (b - a)).unit
  -- Round the ball from its lowest line, 45° to each side: further out the next pass, 2 away, goes deeper.
  let under := fun (c d : Pt) (v : Float) => let t := pi / 4 * (2 * v - 1); c + d.smul (3 * t.cos) + y.smul (3 * t.sin)
  let sheets := passes.flatMap fun l => (Array.range (l.size - 1)).flatMap fun i =>
    let a := l[i]!; let b := l[i + 1]!; let d := down a b
    let move : Skin := ⟨fun u v => under (a.mix b u) d v, .cyl a (b - a).unit 3⟩
    -- (Where the way turns up the ball shows between two moves; where it turns down they cross before it.)
    if i + 2 < l.size && (down b l[i + 2]!).x > d.x then
      #[move, ⟨fun u v => under b (Net.turnTo d (down b l[i + 2]!) u) v, .ball b 3⟩]
    else #[move]
  -- The whole mill from `a` to `b`: its ball, and its shank over it. (Its top is never less than 21 over the plate.)
  let far := fun (a b p : Pt) =>
    let w := b - a; let q := p - a
    let at_ := fun (t : Float) => a + w.smul (max 0 (min 1 t))
    let aside := at_ (q.x / w.x) - p
    -- (The lowest of it that stands over the place.)
    let h := (max 0 (9 - q.y * q.y)).sqrt
    let low := at_ ((q.x + (if w.z > 0 then -h else h)) / w.x)
    min ((p - at_ (q.dot w / w.dot w)).len - 3) (max ((pt aside.x aside.y 0).len - 3) (low.z - p.z))
  let side := fun (p : Pt) => passes.foldl (init := 1e300) fun m l =>
    if (p.y - (l[0]!).y).abs > 4 then m else
      (Array.range (l.size - 1)).foldl (init := m) fun m i =>
        let a := l[i]!; let b := l[i + 1]!
        if p.x < a.x - 4 || p.x > b.x + 4 then m else min m (far a b p)
  .ok (Net.box (pt 0 0 (-20)) (pt 100 80 0) \ (⟨sheets, side, false⟩ : Shape))

end Bench.cnc.ball_end_surface_raster
