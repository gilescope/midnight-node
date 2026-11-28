use std::ffi::{OsStr, OsString};
use std::io::Result;
use std::path::Path;
use std::process::Command as StdCommand;
use std::process::{Child, ExitStatus, Output, Stdio};

/// Like [`std::process::Command`] but args are iterable in old versions of Rust.
pub struct Command {
    inner: StdCommand,
    cached_args: Vec<OsString>,
}

impl Command {
    pub fn new<S: AsRef<OsStr>>(program: S) -> Command { unreachable!() 




}

    pub fn arg<S: AsRef<OsStr>>(&mut self, arg: S) -> &mut Command { unreachable!() 



}

    pub fn args<I, S>(&mut self, args: I) -> &mut Command
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    { unreachable!() 





}

    pub fn env<K, V>(&mut self, key: K, val: V) -> &mut Command
    where
        K: AsRef<OsStr>,
        V: AsRef<OsStr>,
    { unreachable!() 


}

    pub fn envs<I, K, V>(&mut self, vars: I) -> &mut Command
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<OsStr>,
        V: AsRef<OsStr>,
    { unreachable!() 


}

    pub fn env_remove<K: AsRef<OsStr>>(&mut self, key: K) -> &mut Command { unreachable!() 


}

    pub fn env_clear(&mut self) -> &mut Command { unreachable!() 


}

    pub fn current_dir<P: AsRef<Path>>(&mut self, dir: P) -> &mut Command { unreachable!() 


}

    pub fn stdin<T: Into<Stdio>>(&mut self, cfg: T) -> &mut Command { unreachable!() 


}

    pub fn stdout<T: Into<Stdio>>(&mut self, cfg: T) -> &mut Command { unreachable!() 


}

    pub fn stderr<T: Into<Stdio>>(&mut self, cfg: T) -> &mut Command { unreachable!() 


}

    pub fn spawn(&mut self) -> Result<Child> { unreachable!() 

}

    pub fn output(&mut self) -> Result<Output> { unreachable!() 

}

    pub fn status(&mut self) -> Result<ExitStatus> { unreachable!() 

}

    pub fn get_args(&self) -> CommandArgs<'_> { unreachable!() 






}
}

pub struct CommandArgs<'cmd> {
    inner: std::iter::Map<
        std::slice::Iter<'cmd, OsString>,
        &'cmd dyn for<'r> Fn(&'r OsString) -> &'r OsStr,
    >, // omg
}

impl<'cmd> Iterator for CommandArgs<'cmd> {
    type Item = &'cmd OsStr;

    fn next(&mut self) -> Option<&'cmd OsStr> { unreachable!() 

}
}

impl std::fmt::Debug for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { unreachable!() 

}
}
