+++
title = "NIST CTC-01"
tags = ["integration", "part", "reference", "machined"]
reference = "nist-ctc-01.step.gz"
reference_mesh = "nist-ctc-01.stl.gz"
origin = "NIST MBE PMI Validation and Conformance Testing Project, Complex Test Case 1: nist_ctc_01_asme1_ap242-e1.stp of https://www.nist.gov/system/files/documents/noindex/2024/06/19/NIST-PMI-STEP-Files.zip, SHA-256 85a5752da05f53c4…; public domain (17 U.S.C. 105)"

[volume]
value = 14644823.28013396
exact = "no closed form: the reference's own, as the harness reads its STEP file; Open CASCADE reads 14644823.285159476"

[area]
value = 807080.8225906135
exact = "the reference's own, as the harness reads its STEP file; Open CASCADE reads 807080.8221618008"

[centroid]
value = [-2.2926438505981017, -1.363451625940916, -32.29744278507785]
exact = "the reference's own, as the harness reads its STEP file; Open CASCADE reads [-2.292644505543578, -1.3634516781298107, -32.297441758171075]"

[inertia]
value = [[212149876370.15942, 5561767956.861849, -431377517.72456884], [5561767956.861849, 1045794734717.0835, -218525250.6428439], [-431377517.72456884, -218525250.6428439, 1238465701433.5295]]
exact = "about the centroid, of unit density: the reference's own, as the harness reads its STEP file; Open CASCADE reads [[212149906142.17633, 5561771105.837806, -431377695.986362], [5561771105.837806, 1045794672157.5336, -218525285.10523605], [-431377695.986362, -218525285.10523605, 1238465668570.3833]]"
+++

A machined plate: a dog-bone outline with notches in its long edges, four lugs below, a hexagonal
boss on top, slots and through holes, and two side drills ending in conical points. The lug root
fillets end on the curved waist walls. It lies as NIST drew it, in millimetres, from x = −400 to
400, y = −225 to 225 and z = −100 to 50. Its solid is one closed B-rep of 117 faces (57 cylinders,
56 planes and 4 cones).

It is a reference shape, not a description: the solid is the one in `nist-ctc-01.step.gz` (beside
this file), NIST's STEP file `nist_ctc_01_asme1_ap242-e1.stp` byte for byte, gzipped. NIST exported
it from one of the project's CAD systems as AP242 with semantic PMI, which the harness passes over.
A **pass** is the original itself: a solid whose volume, area, centroid and inertia tensor (about
the centroid, of unit density) are the reference's as the harness reads the file.

The likeness reads `nist-ctc-01.stl.gz`: Open CASCADE's mesh of the STEP file to a linear deflection
of a ten-thousandth of its diagonal (and an angular one of 0.5), closed, its volume within 8.1e-5 of
the solid's.

From [NIST's MBE PMI project](https://www.nist.gov/ctl/smart-connected-systems-division/smart-connected-manufacturing-systems-group/mbe-pmi-0),
whose test parts are in the public domain; NIST asks that their use be acknowledged.
