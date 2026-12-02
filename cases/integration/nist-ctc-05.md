+++
title = "NIST CTC-05"
tags = ["integration", "part", "reference", "turned", "machined"]
tolerance = 4e-6
reference = "nist-ctc-05.step.gz"
reference_mesh = "nist-ctc-05.stl.gz"
origin = "NIST MBE PMI Validation and Conformance Testing Project, Complex Test Case 5: nist_ctc_05_asme1_ap242-e1.stp of https://www.nist.gov/system/files/documents/noindex/2024/06/19/NIST-PMI-STEP-Files.zip, SHA-256 59bbc09a34621c03…; public domain (17 U.S.C. 105)"

[volume]
value = 12694903.136909517
exact = "no closed form: the reference's own, as the harness reads its STEP file; Open CASCADE reads 12694917.589206552"

[area]
value = 861242.3204615811
exact = "the reference's own, as the harness reads its STEP file; Open CASCADE reads 861243.3490112612"

[centroid]
value = [-0.004456092297390588, -1.0106205633505807, 99.72346006103206]
exact = "the reference's own, as the harness reads its STEP file; Open CASCADE reads [-0.004467856960761304, -1.010618324525519, 99.72355044438385]"

[inertia]
value = [[276314901930.17334, 2300016.577264997, 7850913.362138247], [2300016.577264997, 305192140575.4562, 591100964.0942059], [7850913.362138248, 591100964.0942061, 318125559372.9151]]
exact = "about the centroid, of unit density: the reference's own, as the harness reads its STEP file; Open CASCADE reads [[276315287275.9304, 2318485.2938605347, 7843459.7196421465], [2318485.2938605347, 305192710281.73096, 591099119.7565563], [7843459.7196421465, 591099119.7565563, 318125885634.86774]]"
+++

A turned part: a stepped shaft rising from a hub on a wide flange ringed by bolt holes, with flats
and a drilled block milled on the shaft. It lies as NIST drew it, its axis along z, from x = −263.53
to 263.53, y = −279.40 to 279.40 and z = 0 to 482.60 millimetres; the file is written in inches
(10.375, 11 and 19 inches), and the harness reads it in millimetres. Its solid is one closed B-rep
of 156 faces (67 cylinders, 62 planes, 13 cones, 6 tori, 4 rational B-spline surfaces and 4
spheres).

It is a reference shape, not a description: the solid is the one in `nist-ctc-05.step.gz` (beside
this file), NIST's STEP file `nist_ctc_05_asme1_ap242-e1.stp` byte for byte, gzipped. NIST exported
it from one of the project's CAD systems as AP242 with semantic PMI, which the harness passes over.
A **pass** is the original itself: a solid whose volume, area, centroid and inertia tensor (about
the centroid, of unit density) are the reference's as the harness reads the file.

Its answer is known only to 4e-6, not the usual 1e-6. Its edges stand up to 0.017 off their faces,
so two careful readings of it disagree: Open CASCADE's and the harness's part by 1.1e-6 in volume,
1.2e-6 in area and 1.8e-6 in inertia (a third, cad-kernel's reader, comes within 1e-8 of the
harness's volume and 4e-7 of its area). The tolerance is twice that, so that the original is not
failed by the file's slack.

The likeness reads `nist-ctc-05.stl.gz`: Open CASCADE's mesh of the STEP file to a linear deflection
of a ten-thousandth of its diagonal (and an angular one of 0.5), closed, its volume within 1.0e-4 of
the solid's.

From [NIST's MBE PMI project](https://www.nist.gov/ctl/smart-connected-systems-division/smart-connected-manufacturing-systems-group/mbe-pmi-0),
whose test parts are in the public domain; NIST asks that their use be acknowledged.
