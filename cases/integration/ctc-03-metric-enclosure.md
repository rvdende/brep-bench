+++
title = "Metric CTC-03 sheet-metal enclosure"
tags = ["integration", "part", "reference", "sheet-metal", "bend"]
reference = "ctc-03-metric-enclosure.step.gz"
reference_mesh = "ctc-03-metric-enclosure.stl.gz"
origin = "NIST PMI Validation Complex Test Case 3, reconstructed in Firmament by Aetheris at 440510e71a2474830c8bdbdc0d993c0bc22dc198"

[volume]
value = 347016.39911249146
exact = "BREPBench harness mass on the reference STEP. Open CASCADE reads 347016.39911249024."

[area]
value = 353931.29562615184
exact = "BREPBench harness mass on the reference STEP. Open CASCADE reads 353931.29562615213."

[centroid]
value = [-119.26933240531324, 243.36507370709106, 69.52484801870763]
exact = "BREPBench harness mass on the reference STEP. Open CASCADE reads [-119.2693324053133, 243.36507370709177, 69.52484801870888]."

[inertia]
value = [[7112062236.981416, 9995689.709908921, -75467725.51168437], [9995689.709908921, 3130966465.3234158, -172367.23603080562], [-75467725.51168437, -172367.23603080562, 9473750180.113655]]
exact = "BREPBench harness mass on the reference STEP. Open CASCADE reads [[7112062236.984879, 9995689.724563599, -75467725.51168919], [9995689.724563599, 3130966465.319825, -172367.2347393036], [-75467725.51168919, -172367.2347393036, 9473750180.113407]]."
+++

A metric re-authoring with a 240 × 370 mm deck, 2 mm stock, and seven formed
bends with 6 mm inside radii. It has opposed mounting flanges, a recessed
side wall with an inset attachment for a 45° service flange, and 17 openings.
Each ventilation slot is 20 mm wide with a 90 mm straight run and 110 mm
overall length. The reference is the formed enclosure in millimetres, in
its published assembly frame with the deck parallel to XY.

The reference STEP is the Aetheris-authored reconstruction of [NIST PMI Validation Complex Test Case 3](https://www.nist.gov/ctl/smart-connected-systems-division/smart-connected-manufacturing-systems-group/mbe-pmi-0). The companion reference mesh comes from Open CASCADE triangulation of that STEP. Both reference files are contributed under the suite's MIT or Apache-2.0 terms.
