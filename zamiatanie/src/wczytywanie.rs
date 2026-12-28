use crate::typy::*; // crate korzen projektum-> src/main.rs, * -> wszystko co jest jako pub
use std::io;
use std::io::Read;

pub fn wczytywanie_danych_z_terminala() -> Wielokat
{
    println!("podaj pierw ilosc pkt, a nastepnie wspolrzedne 'X Y' ");

    let mut liczba_punktow = String::new();

    io::stdin().read_line(&mut liczba_punktow).expect("Nie udało się odczytasc ilosc punktow");


    let mut czysta_liczba_punktow:u64 = liczba_punktow.trim().parse().expect("Nie udało się zmienic ilosc punktow na liczbe ze stringa");

    if czysta_liczba_punktow < 3
    {
        panic!("blad nie podano ilosc punktow");
    }

    let mut punkty = Vec::new();


    for id in 0..czysta_liczba_punktow
    {
        let mut wczytana_linia_z_wspolrzednymi = String::new();

        io::stdin().read_line(&mut wczytana_linia_z_wspolrzednymi).expect("Nie udalo sie wcztaj lini z punktami X Y");

        let mut dwie_wspoprzedne = wczytana_linia_z_wspolrzednymi.split_whitespace();

        let text_x = match dwie_wspoprzedne.next()
        {
            Some(t) => t,
            None => panic!("Brakuje X podczas wczytywania"),
        };

        let x:u64 = match text_x.parse::<u64>()
        {
            Ok(liczba) => liczba,
            Err(_) => panic!("Blad podczas parsowania punktu X"),
        };

        let text_y = match dwie_wspoprzedne.next()
        {
            Some(t) => t,
            None => panic!("Brakuje y podczas wczytywania"),
        };

        let y:u64 = match text_y.parse::<u64>()
        {
            Ok(liczba) => liczba,
            Err(_) => panic!("Blad podczas parsowania punktu y"),
        };

        punkty.push(Punkt {
            id: id as u64,
            x,
            y,
        });


    }
    Wielokat{punkty}
}