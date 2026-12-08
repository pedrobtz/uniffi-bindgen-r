/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

//! Snapshot tests: the R generated for the crates under tests/fixtures,
//! built with cargo, against tests/snapshots/<crate>.R. The bindings carry no
//! path or platform detail, so every OS must produce the same bytes.
//!
//! After a deliberate change, write the snapshots again with
//! `UPDATE_SNAPSHOTS=1 cargo test --test snapshots` and read the diff.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use camino::Utf8PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Build the fixture crates once per test binary; the path of each library.
fn fixture_library(crate_name: &str) -> Utf8PathBuf {
    static BUILT: OnceLock<()> = OnceLock::new();
    let fixtures = root().join("tests").join("fixtures");
    BUILT.get_or_init(|| {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let status = Command::new(cargo)
            .args(["build", "--release", "--locked", "--manifest-path"])
            .arg(fixtures.join("Cargo.toml"))
            .status()
            .expect("running cargo to build the fixture crates");
        assert!(status.success(), "building the fixture crates failed");
    });
    let file = if cfg!(windows) {
        format!("{crate_name}.dll")
    } else if cfg!(target_os = "macos") {
        format!("lib{crate_name}.dylib")
    } else {
        format!("lib{crate_name}.so")
    };
    let path = fixtures.join("target").join("release").join(file);
    Utf8PathBuf::from_path_buf(path).expect("a UTF-8 path")
}

fn snapshot_path(crate_name: &str) -> PathBuf {
    root()
        .join("tests")
        .join("snapshots")
        .join(format!("{crate_name}.R"))
}

/// The snapshot's text, with line endings as git may have checked them out.
fn read_snapshot(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
        .replace("\r\n", "\n")
}

fn check_snapshot(crate_name: &str) -> uniffi_bindgen_r::Bindings {
    let library = fixture_library(crate_name);
    let mut all = uniffi_bindgen_r::generate(&library, Some(crate_name)).unwrap();
    assert_eq!(all.len(), 1, "one crate when filtered");
    let b = all.remove(0);
    assert_eq!(b.crate_name, crate_name);
    assert_eq!(b.file_name, format!("{crate_name}.R"));
    let path = snapshot_path(crate_name);
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(&path, &b.source).unwrap();
    }
    let want = read_snapshot(&path);
    if b.source != want {
        let line = b
            .source
            .lines()
            .zip(want.lines())
            .position(|(a, b)| a != b)
            .map(|i| i + 1);
        panic!(
            "the R generated for {crate_name} differs from {} (first at line {line:?}); \
             UPDATE_SNAPSHOTS=1 writes it again",
            path.display()
        );
    }
    b
}

#[test]
fn zuffi_fixture_bindings_match_the_snapshot() {
    let b = check_snapshot("zuffi_uniffi_fixture");
    // zuffi's fixture covers only what zuffi carries: nothing is left out
    assert_eq!(b.skipped, Vec::<String>::new());
}

#[test]
fn unsupported_items_are_left_out_with_their_reason() {
    let b = check_snapshot("r_unsupported_fixture");
    let want = [
        "record `Event`: field `at`: timestamps and durations are not supported",
        "enum `Tagged`: variant `One` has a field called `variant`, which names the variant in R",
        "enum `Tree`: variant `Node`, field `left`: boxed (recursive) types are not supported",
        "object `Area`: trait objects are not supported",
        "callback interface `Logger`: callback interfaces are not supported",
        "function `event_name`: argument `e`: `Event` is not bound: field `at`: timestamps and durations are not supported",
        "function `fill`: argument `buf`: `&mut [u8]` is not supported",
        "function `how_long`: argument `d`: timestamps and durations are not supported",
        "function `int_keys`: argument `m`: maps whose keys are not strings are not supported",
        "function `later`: async functions are not supported",
        "function `log_with`: argument `logger`: callback interfaces are not supported",
        "function `square`: its result: `Area` is not bound: trait objects are not supported",
        "function `when`: its result: timestamps and durations are not supported",
        "method `Thing$n_later`: async functions are not supported",
        "the trait methods of `Thing`: Debug, Display, Eq, Hash and Ord are not supported",
    ];
    assert_eq!(b.skipped, want);
    // each skipped item is named in the file, and nothing it needs is declared
    for s in &want {
        assert!(b.source.contains(&format!("# Not bound: {s}.")), "{s}");
    }
    for sym in [
        "func_later",
        "func_when",
        "func_fill",
        "method_thing_n_later",
        "clone_area",
    ] {
        assert!(
            !b.source.contains(&format!("_fn_{sym}(")),
            "{sym} is declared"
        );
    }
}

#[test]
fn every_crate_in_the_library_without_a_filter() {
    let library = fixture_library("zuffi_uniffi_fixture");
    let all = uniffi_bindgen_r::generate(&library, None).unwrap();
    let names: Vec<&str> = all.iter().map(|b| b.crate_name.as_str()).collect();
    assert_eq!(names, ["zuffi_uniffi_fixture"]);
}

#[test]
fn an_unknown_crate_is_an_error() {
    let library = fixture_library("zuffi_uniffi_fixture");
    let e = uniffi_bindgen_r::generate(&library, Some("nope")).unwrap_err();
    assert!(
        e.to_string()
            .contains("no UniFFI metadata for crate `nope`"),
        "{e}"
    );
}

fn run_cli(args: &[&std::ffi::OsStr]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_uniffi-bindgen-r"))
        .args(args)
        .output()
        .expect("running uniffi-bindgen-r")
}

#[test]
fn the_command_writes_the_snapshot_beside_the_library_or_in_out_dir() {
    let library = fixture_library("zuffi_uniffi_fixture");
    let out = std::env::temp_dir().join(format!("uniffi-bindgen-r-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let o = run_cli(&[
        "--out-dir".as_ref(),
        out.as_os_str(),
        library.as_std_path().as_os_str(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let written = out.join("zuffi_uniffi_fixture.R");
    assert_eq!(
        String::from_utf8_lossy(&o.stdout).trim(),
        Utf8PathBuf::from_path_buf(written.clone())
            .unwrap()
            .as_str()
    );
    assert_eq!(
        std::fs::read_to_string(&written).unwrap(),
        read_snapshot(&snapshot_path("zuffi_uniffi_fixture"))
    );
    std::fs::remove_dir_all(&out).unwrap();

    // without --out-dir: beside the library, where zuffi's uniffi_load() looks
    let o = run_cli(&[library.as_std_path().as_os_str()]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let beside = library.parent().unwrap().join("zuffi_uniffi_fixture.R");
    assert_eq!(
        std::fs::read_to_string(&beside).unwrap(),
        read_snapshot(&snapshot_path("zuffi_uniffi_fixture"))
    );
}

#[test]
fn the_command_reports_what_it_leaves_out_on_stderr() {
    let library = fixture_library("r_unsupported_fixture");
    let out = std::env::temp_dir().join(format!("uniffi-bindgen-r-skip-{}", std::process::id()));
    let o = run_cli(&[
        "-o".as_ref(),
        out.as_os_str(),
        library.as_std_path().as_os_str(),
    ]);
    assert!(o.status.success());
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains(
        "uniffi-bindgen-r: r_unsupported_fixture: not bound: function `later`: async functions are not supported"
    ), "{err}");
    std::fs::remove_dir_all(&out).unwrap();
}

#[test]
fn the_command_refuses_bad_arguments() {
    for (args, msg) in [
        (vec![], "give the library to read"),
        (vec!["a", "b"], "give one library"),
        (vec!["--bogus", "a"], "unknown option --bogus"),
        (vec!["--out-dir"], "--out-dir needs a directory"),
        (vec!["no/such/library.so"], "no/such/library.so"),
    ] {
        let args: Vec<&std::ffi::OsStr> = args.iter().map(|a| a.as_ref()).collect();
        let o = run_cli(&args);
        assert!(!o.status.success(), "{args:?}");
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(err.contains(msg), "{args:?}: {err}");
    }
    let o = run_cli(&["--version".as_ref()]);
    assert!(o.status.success());
    assert_eq!(
        String::from_utf8_lossy(&o.stdout).trim(),
        format!("uniffi-bindgen-r {}", uniffi_bindgen_r::VERSION)
    );
    assert!(uniffi_bindgen_r::VERSION.ends_with("+v0.33.0"));
}

#[test]
fn a_udl_crate_run_from_its_workspace_matches_the_snapshot() {
    // A UDL crate's interface is read from its .udl file, which the generator
    // finds through `cargo metadata`: it runs where cargo sees the crate, as
    // zuffi's tools/uniffi-bindgen.sh runs it.
    let library = fixture_library("zuffi_uniffi_udl");
    let out = std::env::temp_dir().join(format!("uniffi-bindgen-r-udl-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let o = Command::new(env!("CARGO_BIN_EXE_uniffi-bindgen-r"))
        .current_dir(root().join("tests").join("fixtures"))
        .arg("--out-dir")
        .arg(&out)
        .arg(library.as_std_path())
        .output()
        .expect("running uniffi-bindgen-r");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(String::from_utf8_lossy(&o.stderr), "", "nothing left out");
    let path = snapshot_path("zuffi_uniffi_udl");
    let got = std::fs::read_to_string(out.join("zuffi_uniffi_udl.R")).unwrap();
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(&path, &got).unwrap();
    }
    assert!(
        got == read_snapshot(&path),
        "the R generated for zuffi_uniffi_udl differs from {}; UPDATE_SNAPSHOTS=1 writes it again",
        path.display()
    );
    std::fs::remove_dir_all(&out).unwrap();
}

#[test]
fn a_udl_crate_outside_cargo_s_view_is_an_error() {
    // run from the generator's own workspace, cargo does not see the fixture
    // crate, so its .udl file cannot be found: an error, never partial bindings
    let library = fixture_library("zuffi_uniffi_udl");
    let e = uniffi_bindgen_r::generate(&library, Some("zuffi_uniffi_udl")).unwrap_err();
    assert!(
        format!("{e:#}").contains("UDL file \"zuffi_uniffi_udl\" not found"),
        "{e:#}"
    );
}
