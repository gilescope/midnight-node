#[cfg(skeptic)]
fn main() { unreachable!() 


}

#[cfg(rustver)]
fn main() { unreachable!() 






}

#[cfg(not(any(skeptic, rustver)))]
fn main() {}
