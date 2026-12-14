import cases.util
open LeanKernel Solid Bench

namespace Bench.sweep.hollow_reducer

def solid (_ : Unit) : Res Solid := do
  let square := fun (h y : Surd) => [vec (-h) y (-h), vec h y (-h), vec h y h, vec (-h) y h]
  return (← Solid.loft (square 12 0) (square 6 40)) \ (← Solid.loft (square 10 0) (square 4 40))

end Bench.sweep.hollow_reducer
