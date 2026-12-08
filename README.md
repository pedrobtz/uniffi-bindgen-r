# uniffi-bindgen-r

R bindings for Rust crates that use [UniFFI](https://mozilla.github.io/uniffi-rs/),
run by the [zuffi](https://github.com/pedrobtz/zuffi) R package. R needs no
compiler and no C wrapper: zuffi calls the crate's scaffolding functions
through libffi, and reads and writes UniFFI's wire format in its own C
runtime.

This release targets **UniFFI 0.33** (contract version 33), and its version
says so: `0.1.0+v0.33.0`. Build the crate with `uniffi = "0.33"`; zuffi refuses
a library or bindings built for any other contract version.

## Install

```sh
cargo install --locked --git https://github.com/pedrobtz/uniffi-bindgen-r
```

It builds on rustc 1.88 or later.

## Use

Build the crate as a `cdylib`, then generate the bindings from the library:

```sh
cargo build --release
uniffi-bindgen-r target/release/libmycrate.so      # writes target/release/mycrate.R
```

The file is named after the crate and written beside the library, where
zuffi looks for it:

```r
m <- zuffi::uniffi_load("target/release/libmycrate.so")
m$add(1L, 2L)
```

A crate whose interface is a `.udl` file needs one more thing: run the
command where `cargo metadata` sees the crate (in its package or workspace),
since the file is read from the crate's sources, not from the library.

`--out-dir DIR` writes it elsewhere (then pass `bindings =` to
`uniffi_load()`), and `--crate NAME` picks one crate of a library that holds
several.

## What it writes

One R file per crate, evaluated by `uniffi_load()`:

- `ffi_cdef()` declarations of the scaffolding functions it binds, as
  UniFFI's C header declares them;
- the contract version and every checksum, which zuffi compares with the
  library's before anything is called, so a library and bindings from
  different builds refuse to load;
- a description of each record, enum, error, custom type and object;
- one R function per function and constructor (`<Object>_<constructor>`),
  and each object's methods, reached with `obj$method()`.

No byte of the wire format is handled in R: the file only describes, and
zuffi's runtime lowers and lifts every value (zuffi's design, D10).

## What it leaves out

What zuffi 0.1.0 cannot carry is left out with a comment in the file, and a
line on stderr, saying why; everything else is bound:

- async functions and methods;
- callback interfaces and trait objects;
- timestamps and durations, sets, boxed (recursive) and external types,
  maps whose keys are not strings, `&mut [u8]`;
- methods and constructors of records and enums, and the trait methods
  (`Debug`, `Display`, `Eq`, `Hash`, `Ord`) of objects;
- errors that are objects rather than enums.

Arguments with default values are bound without the default.

## How it works

It reads the metadata a built library embeds, through UniFFI's
`BindgenLoader`, and runs it through UniFFI's general bindings IR pipeline
(`uniffi_bindgen::pipeline::general`), which resolves the FFI symbol names,
checksums and C signatures. The pipeline is marked unstable, which costs
little here: each release pins one UniFFI version exactly, and a new UniFFI
version is a deliberate step that changes zuffi's runtime anyway.

## Development

```sh
cargo test                                   # unit and snapshot tests
UPDATE_SNAPSHOTS=1 cargo test --test snapshots   # after a deliberate change
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The snapshot tests build the crates under `tests/fixtures` with cargo and
compare the generated R with `tests/snapshots/`. `zuffi-fixture` is zuffi's
own fixture crate (`tools/uniffi-fixture` there): its snapshot is the file
zuffi checks in and tests against the crate, and `zuffi-udl` is zuffi's UDL
fixture (`tools/uniffi-udl-fixture`), the same for a crate defined by a `.udl`
file. Copy both again when zuffi changes them. `unsupported` covers what is
left out. Both lockfiles are resolved for rustc 1.88:

```sh
CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo +1.88.0 generate-lockfile
```

## Licence

MPL-2.0, as UniFFI, so that its code and templates can be adapted.
