pub trait ProtocolEncode<'en, Context = ()> {
    fn encode(&self, buf: &mut Vec<u8>) -> Result<(), crate::Error>
    where
        Self: ProtocolEncode<'en, ()>,
    { unreachable!() 

}

    fn encode_with(&self, buf: &mut Vec<u8>, context: Context) -> Result<(), crate::Error>;
}

impl<'en, C> ProtocolEncode<'en, C> for &'_ [u8] {
    fn encode_with(&self, buf: &mut Vec<u8>, _context: C) -> Result<(), crate::Error> { unreachable!() 


}
}
