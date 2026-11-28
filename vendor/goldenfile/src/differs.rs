//! Functions for comparing files.

use std::fs;
use std::io;
use std::io::{BufReader, Read};
use std::path::Path;

use similar_asserts;

/// A function that displays a diff and panics if two files to not match.
pub type Differ = Box<dyn Fn(&Path, &Path)>;

/// Compare unicode text files. Print a colored diff and panic on failure.
pub fn text_diff(old: &Path, new: &Path) { unreachable!() 






}

/// Panic if binary files differ with some basic information about where they
/// differ.
pub fn binary_diff(old: &Path, new: &Path) { unreachable!() 
















}

fn open_file(path: &Path) -> fs::File { unreachable!() 

}

fn file_byte_iter(path: &Path) -> impl Iterator<Item = u8> + '_ {
    BufReader::new(open_file(path))
        .bytes()
        .map(move |b| check_io(b, "reading file", path))
}

fn file_len(path: &Path) -> u64 { unreachable!() 

}

fn check_io<T>(x: Result<T, io::Error>, message: &str, path: &Path) -> T { unreachable!() 

}
