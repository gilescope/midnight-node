pub mod syntax_kind;
use syntax_kind::SyntaxKind;

impl From<u16> for SyntaxKind {
    #[inline]
    fn from(d: u16) -> SyntaxKind { unreachable!() 


}
}

impl From<SyntaxKind> for u16 {
    #[inline]
    fn from(k: SyntaxKind) -> u16 { unreachable!() 

}
}

impl SyntaxKind {
    #[inline]
    pub fn is_trivia(self) -> bool { unreachable!() 

}
}
