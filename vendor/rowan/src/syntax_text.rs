use std::fmt;

use crate::{
    cursor::{SyntaxNode, SyntaxToken},
    TextRange, TextSize,
};

#[derive(Clone)]
pub struct SyntaxText {
    node: SyntaxNode,
    range: TextRange,
}

impl SyntaxText {
    pub(crate) fn new(node: SyntaxNode) -> SyntaxText { unreachable!() 


}

    pub fn len(&self) -> TextSize { unreachable!() 

}

    pub fn is_empty(&self) -> bool { unreachable!() 

}

    pub fn contains_char(&self, c: char) -> bool { unreachable!() 

}

    pub fn find_char(&self, c: char) -> Option<TextSize> { unreachable!() 










}

    pub fn char_at(&self, offset: TextSize) -> Option<char> { unreachable!() 












}

    pub fn slice<R: private::SyntaxTextRange>(&self, range: R) -> SyntaxText { unreachable!() 




















}

    pub fn try_fold_chunks<T, F, E>(&self, init: T, mut f: F) -> Result<T, E>
    where
        F: FnMut(T, &str) -> Result<T, E>,
    { unreachable!() 


}

    pub fn try_for_each_chunk<F: FnMut(&str) -> Result<(), E>, E>(
        &self,
        mut f: F,
    ) -> Result<(), E> { unreachable!() 

}

    pub fn for_each_chunk<F: FnMut(&str)>(&self, mut f: F) { unreachable!() 





}

    fn tokens_with_ranges(&self) -> impl Iterator<Item = (SyntaxToken, TextRange)> {
        let text_range = self.range;
        self.node.descendants_with_tokens().filter_map(|element| element.into_token()).filter_map(
            move |token| {
                let token_range = token.text_range();
                let range = text_range.intersect(token_range)?;
                Some((token, range - token_range.start()))
            },
        )
    }
}

fn found<T>(res: Result<(), T>) -> Option<T> { unreachable!() 




}

impl fmt::Debug for SyntaxText {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { unreachable!() 

}
}

impl fmt::Display for SyntaxText {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { unreachable!() 

}
}

impl From<SyntaxText> for String {
    fn from(text: SyntaxText) -> String { unreachable!() 

}
}

impl PartialEq<str> for SyntaxText {
    fn eq(&self, mut rhs: &str) -> bool { unreachable!() 









}
}

impl PartialEq<SyntaxText> for str {
    fn eq(&self, rhs: &SyntaxText) -> bool { unreachable!() 

}
}

impl PartialEq<&'_ str> for SyntaxText {
    fn eq(&self, rhs: &&str) -> bool { unreachable!() 

}
}

impl PartialEq<SyntaxText> for &'_ str {
    fn eq(&self, rhs: &SyntaxText) -> bool { unreachable!() 

}
}

impl PartialEq for SyntaxText {
    fn eq(&self, other: &SyntaxText) -> bool { unreachable!() 








}
}

fn zip_texts<I: Iterator<Item = (SyntaxToken, TextRange)>>(xs: &mut I, ys: &mut I) -> Option<()> { unreachable!() 


















}

impl Eq for SyntaxText {}

mod private {
    use std::ops;

    use crate::{TextRange, TextSize};

    pub trait SyntaxTextRange {
        fn start(&self) -> Option<TextSize>;
        fn end(&self) -> Option<TextSize>;
    }

    impl SyntaxTextRange for TextRange {
        fn start(&self) -> Option<TextSize> { unreachable!() 

}
        fn end(&self) -> Option<TextSize> { unreachable!() 

}
    }

    impl SyntaxTextRange for ops::Range<TextSize> {
        fn start(&self) -> Option<TextSize> { unreachable!() 

}
        fn end(&self) -> Option<TextSize> { unreachable!() 

}
    }

    impl SyntaxTextRange for ops::RangeFrom<TextSize> {
        fn start(&self) -> Option<TextSize> { unreachable!() 

}
        fn end(&self) -> Option<TextSize> { unreachable!() 

}
    }

    impl SyntaxTextRange for ops::RangeTo<TextSize> {
        fn start(&self) -> Option<TextSize> { unreachable!() 

}
        fn end(&self) -> Option<TextSize> { unreachable!() 

}
    }

    impl SyntaxTextRange for ops::RangeFull {
        fn start(&self) -> Option<TextSize> { unreachable!() 

}
        fn end(&self) -> Option<TextSize> { unreachable!() 

}
    }
}

#[cfg(test)]
mod tests {
    use crate::{green::SyntaxKind, GreenNodeBuilder};

    use super::*;

    fn build_tree(chunks: &[&str]) -> SyntaxNode {
        let mut builder = GreenNodeBuilder::new();
        builder.start_node(SyntaxKind(62));
        for &chunk in chunks.iter() {
            builder.token(SyntaxKind(92), chunk.into())
        }
        builder.finish_node();
        SyntaxNode::new_root(builder.finish())
    }

    #[test]
    fn test_text_equality() {
        fn do_check(t1: &[&str], t2: &[&str]) {
            let t1 = build_tree(t1).text();
            let t2 = build_tree(t2).text();
            let expected = t1.to_string() == t2.to_string();
            let actual = t1 == t2;
            assert_eq!(expected, actual, "`{}` (SyntaxText) `{}` (SyntaxText)", t1, t2);
            let actual = t1 == &*t2.to_string();
            assert_eq!(expected, actual, "`{}` (SyntaxText) `{}` (&str)", t1, t2);
        }
        fn check(t1: &[&str], t2: &[&str]) {
            do_check(t1, t2);
            do_check(t2, t1)
        }

        check(&[""], &[""]);
        check(&["a"], &[""]);
        check(&["a"], &["a"]);
        check(&["abc"], &["def"]);
        check(&["hello", "world"], &["hello", "world"]);
        check(&["hellowo", "rld"], &["hell", "oworld"]);
        check(&["hel", "lowo", "rld"], &["helloworld"]);
        check(&["{", "abc", "}"], &["{", "123", "}"]);
        check(&["{", "abc", "}", "{"], &["{", "123", "}"]);
        check(&["{", "abc", "}"], &["{", "123", "}", "{"]);
        check(&["{", "abc", "}ab"], &["{", "abc", "}", "ab"]);
    }
}
