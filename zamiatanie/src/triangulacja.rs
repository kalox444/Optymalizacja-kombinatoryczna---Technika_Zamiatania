use crate::iloczyn::iloczyn_wektorowy;
use crate::typy::*;

pub fn triangulacja(wielokat: &Wielokat, lista: &Vec<Wierzcholek>) -> Vec<Przekatna>
{
    let mut stos: Vec<Wierzcholek> = Vec::new(); // nie zamkniete wierzcholki z lewej strony
    let mut przekatne: Vec<Przekatna> = Vec::new(); // lista do wypisania

    // dwa pierwsze wierzcholki na stos
    stos.push(lista[0]);
    stos.push(lista[1]);


    for numer_indeksu  in 2..(lista.len() - 1) // od 3 pkt do przedostatniego
    {
        let obecnie_wziety_pkt: Wierzcholek = lista[numer_indeksu];

        let ostatni_pkt_w_stosie: Wierzcholek = stos[stos.len() - 1];


        if obecnie_wziety_pkt.etykieta != ostatni_pkt_w_stosie.etykieta // przeciwna sciana
        {
            for i in 1..stos.len()
            {
                przekatne.push(Przekatna
                {
                    a: wielokat.punkty[obecnie_wziety_pkt.id as usize],
                    b: wielokat.punkty[stos[i].id as usize],
                });

                stos.clear();
                stos.push(ostatni_pkt_w_stosie);
                stos.push(obecnie_wziety_pkt);
            }
        }

        else // gora-gora / dol-dol
        {
            while stos.len() >= 2 // dopoki na stosie sa przynajmniej 2 pkt
            {
                let a = stos[stos.len() - 2]; // przedostatni
                let b = stos[stos.len() - 1]; // ostatni
                let c = obecnie_wziety_pkt;   // nowy

                let w = iloczyn_wektorowy(wielokat.punkty[a.id as usize], wielokat.punkty[b.id as usize], wielokat.punkty[c.id as usize],
                );

                let czy_mozna_ciac = match c.etykieta
                {
                    Etykieta::Gora => w < 0,
                    Etykieta::Dol => w > 0,
                    _ => false,
                };

                if czy_mozna_ciac
                {
                    przekatne.push(Przekatna
                    {
                        a: wielokat.punkty[a.id as usize],
                        b: wielokat.punkty[c.id as usize],
                    }); // zapisujemy przekatna A-C
                    stos.pop(); // wyrzucamy B ze stosu
                }
                else // jak czy mozna ciac false przerywamy
                {
                    break;
                }
            }

            stos.push(obecnie_wziety_pkt); // po petli C na koniec stosu
        }
    }



    // oblsuga stop - laczenie go ze wszytskimi na stosie orpocz 2 skrajnych
    let stop = lista[lista.len() - 1]; // bierzemy stop
        for i in 1..(stos.len() - 1) // od 2 pkt do przed ostatniego - bo .. to prawy przedzial nie domkniety jest
        {
            przekatne.push(Przekatna
            {
                a: wielokat.punkty[stop.id as usize],
                b: wielokat.punkty[stos[i].id as usize],
            });
        }

        przekatne
    }



