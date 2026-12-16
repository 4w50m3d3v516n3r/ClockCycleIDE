//! The courses in `courses/`: whole and consistent, and, with the SDK and VICE, still true.
//!
//! `every_lesson_fits_the_sdk` needs what a learner needs, so it runs only on request (`scripts/check.ps1
//! -All`): `CC_VICE`, VICE 3.10's folder if it isn't in the PATH; `CC_SDK`, the SDK's folder `c64-rs`;
//! `CC_LESSONS=id,id`: only these.

use std::path::{Path, PathBuf};

use cc_build::{Host, Job, Place};
use cc_learn::library::Library;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf()
}

fn courses() -> Library {
    Library::open(&root().join("courses"))
}

#[test]
fn the_courses_are_whole() {
    let lib = courses();
    assert!(lib.problems.is_empty(), "{}", lib.problems.join("\n"));
    assert!(!lib.courses.is_empty());
    for (c, e) in lib.lessons() {
        assert!(e.lesson.front.minutes > 0, "{}", e.file);
        assert!(e.file.starts_with(&format!("{}/", c.id)));
    }
}

/// Every lesson in every language (decided 2026-12-16): each translation is the same lesson, with its own words.
#[test]
fn every_lesson_is_translated() {
    for language in cc_learn::Language::TRANSLATIONS {
        let lib = Library::open_in(&root().join("courses"), language);
        assert!(lib.problems.is_empty(), "{}", lib.problems.join("\n"));
        let suffix = format!(".{}.md", language.code());
        let missing: Vec<&str> = lib.lessons().map(|(_, e)| e.file.as_str()).filter(|f| !f.ends_with(&suffix)).collect();
        assert!(missing.is_empty(), "these have no translation into {}: {missing:?}", language.code());
        let english = courses();
        for (c, d) in english.courses.iter().zip(&lib.courses) {
            assert_ne!(c.title, d.title, "{}/course.toml has the English title in [{}]", c.id, language.code());
        }
    }
}

#[test]
#[ignore = "needs the SDK, its compiler and VICE"]
fn every_lesson_fits_the_sdk() {
    let only: Vec<String> = std::env::var("CC_LESSONS").map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
    let place = if cfg!(windows) { Place::Wsl(std::env::var("CC_DISTRO").unwrap_or("Ubuntu-24.04".into())) } else { Place::Native };
    let sdk = std::env::var_os("CC_SDK").map(PathBuf::from).unwrap_or(root().parent().unwrap().join("c64power/c64-rs"));
    let host = Host { place, program: root().join("app/src-tauri/resources/cc-toolhost"), sdk };
    let vice = cc_learn::machine::vice_program(std::env::var_os("CC_VICE").map(PathBuf::from).as_deref()).unwrap();
    let problems = cc_learn::drift::check(&courses(), &only, &host, &vice, &Job::default(), &|line| eprintln!("{line}"));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
