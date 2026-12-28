use crate::typy::*;

pub fn znajdz_start_stop(wielokat: &Wielokat) -> (u64, u64)
{
    let mut start:usize = 0;
    let mut stop:usize = 0;

    for i in 1..wielokat.punkty.len()
    {
        if wielokat.punkty[i].x < wielokat.punkty[start].x
        {
            start = i;
        }

        if wielokat.punkty[i].x > wielokat.punkty[stop].x
        {
            stop = i;
        }
    }
    (wielokat.punkty[start].id, wielokat.punkty[stop].id)
}