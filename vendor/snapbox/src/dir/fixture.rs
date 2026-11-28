/// Collection of files
pub trait DirFixture: std::fmt::Debug {
    /// Initialize a test fixture directory `root`
    fn write_to_path(&self, root: &std::path::Path) -> Result<(), crate::assert::Error>;
}

#[cfg(feature = "dir")] // for documentation purposes only
impl DirFixture for std::path::Path {
    fn write_to_path(&self, root: &std::path::Path) -> Result<(), crate::assert::Error> {
        super::copy_template(self, root)
    }
}

#[cfg(feature = "dir")] // for documentation purposes only
impl DirFixture for &'_ std::path::Path {
    fn write_to_path(&self, root: &std::path::Path) -> Result<(), crate::assert::Error> { unreachable!() 

}
}

#[cfg(feature = "dir")] // for documentation purposes only
impl DirFixture for &'_ std::path::PathBuf {
    fn write_to_path(&self, root: &std::path::Path) -> Result<(), crate::assert::Error> { unreachable!() 

}
}

#[cfg(feature = "dir")] // for documentation purposes only
impl DirFixture for std::path::PathBuf {
    fn write_to_path(&self, root: &std::path::Path) -> Result<(), crate::assert::Error> { unreachable!() 

}
}

#[cfg(feature = "dir")] // for documentation purposes only
impl DirFixture for str {
    fn write_to_path(&self, root: &std::path::Path) -> Result<(), crate::assert::Error> { unreachable!() 

}
}

#[cfg(feature = "dir")] // for documentation purposes only
impl DirFixture for &'_ str {
    fn write_to_path(&self, root: &std::path::Path) -> Result<(), crate::assert::Error> { unreachable!() 

}
}

#[cfg(feature = "dir")] // for documentation purposes only
impl DirFixture for &'_ String {
    fn write_to_path(&self, root: &std::path::Path) -> Result<(), crate::assert::Error> { unreachable!() 

}
}

#[cfg(feature = "dir")] // for documentation purposes only
impl DirFixture for String {
    fn write_to_path(&self, root: &std::path::Path) -> Result<(), crate::assert::Error> { unreachable!() 

}
}

impl<P, S> DirFixture for &[(P, S)]
where
    P: AsRef<std::path::Path>,
    P: std::fmt::Debug,
    S: AsRef<[u8]>,
    S: std::fmt::Debug,
{
    fn write_to_path(&self, root: &std::path::Path) -> Result<(), crate::assert::Error> { unreachable!() 





























}
}

impl<const N: usize, P, S> DirFixture for [(P, S); N]
where
    P: AsRef<std::path::Path>,
    P: std::fmt::Debug,
    S: AsRef<[u8]>,
    S: std::fmt::Debug,
{
    fn write_to_path(&self, root: &std::path::Path) -> Result<(), crate::assert::Error> { unreachable!() 


}
}
