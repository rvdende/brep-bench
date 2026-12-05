// A cross of two bars standing on the floor, each 40 high with its four walls drafted 2° in as they
// rise: one on the rectangle from (−60, −20) to (60, 20), the other on the rectangle from
// (−20, −60) to (20, 60), the first turned a quarter turn. Each bar has every edge rounded to 8. The
// two united cross in four inside corners, upright creases where a wall of one meets a wall of the
// other, running on between the bars' rounds of their top and bottom edges; every edge where the
// second bar's faces, its rounds' among them, meet the first's is rounded to 8, filled: one ball
// rolled along each whole crease, on across the walls' seams with the rounds to where the crease
// comes to nothing at the top face and the bottom.
unit mm
use std
use std.solids
use std.solids (union)
use std.rounds (round)

in std.top {
  long_foot := step(u: 60mm, v: -20mm) (ls := line) -> step(v: 20mm) (le := line) ->
               step(u: -60mm) (ln := line) -> step(v: -20mm) (lw := line) -> close
  wide_foot := step(u: 20mm, v: -60mm) (ws := line) -> step(v: 60mm) (we := line) ->
               step(u: -20mm) (wn := line) -> step(v: -60mm) (ww := line) -> close
}

long := solid(std.solids.Drafted(long_foot, from: 0mm, to: 40mm, draft: 2deg))
wide := solid(std.solids.Drafted(wide_foot, from: 0mm, to: 40mm, draft: 2deg))
round(r: 8mm) long
round(r: 8mm) wide

part := solid(long)
wide union part
part.wide round(r: 8mm) part.long
