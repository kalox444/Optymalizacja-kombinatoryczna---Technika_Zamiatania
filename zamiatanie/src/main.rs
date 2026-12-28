mod typy;
mod wczytywanie;
mod start_stop;
mod podzial;
mod scalanie;
mod triangulacja;
mod iloczyn;

fn main()
{
    let wielokat = wczytywanie::wczytywanie_danych_z_terminala();
    let (start, stop) = start_stop::znajdz_start_stop(&wielokat);
    let (gora, dol) = podzial::podzial_gora_dol(&wielokat, start, stop);
    let lista = scalanie::jedna_finalna_lista(&wielokat, start, stop, &gora, &dol);
    let przekatne = triangulacja::triangulacja(&wielokat, &lista);

    println!("Liczba przekatnych: {}", przekatne.len());
    for p in &przekatne {
        println!("({},{})({},{})", p.a.x, p.a.y, p.b.x, p.b.y);
    }
}