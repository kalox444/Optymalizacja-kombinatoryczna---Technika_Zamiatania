use crate::typy::*; // crate korzen projektum-> src/main.rs, * -> wszystko co jest jako pub
use std::io;

pub fn wczytywanie_danych_z_terminala() -> Wielokat
{
    println!("podaj pierw ilosc pkt, a nastepnie wspolrzedne 'X Y' ");

    let mut liczba_punktow = String::new();

    io::stdin().read_line(&mut liczba_punktow).expect("Nie udało się odczytasc ilosc punktow");


    //let pierwsza_linia:u64 = liczba_punktow.trim().parse().expect("Nie udało się zmienic ilosc punktow na liczbe ze stringa");


    let mut pierwsza_linia = liczba_punktow.split_whitespace();

    let pierwsza = pierwsza_linia.next().expect("Nic nie wpisano");

    if pierwsza_linia.next().is_some()
    {
        panic!("Miala byc tylko 1 liczba ");
    }


    // if pierwsza_linia.len() != 1
    // {
    //     panic!("W pierwszej linia powinna być 1 liczba mowiaca ile pkt bedzie");
    // }
    //let czysta_liczba_punktow:u64 = pierwsza_linia[0].parse().expect("Blad podczas parsowania 1 liczby z pliku na unsigned int");


    let czysta_liczba_punktow:u64 = pierwsza.parse().expect("Blad podaczas parsowania ilosc punktow");

    if czysta_liczba_punktow < 3
    {
        panic!("Figura musi posiadac minimum 3 punkty 'X Y' ");
    }



    let mut punkty:Vec<Punkt> = Vec::new();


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

        let text_y = match dwie_wspoprzedne.next()
        {
            Some(t) => t,
            None => panic!("Brakuje y podczas wczytywania"),
        };

        if dwie_wspoprzedne.next().is_some()
        {
            panic!("W linii miały być tylko  'X Y' a jest wiecej liczb");
        }


        let x:i64 = match text_x.parse::<i64>()
        {
            Ok(liczba) => liczba,
            Err(_) => panic!("Blad podczas parsowania punktu X"),
        };



        let y:i64 = match text_y.parse::<i64>()
        {
            Ok(liczba) => liczba,
            Err(_) => panic!("Blad podczas parsowania punktu y"),
        };

        if x < 0 || y < 0
        {
            panic!("Wspolrzdne nie moga miec ujemnych pkt");
        }



       punkty.push(Punkt{id, x, y});


    }
    Wielokat{punkty}
}