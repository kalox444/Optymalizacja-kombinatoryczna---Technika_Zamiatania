use crate::typy::*;

pub fn znajdz_start_stop(wielokat: &Wielokat) -> (usize, usize)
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
    (start, stop)
}