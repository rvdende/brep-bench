import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.fillet.lobed_plate_rims

def solid (_ : Unit) : Res Net.Shape :=
  let d := 20 * (3.0 : Float).sqrt + 6 * (29.0 : Float).sqrt
  let a := ((3 * (87.0 : Float).sqrt - 10) / 38).acos * 180 / pi
  let up := pt 0 0 1; let down := pt 0 0 (-1)
  let l := (Array.range 6).flatMap fun k =>
    let t := 60 * k.real; let c := arcOf (pt 0 0 0) 40 t t 0; let e := arcOf (pt 0 0 0) d (t + 30) (t + 30) 0
    #[(arcOf c 8 (t - a) (t + a), 1.0), (arcOf e 30 (t + 180 + a) (t + 240 - a), -1.0)]
  let l := l.map fun (f, s) => (f, fun (t : Float) => (f.rate t).cross up |>.unit)
  let at_ := fun (f n : Path) (z d : Float) (t : Float) => f t + (n t).smul d + pt 0 0 z
  .ok ⟨l.flatMap (fun (f, n) => #[Net.ruled (at_ f n 1 0) (at_ f n 11 0), rolled (at_ f n 1 (-1)) n (fun _ => down) 1, rolled (at_ f n 11 (-1)) n (fun _ => up) 1]) ++
    Net.lid (pt 0 0 0) (l.map fun (f, n) => at_ f n 0 (-1)) ++ Net.lid (pt 0 0 12) (l.map fun (f, n) => at_ f n 12 (-1)), fun _ => 1, true⟩

end Bench.fillet.lobed_plate_rims
