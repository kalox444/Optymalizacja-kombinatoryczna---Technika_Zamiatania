use crate::typy::*;
pub fn iloczyn_wektorowy(a: Punkt, b: Punkt, c: Punkt) -> i128
{


    let ax = a.x as i128;
    let ay = a.y as i128;
    let bx = b.x as i128;
    let by = b.y as i128;
    let cx = c.x as i128;
    let cy = c.y as i128;

    let w = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);

    w
}