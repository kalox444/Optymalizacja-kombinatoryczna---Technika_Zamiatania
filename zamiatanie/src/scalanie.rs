use crate::typy::*;


pub fn jedna_finalna_lista(wielokat: &Wielokat, start: u64, stop: u64, gora: &Vec<u64>, dol: &Vec<u64>) -> Vec<Wierzcholek>
{
    let mut lista: Vec<Wierzcholek> = Vec::new();


    lista.push(Wierzcholek { id: start, etykieta: Etykieta::Start });

    let mut pozycja_gora_indeks: u64 = 0;
    let mut pozycja_dol_indeks: u64 = 0;

    while pozycja_gora_indeks < gora.len() as u64 && pozycja_dol_indeks < dol.len() as u64 // dopoki mam pkt
    {
        let id_gora = gora[pozycja_gora_indeks as usize];
        let id_dol = dol[pozycja_dol_indeks as usize];

        let x_gora = wielokat.punkty[id_gora as usize].x;
        let x_dol = wielokat.punkty[id_dol as usize].x;

        if x_gora < x_dol
        {
            lista.push(Wierzcholek { id: id_gora, etykieta: Etykieta::Gora });
            pozycja_gora_indeks += 1;
        } else {
            lista.push(Wierzcholek { id: id_dol, etykieta: Etykieta::Dol });
            pozycja_dol_indeks += 1;
        }
    }


    while pozycja_gora_indeks < gora.len() as u64 // jak cos zostalo u gory
        {
            lista.push(Wierzcholek { id: gora[pozycja_gora_indeks as usize], etykieta: Etykieta::Gora });
            pozycja_gora_indeks += 1;
        }


        while pozycja_dol_indeks < dol.len() as u64 // jak cos zostalo na dole
        {
            lista.push(Wierzcholek { id: dol[pozycja_dol_indeks as usize], etykieta: Etykieta::Dol });
            pozycja_dol_indeks += 1;
        }


        lista.push(Wierzcholek { id: stop, etykieta: Etykieta::Stop });

        for i in 1..lista.len()
        {
            let poprzedni_x = wielokat.punkty[lista[i - 1].id as usize].x;
            let obecny_x = wielokat.punkty[lista[i].id as usize].x;

            if obecny_x <= poprzedni_x {
                panic!("welokąt nie jest ściśle x monotoniczny");
            }
        }


    lista
}











