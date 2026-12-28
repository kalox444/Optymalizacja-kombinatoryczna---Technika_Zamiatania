// nadawanie etykiety start, stop, gora, dol
use crate::typy::*;


pub fn podzial_gora_dol(wielokat: &Wielokat, start: u64, stop:u64) -> ( Vec<u64>, Vec<u64> )
{
    let ilosc_punktow = wielokat.punkty.len() as u64;

    if start >= ilosc_punktow || stop >= ilosc_punktow || start == stop // 10 pkt to od 0...9
    {
        panic!("problem ze start/stop w pliku podzial");
    }

    let mut gora:Vec<u64> = Vec::new();
    let mut dol:Vec<u64> = Vec::new();


    // idac do przoadu czyli od start ++++ idziemy az to stop -> to sciana typu DOL

    let mut pierwsza_liczba_po_start = start + 1;

    if pierwsza_liczba_po_start == ilosc_punktow // gdy np start to 9 przy  10 pkt, skaczemy
    {
        pierwsza_liczba_po_start = 0;
    }

    while pierwsza_liczba_po_start != stop
    {
        dol.push(wielokat.punkty[pierwsza_liczba_po_start as usize].id); // bo rust w [] przyjmuje tylko usize

        pierwsza_liczba_po_start += 1;
        if pierwsza_liczba_po_start == ilosc_punktow
        {
            pierwsza_liczba_po_start = 0;
        }
    }




    // idac do tylu czyli od stop ---- idziemy az to start -> to sciana typu GORA

    let mut pierwsza_liczba_za_stop = stop + 1;

    if pierwsza_liczba_za_stop == ilosc_punktow
    {
        pierwsza_liczba_za_stop = 0;
    }

    while pierwsza_liczba_za_stop != start
    {
        gora.push(wielokat.punkty[pierwsza_liczba_za_stop as usize].id); // bo rust w [] przyjmuje tylko usize
        pierwsza_liczba_za_stop = pierwsza_liczba_za_stop + 1;
        if pierwsza_liczba_za_stop == ilosc_punktow
        {
            pierwsza_liczba_za_stop = 0;
        }
    }


    if gora.contains(&start) || gora.contains(&stop)
    {
        panic!("start lub stop trafił do gora");
    }

    if dol.contains(&start) || dol.contains(&stop)
    {
        panic!("start lub stop trafił do dol");
    }



    gora.reverse();
    (gora, dol)
}

