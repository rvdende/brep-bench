import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.small_box_widened_a_hundredth_cut

def solid (_ : Unit) : Res Solid :=
  let post := fun (w : Surd) => block (vec (-w / 2) (-w / 2) 0) (vec (w / 2) (w / 2) 0.0015)
  .ok (post 0.001515 \ post 0.0015)

end Bench.tangent.small_box_widened_a_hundredth_cut
