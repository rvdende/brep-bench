+++
title = "NIST CTC-03"
tags = ["integration", "part", "reference", "sheet-metal", "bend"]
reference = "nist-ctc-03.step.gz"
reference_mesh = "nist-ctc-03.stl.gz"
origin = "NIST MBE PMI Validation and Conformance Testing Project, Complex Test Case 3: nist_ctc_03_asme1_ap242-e2.stp of https://www.nist.gov/system/files/documents/noindex/2024/06/19/NIST-PMI-STEP-Files.zip, SHA-256 196b665776e75928…; public domain (17 U.S.C. 105)"

[volume]
value = 332122.90762660996
exact = "no closed form: the reference's own, as the harness reads its STEP file; Open CASCADE reads 332122.9076266069"

[area]
value = 354787.6501753441
exact = "the reference's own, as the harness reads its STEP file; Open CASCADE reads 354787.6501753442"

[centroid]
value = [-118.32974693298681, 242.86422820302298, 69.31685776612974]
exact = "the reference's own, as the harness reads its STEP file; Open CASCADE reads [-118.32974693298947, 242.86422820301757, 69.31685776613016]"

[inertia]
value = [[6766056027.360539, 6128504.789491463, -78708437.44919236], [6128504.789491463, 3020418715.0296764, 2933854.3182107387], [-78708437.44919235, 2933854.3182107387, 9043953233.33223]]
exact = "about the centroid, of unit density: the reference's own, as the harness reads its STEP file; Open CASCADE reads [[6766056027.362236, 6128504.797588348, -78708437.44925451], [6128504.797588348, 3020418715.0275164, 2933854.3174524307], [-78708437.44925451, 2933854.3174524307, 9043953233.33149]]"
+++

A sheet-metal bracket: a slotted and pierced web with flanges bent off it, among them an angled tab
with a large hole, from a sheet 1.9075 mm (0.0751 in) thick bent to inside radii of 6.35 mm (1/4
in); its round holes and slot ends are of inch sizes, 3/16 in to 2 in across. It lies as NIST drew it, in millimetres,
from x = −249.56 to 53.40, y = 0 to 485.44 and z = 0 to 162.69. Its solid is one closed B-rep of 120
faces (62 planes and 58 cylinders).

`ctc-03-metric-enclosure` is this part re-authored in Aetheris as a metric release: 2 mm stock, 6 mm
bends and round metric holes and lengths, so a different solid (0.68 like this one); this case is
NIST's own file.

It is a reference shape, not a description: the solid is the one in `nist-ctc-03.step.gz` (beside
this file), NIST's STEP file `nist_ctc_03_asme1_ap242-e2.stp` byte for byte, gzipped. NIST exported
it from one of the project's CAD systems as AP242 with semantic PMI, which the harness passes over.
A **pass** is the original itself: a solid whose volume, area, centroid and inertia tensor (about
the centroid, of unit density) are the reference's as the harness reads the file.

The likeness reads `nist-ctc-03.stl.gz`: Open CASCADE's mesh of the STEP file to a linear deflection
of a ten-thousandth of its diagonal (and an angular one of 0.5), closed, its volume within 1.7e-5 of
the solid's.

From [NIST's MBE PMI project](https://www.nist.gov/ctl/smart-connected-systems-division/smart-connected-manufacturing-systems-group/mbe-pmi-0),
whose test parts are in the public domain; NIST asks that their use be acknowledged.
