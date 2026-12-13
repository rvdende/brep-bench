import cases.util
open LeanKernel Solid Bench

namespace Bench.sweep.duct_elbow

def solid (_ : Unit) : Res Solid :=
  let square := fun (h : Surd) => revolve [(30 - h, -h), (30 + h, -h), (30 + h, h), (30 - h, h)]
  .ok ((square 9 \ square 7).sector 0 1)

end Bench.sweep.duct_elbow
