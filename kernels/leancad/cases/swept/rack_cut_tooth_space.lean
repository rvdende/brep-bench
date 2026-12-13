import cases.util
open LeanKernel Solid Bench
open Net (pi Pt Shape Skin Frame Path rolled)
open scoped FloatConst

namespace Bench.swept.rack_cut_tooth_space

def solid (_ : Unit) : Res Net.Shape :=
  let m : Net.Motion := rolling
  let at_ := fun (y : Float) => #[pt 18 y (-0.842856), pt 24 y (-3.026666), pt 24 y 3.026666, pt 18 y 0.842856]
  .ok (Net.rod (pt 0 0 0) (pt 0 6 0) 22 \ m.drawn (Net.between (at_ (-2)) (at_ 8)) #[] 2 true)

end Bench.swept.rack_cut_tooth_space
