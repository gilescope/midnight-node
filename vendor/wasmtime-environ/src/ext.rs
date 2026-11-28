use target_lexicon::{Architecture, Triple};

/// Extension methods for `target_lexicon::Triple`.
pub trait TripleExt {
    /// Helper for returning whether this target is for pulley, wasmtime's
    /// interpreter.
    fn is_pulley(&self) -> bool;

    /// Returns the target triple for pulley to run on this host.
    fn pulley_host() -> Self;
}

impl TripleExt for Triple {
    fn is_pulley(&self) -> bool {
        match self.architecture {
            Architecture::Pulley32 | Architecture::Pulley32be => true,
            Architecture::Pulley64 | Architecture::Pulley64be => true,
            _ => false,
        }
    }

    fn pulley_host() -> Self { unreachable!() 
















}
}
