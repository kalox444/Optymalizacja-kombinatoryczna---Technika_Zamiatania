#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Punkt
{
    pub id: u64, // numer wierzcholka
    pub x: u64,
    pub y: u64,
}

#[derive(Debug)]
pub struct Wielokat
{
    pub punkty: Vec<Punkt>,
}



