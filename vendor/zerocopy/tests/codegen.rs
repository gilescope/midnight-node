// Copyright 2026 The Fuchsia Authors
//
// Licensed under a BSD-style license <LICENSE-BSD>, Apache License, Version 2.0
// <LICENSE-APACHE or https://www.apache.org/licenses/LICENSE-2.0>, or the MIT
// license <LICENSE-MIT or https://opensource.org/licenses/MIT>, at your option.
// This file may not be copied, modified, or distributed except according to
// those terms.

#![cfg(__ZEROCOPY_INTERNAL_USE_ONLY_NIGHTLY_FEATURES_IN_TESTS)]

use std::{panic, path::PathBuf, process::Command, thread};

use regex::Regex;

enum Directive {
    Asm,
    Mca,
}

impl Directive {
    fn arg(&self) -> &'static str { unreachable!() 




}

    fn ext(&self) -> &'static str { unreachable!() 




}
}

fn run_codegen_test(bench_name: &str, target_cpu: &str, bless: bool) { unreachable!() 































































}

#[test]
#[cfg_attr(miri, ignore)]
fn codegen() {
    let bless = std::env::var("BLESS").is_ok();
    let handles: Vec<_> = std::fs::read_dir("benches")
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .map(|path| {
            let bench_name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            thread::spawn(move || {
                panic::catch_unwind(panic::AssertUnwindSafe(|| {
                    run_codegen_test(&bench_name, "x86-64", bless);
                }))
            })
        })
        .collect();

    let failed = handles.into_iter().any(|handle| handle.join().unwrap().is_err());

    if failed {
        panic!("One or more codegen tests failed. See thread panics above for details.");
    }
}
