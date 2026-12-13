/-
The runner: `brep-bench-cadrs-lean CASE OUT.stl [OUT.step]` (SPEC.md, "A runner").
-/
import registry
open LeanKernel

def quote (s : String) : String := "\"" ++ (s.replace "\\" "\\\\").replace "\"" "\\\"" ++ "\""

def main (args : List String) : IO UInt32 := do
  match args with
  | ["--version"] => IO.println "cadrs-lean 0.1.0"; return 0
  | name :: _ :: rest =>
    let some (_, solid) := registry.find? (·.1 = name) | IO.eprintln s!"no case {name}"; return 1
    let some out := rest.head? | IO.eprintln "this kernel answers in STEP: OUT.step is wanted"; return 1
    let start ← IO.monoNanosNow
    let made ← IO.lazyPure fun _ => (solid ()).bind (·.step name)
    match made with
    | .error why =>
      let spent := (← IO.monoNanosNow) - start
      IO.println ("{\"status\": \"refused\", \"reason\": " ++ quote why ++ ", \"seconds\": " ++ toString spent ++ "e-9}")
    | .ok text =>
      IO.FS.writeFile out text
      let spent := (← IO.monoNanosNow) - start
      IO.println ("{\"status\": \"ok\", \"seconds\": " ++ toString spent ++ "e-9}")
    return 0
  | _ => IO.eprintln "CASE OUT.stl [OUT.step]"; return 1
