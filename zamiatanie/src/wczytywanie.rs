use crate::typy::*; // crate korzen projektum-> src/main.rs, * -> wszystko co jest jako pub
use std::io;


pub fn wczytywanie_danych_z_terminala() -> Wielokat
{
    println!("podaj pierw ilosc pkt, a nastepnie wspolrzedne 'X Y' ");

    let mut liczba_punktow = String::new();

    io::stdin().read_line(&mut liczba_punktow).expect("Nie udało się odczytasc ilosc punktow");

    let mut czysta_liczba_punktow = liczba_punktow.split_whitespace();


}