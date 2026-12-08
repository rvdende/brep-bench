//! The block from the origin to (10, 6, 4) united with a copy whose faces each stand 10⁻⁸ to 10⁻⁵
//! off its own: from (−10⁻⁷, 2·10⁻⁷, −10⁻⁵) to (10 + 10⁻⁶, 6 − 10⁻⁸, 4 + 5·10⁻⁸).
use springrep::boolean::union;
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::tangent::between;

pub fn build() -> Result<Brep, String> {
    let a = between([0., 0., 0.], [10., 6., 4.], "a")?;
    let b = between([-1e-7, 2e-7, -1e-5], [10. + 1e-6, 6. - 1e-8, 4. + 5e-8], "b")?;
    union(&a, &b).map_err(e)
}
