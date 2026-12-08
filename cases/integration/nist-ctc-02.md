+++
title = "NIST CTC-02"
tags = ["integration", "part", "reference", "casting", "fillet"]
tolerance = 4e-6
reference = "nist-ctc-02.step.gz"
reference_mesh = "nist-ctc-02.stl.gz"
origin = "NIST MBE PMI Validation and Conformance Testing Project, Complex Test Case 2: nist_ctc_02_asme1_ap242-e2.stp of https://www.nist.gov/system/files/documents/noindex/2024/06/19/NIST-PMI-STEP-Files.zip, SHA-256 99a0a2079ddeb64d…; public domain (17 U.S.C. 105)"

[volume]
value = 47106816.176025316
exact = "no closed form: the reference's own, as the harness reads its STEP file; Open CASCADE reads 47106842.25289927"

[area]
value = 2480623.9346810286
exact = "the reference's own, as the harness reads its STEP file; Open CASCADE reads 2480623.9991768165"

[centroid]
value = [-0.004151307519014193, 358.6207530230817, -178.16972745696725]
exact = "the reference's own, as the harness reads its STEP file; Open CASCADE reads [-0.004179411898955731, 358.6207559880745, -178.16963320423514]"

[inertia]
value = [[3732878130803.5376, -389736125.4591703, 32278436.574731752], [-389736125.4591703, 2038454936142.0298, -10424522169.248665], [32278436.574731752, -10424522169.248665, 4537594623195.371]]
exact = "about the centroid, of unit density: the reference's own, as the harness reads its STEP file; Open CASCADE reads [[3732877144248.24, -389911557.9009429, 32341180.495575145], [-389911557.9009429, 2038455600175.4956, -10424611958.503906], [32341180.495575145, -10424611958.503906, 4537592958330.354]]"
+++

A cast housing: a hollow block whose top is a pocket with a raised rim and a ring of bolt holes,
with a round boss and its bolt circle on one side and bolted feet below, filleted throughout. It
lies as NIST drew it, in millimetres, from x = −340.01 to 340.01, y = −40.00 to 820.00 and z =
−360.00 to 40.16. Its solid is one closed B-rep of 635 faces (314 cylinders, 158 cones, 105 planes,
34 B-spline surfaces and 24 spheres). It fits CTC-04 in an assembly. The file also holds two
construction surfaces beside the solid, which are no part of it.

It is a reference shape, not a description: the solid is the one in `nist-ctc-02.step.gz` (beside
this file), NIST's STEP file `nist_ctc_02_asme1_ap242-e2.stp` byte for byte, gzipped. NIST exported
it from one of the project's CAD systems as AP242 with semantic PMI, which the harness passes over.
A **pass** is the original itself: a solid whose volume, area, centroid and inertia tensor (about
the centroid, of unit density) are the reference's as the harness reads the file.

Its answer is known only to 4e-6, not the usual 1e-6. The file declares an uncertainty of 0.01 and
some of its edges stand 0.0096 off their faces, so two careful readings of it disagree: Open
CASCADE's (by the curves in the faces' parameters) and the harness's (by the edges' curves in space)
part by 6e-7 in volume and 4e-7 in inertia. The tolerance was set at twice the gap when it was
1.9e-6 in inertia, before the harness measured the bands of the file's all-but-cylindrical cones
from where they lie rather than from their far-off apexes, which moved its reading by 2.1e-6. It
stays at 4e-6 so that neither the original nor a kernel that matched the earlier reading is failed
by the file's slack.

The likeness reads `nist-ctc-02.stl.gz`: Open CASCADE's mesh of the STEP file to a linear deflection
of a ten-thousandth of its diagonal (and an angular one of 0.5), closed, its volume within 7.2e-5 of
the solid's.

From [NIST's MBE PMI project](https://www.nist.gov/ctl/smart-connected-systems-division/smart-connected-manufacturing-systems-group/mbe-pmi-0),
whose test parts are in the public domain; NIST asks that their use be acknowledged.
