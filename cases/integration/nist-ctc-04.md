+++
title = "NIST CTC-04"
tags = ["integration", "part", "reference", "machined", "fillet"]
reference = "nist-ctc-04.step.gz"
reference_mesh = "nist-ctc-04.stl.gz"
origin = "NIST MBE PMI Validation and Conformance Testing Project, Complex Test Case 4: nist_ctc_04_asme1_ap242-e1.stp of https://www.nist.gov/system/files/documents/noindex/2024/06/19/NIST-PMI-STEP-Files.zip, SHA-256 20b43b54ce25d4ed…; public domain (17 U.S.C. 105)"

[volume]
value = 17519780.190471098
exact = "no closed form: the reference's own, as the harness reads its STEP file; Open CASCADE reads 17519780.214921817"

[area]
value = 1022497.095912331
exact = "the reference's own, as the harness reads its STEP file; Open CASCADE reads 1022497.0962686253"

[centroid]
value = [-0.007980370803552272, 360.945856525839, -7.876744041833799]
exact = "the reference's own, as the harness reads its STEP file; Open CASCADE reads [-0.00798057737049717, 360.94585598347453, -7.876744125113312]"

[inertia]
value = [[777120253096.8367, -248372608.96506298, 2237756.2625968335], [-248372608.96506298, 246034922982.1183, 403660279.70858574], [2237756.262596834, 403660279.70858574, 1002087085998.0361]]
exact = "about the centroid, of unit density: the reference's own, as the harness reads its STEP file; Open CASCADE reads [[777120252552.3018, -248372280.84023157, 2237728.24052617], [-248372280.84023157, 246034923283.04898, 403660106.0092087], [2237728.24052617, 403660106.0092087, 1002087085657.5303]]"
+++

A machined plate: a flanged plate ringed by bolt holes, its top cut into filleted pockets and
islands, with a raised block of drilled holes. It lies as NIST drew it, in millimetres, from x =
−250 to 250, y = 0 to 780 and z = −100.64 to 30. Its solid is one closed B-rep of 483 faces (228
cylinders, 116 cones, 88 planes, 29 tori and 22 spheres). It fits CTC-02 in an assembly. The file
also holds a construction surface beside the solid, which is no part of it.

It is a reference shape, not a description: the solid is the one in `nist-ctc-04.step.gz` (beside
this file), NIST's STEP file `nist_ctc_04_asme1_ap242-e1.stp` byte for byte, gzipped. NIST exported
it from one of the project's CAD systems as AP242 with semantic PMI, which the harness passes over.
A **pass** is the original itself: a solid whose volume, area, centroid and inertia tensor (about
the centroid, of unit density) are the reference's as the harness reads the file.

The likeness reads `nist-ctc-04.stl.gz`: Open CASCADE's mesh of the STEP file to a linear deflection
of a ten-thousandth of its diagonal (and an angular one of 0.5), closed, its volume within 1.3e-4 of
the solid's.

From [NIST's MBE PMI project](https://www.nist.gov/ctl/smart-connected-systems-division/smart-connected-manufacturing-systems-group/mbe-pmi-0),
whose test parts are in the public domain; NIST asks that their use be acknowledged.
