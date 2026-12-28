#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Punkt
{
    pub id: i64, // numer wierzcholka
    pub x: i64,
    pub y: i64,
}

#[derive(Debug)]
pub struct Wielokat
{
    pub punkty: Vec<Punkt>,
}



