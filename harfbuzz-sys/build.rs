// Copyright 2023 The Servo Project Developers. See the COPYRIGHT
// file at the top-level directory of this distribution.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use std::env;
use std::path::PathBuf;

fn build_harfbuzz() {
    let target = env::var("TARGET").unwrap();
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    let mut cfg = cc::Build::new();
    cfg.cpp(true)
        .flag_if_supported("-std=c++11") // for unix
        .warnings(false)
        .file(manifest_dir.join("harfbuzz/src/harfbuzz.cc"));

    if !target.contains("windows") {
        cfg.define("HAVE_PTHREAD", "1");
    }

    if target.contains("apple") && cfg!(feature = "coretext") {
        cfg.define("HAVE_CORETEXT", "1");
    }

    if target.contains("windows") && cfg!(feature = "directwrite") {
        cfg.define("HAVE_DIRECTWRITE", "1");
    }

    if target.contains("windows-gnu") {
        cfg.flag("-Wa,-mbig-obj");
    }

    // Enable FreeType integration when the freetype feature is enabled
    // This allows hb_ft_font_create_referenced() to work with bundled builds
    if cfg!(feature = "freetype") {
        cfg.define("HAVE_FREETYPE", "1");

        // Get FreeType headers from freetype-sys via the Cargo links mechanism.
        // freetype-sys has `links = "freetype"` and emits `cargo:include=` in its build.rs,
        // which Cargo exposes to us as DEP_FREETYPE_INCLUDE.
        if let Ok(freetype_include) = env::var("DEP_FREETYPE_INCLUDE") {
            cfg.include(&freetype_include);
        }
    }

    cfg.compile("embedded_harfbuzz");

    println!(
        "cargo:include={}",
        manifest_dir.join("harfbuzz").join("src").display()
    );
}

fn main() {
    if cfg!(feature = "bundled") {
        build_harfbuzz();
    } else {
        // Use the pre-installed harfbuzz.
        pkg_config::probe_library("harfbuzz").unwrap();
    }
}
