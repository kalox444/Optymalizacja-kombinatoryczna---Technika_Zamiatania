#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Punkt
{
    pub id: u64, // numer wierzcholka
    pub x: i64,
    pub y: i64,
}

#[derive(Debug)]
pub struct Wielokat
{
    pub punkty: Vec<Punkt>,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Etykieta
{
    Start,
    Stop,
    Gora,
    Dol,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wierzcholek
{
    pub id: u64,
    pub etykieta: Etykieta,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Przekatna
{
    pub a: Punkt,
    pub b: Punkt,
}




