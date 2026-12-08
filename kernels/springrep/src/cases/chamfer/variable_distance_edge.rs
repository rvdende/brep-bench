//! A cube of side 10 from the origin, the edge where its faces x = 10 and y = 10 meet chamfered by
//! a distance growing from 1 to 3 along it on the face x = 10 and by 2 on the face y = 10.
use springrep::blend::{EdgeName, chamfer_variable};
use springrep::math::Vec3;
use springrep::pick::{edges_named, faces_named};
use springrep::primitive::block;
use springrep::topo::Brep;

use crate::shared::{at, e};

pub fn build() -> Result<Brep, String> {
    let cube = block(&at([0., 0., 0.]), Vec3::new(10., 10., 10.), "cube").map_err(e)?;
    let edge = EdgeName { a: "cube.u_max", b: "cube.v_max", exact: true };
    let [edge] = edges_named(&cube, &edge).map_err(e)?[..] else {
        return Err("the two sides meet in more than one edge".into());
    };
    let x10 = faces_named(&cube, "cube.u_max")
        .into_iter()
        .next()
        .ok_or("no face named cube.u_max")?;
    // from the bottom: 1 to 3 on the face x = 10, 2 throughout on the face y = 10
    chamfer_variable(&cube, edge, Vec3::new(10., 10., 0.), x10, [1., 3.], [2., 2.], "bevel")
        .map_err(e)
}
