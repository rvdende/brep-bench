"""A parameterized case's numbers (SPEC.md, "A parameterized case"): the harness gives them as one
JSON object of numbers by name in BREP_BENCH_PARAMS. A name it does not give keeps the value the
implementation passes, the case's public one, so that run by hand, with nothing set, an
implementation builds the case's public instance."""
import json
import os

_GIVEN = json.loads(os.environ.get("BREP_BENCH_PARAMS") or "{}")


def param(name, public):
    return float(_GIVEN.get(name, public))
