//! A version of owned string built on top of rowan's `GreenNode`. This is used
//! when displaying text of a given node.

use std::cmp::Ordering;
use std::fmt;
use std::ops;

pub struct TokenText(pub(crate) rowan::GreenToken);

impl TokenText {
    pub fn as_str(&self) -> &str {
        self.0.text()
    }
}

impl ops::Deref for TokenText {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}
impl AsRef<str> for TokenText {
    fn as_ref(&self) -> &str { unreachable!() 

}
}

impl From<TokenText> for String {
    fn from(token_text: TokenText) -> Self { unreachable!() 

}
}

impl PartialEq<&'_ str> for TokenText {
    fn eq(&self, other: &&str) -> bool { unreachable!() 

}
}
impl PartialEq<TokenText> for &'_ str {
    fn eq(&self, other: &TokenText) -> bool { unreachable!() 

}
}
impl PartialEq<String> for TokenText {
    fn eq(&self, other: &String) -> bool { unreachable!() 

}
}
impl PartialEq<TokenText> for String {
    fn eq(&self, other: &TokenText) -> bool { unreachable!() 

}
}
impl PartialEq for TokenText {
    fn eq(&self, other: &TokenText) -> bool { unreachable!() 

}
}
impl Eq for TokenText {}
impl Ord for TokenText {
    fn cmp(&self, other: &Self) -> Ordering { unreachable!() 

}
}
impl PartialOrd for TokenText {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { unreachable!() 

}
}
impl fmt::Display for TokenText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}
impl fmt::Debug for TokenText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}
