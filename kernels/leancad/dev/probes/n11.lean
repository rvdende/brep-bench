import benchy.Parts
open LeanKernel LeanKernel.Net Bench.Benchy
open scoped LeanKernel.FloatConst
def main : IO Unit := do
  let sh := rail ()
  let b := sh.skins[150]!
  let way := (b.at_ 1 1 - b.at_ 0 1).unit
  for m in (#[1024, 2048] : Array Nat) do
    let f := fun (i : Nat) => b.at_ (i.real / m.real) 1
    let mut big : Array (Nat × Float) := #[]
    for i in [1:m] do
      let d := f (i+1) + f (i-1) - (f i).smul 2
      big := big.push (i, d.len)
    let s := big.qsort fun a b => a.2 > b.2
    IO.println s!"{m}: median {(s[m/2]!).2*1e12}e-12"
    for (i, d) in s.extract 0 14 do IO.println s!"   {i} {d*1e12}e-12 along {(f (i+1) + f (i-1) - (f i).smul 2).dot way * 1e12}"
