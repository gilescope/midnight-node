#[derive(Copy, Clone, Debug, Default)]
pub(crate) struct Palette {
    description: anstyle::Style,
    var: anstyle::Style,
    expected: anstyle::Style,
}

impl Palette {
    pub(crate) fn new(alternate: bool) -> Self { unreachable!() 









}

    pub(crate) fn plain() -> Self { unreachable!() 





}

    pub(crate) fn description<D: std::fmt::Display>(self, display: D) -> Styled<D> { unreachable!() 

}

    pub(crate) fn var<D: std::fmt::Display>(self, display: D) -> Styled<D> { unreachable!() 

}

    pub(crate) fn expected<D: std::fmt::Display>(self, display: D) -> Styled<D> { unreachable!() 

}
}

#[derive(Debug)]
pub(crate) struct Styled<D> {
    display: D,
    style: anstyle::Style,
}

impl<D: std::fmt::Display> Styled<D> {
    pub(crate) fn new(display: D, style: anstyle::Style) -> Self { unreachable!() 

}
}

impl<D: std::fmt::Display> std::fmt::Display for Styled<D> {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unreachable!() 








}
}
