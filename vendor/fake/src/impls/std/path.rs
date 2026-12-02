use crate::locales::{Data, EN};
use crate::{Dummy, Fake, Faker};
use rand::seq::SliceRandom;
use rand::Rng;
use std::path::PathBuf;

static DEFAULT_PATH_FAKER: PathFaker = PathFaker {
    root_dirs: EN::PATH_ROOT_DIRS,
    segments: EN::PATH_SEGMENTS,
    extensions: EN::PATH_EXTENSIONS,
    max_level: 3,
};

impl Dummy<Faker> for PathBuf {
    #[inline]
    fn dummy_with_rng<R: Rng + ?Sized>(_: &Faker, rng: &mut R) -> Self { unreachable!() 

}
}

/// Custom fake path generator given an array of root directories, segments and
/// extension, and max_level to generate a fake path.
///
/// It generates by `root_dirs / max_level * segments . extensions`.
pub struct PathFaker<'a> {
    root_dirs: &'a [&'a str],
    segments: &'a [&'a str],
    extensions: &'a [&'a str],
    max_level: usize,
}

impl<'a> PathFaker<'a> {
    pub fn new(
        root_dirs: &'a [&'a str],
        segments: &'a [&'a str],
        extensions: &'a [&'a str],
        max_level: usize,
    ) -> Self { unreachable!() 






}
}

impl<'a> Dummy<PathFaker<'a>> for PathBuf {
    fn dummy_with_rng<R: Rng + ?Sized>(c: &PathFaker<'a>, rng: &mut R) -> Self { unreachable!() 











}
}
