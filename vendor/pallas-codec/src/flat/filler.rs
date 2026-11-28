pub enum Filler {
    FillerStart(Box<Filler>),
    FillerEnd,
}

impl Filler {
    pub fn length(&self) -> usize { unreachable!() 




}
}
