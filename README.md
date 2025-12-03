# rust-harfbuzz

[![Build Status](https://github.com/servo/rust-harfbuzz/actions/workflows/main.yml/badge.svg)](https://github.com/servo/rust-harfbuzz/actions)

[Documentation](https://docs.rs/harfbuzz-sys)

Bindings to the HarfBuzz text shaping engine.

## Vendored HarfBuzz Sources

This repository contains a vendored copy of the `harfbuzz` sources as a Git
submodule. If building with the `bundled` feature, be sure to initialize
submodules:

```
git clone --recursive https://github.com/servo/rust-harfbuzz.git
```

Or, after a clone:

```
git submodule update --init
```

## FreeType Support

The `freetype` feature is enabled by default. If your system does not have
FreeType or FreeType development packages, which is typically the case for
Windows, you can either disable default features or use the `bundled-freetype`
feature to compile FreeType from source along with HarfBuzz.

### Using Bundled FreeType

The `bundled-freetype` feature compiles both HarfBuzz and FreeType from source,
which is useful for cross-compilation or when system libraries are not available:

```toml
[dependencies]
harfbuzz = { version = "0.x", features = ["bundled-freetype"] }
```

Or with `harfbuzz-sys` directly:

```toml
[dependencies]
harfbuzz-sys = { version = "0.x", features = ["bundled-freetype"] }
```

This feature:
- Builds HarfBuzz from the vendored sources with FreeType integration enabled
- Builds FreeType from the vendored `freetype-sys` sources (FreeType 2.13.2)
- Enables `hb_ft_font_create_referenced()` and other FreeType-related HarfBuzz APIs
- Requires a C/C++ compiler
