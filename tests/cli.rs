use std::fs;
use std::process::{Command, Output};

const USAGE: &str = "Usage : todo add <texte> | todo list";

struct AppData(std::path::PathBuf);

impl AppData {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("todo-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn dir(&self) -> std::path::PathBuf {
        self.0.join("todo")
    }

    fn file(&self) -> std::path::PathBuf {
        self.dir().join("todo.txt")
    }
}

impl Drop for AppData {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn todo(appdata: &AppData, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_todo"))
        .args(args)
        .env("APPDATA", &appdata.0)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn stdout(output: &Output) -> String {
    text(&output.stdout)
}

fn stderr(output: &Output) -> String {
    text(&output.stderr)
}

#[test]
fn add_creates_file_and_stores_task() {
    let appdata = AppData::new("add-creates");
    let out = todo(&appdata, &["add", "acheter du pain"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "Tâche ajoutée : acheter du pain\n");
    assert_eq!(
        fs::read_to_string(appdata.file()).unwrap(),
        "acheter du pain\n"
    );
}

#[test]
fn add_twice_keeps_tasks_in_order() {
    let appdata = AppData::new("add-twice");
    let first = todo(&appdata, &["add", "première tâche"]);
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(stdout(&first), "Tâche ajoutée : première tâche\n");
    let second = todo(&appdata, &["add", "ranger le bureau"]);
    assert_eq!(second.status.code(), Some(0));
    assert_eq!(stdout(&second), "Tâche ajoutée : ranger le bureau\n");
    assert_eq!(
        fs::read_to_string(appdata.file()).unwrap(),
        "première tâche\nranger le bureau\n"
    );
}

#[test]
fn list_prints_numbered_tasks_in_order() {
    let appdata = AppData::new("list-numbered");
    todo(&appdata, &["add", "acheter du pain"]);
    todo(&appdata, &["add", "ranger le bureau"]);
    let out = todo(&appdata, &["list"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "1. acheter du pain\n2. ranger le bureau\n");
}

#[test]
fn list_without_file_prints_empty_message() {
    let appdata = AppData::new("list-empty");
    let out = todo(&appdata, &["list"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "Aucune tâche.\n");
    assert!(!appdata.dir().exists());
    assert!(!appdata.file().exists());
}

#[test]
fn add_rejects_empty_text() {
    let appdata = AppData::new("add-empty");
    for args in [&["add"][..], &["add", ""], &["add", "   "]] {
        let out = todo(&appdata, args);
        assert_eq!(out.status.code(), Some(2), "arguments : {args:?}");
        assert!(stderr(&out).contains(USAGE), "arguments : {args:?}");
        assert_eq!(stdout(&out), "", "arguments : {args:?}");
        assert!(!appdata.dir().exists(), "arguments : {args:?}");
    }
}

#[test]
fn add_rejects_line_breaks() {
    let appdata = AppData::new("add-newline");
    for args in [&["add", "a\nb"][..], &["add", "a\rb"]] {
        let out = todo(&appdata, args);
        assert_eq!(out.status.code(), Some(2), "arguments : {args:?}");
        assert!(stderr(&out).contains(USAGE), "arguments : {args:?}");
        assert!(!appdata.dir().exists(), "arguments : {args:?}");
    }
}

#[test]
fn add_after_file_without_trailing_newline_keeps_tasks_separate() {
    let appdata = AppData::new("add-no-newline");
    fs::create_dir_all(appdata.dir()).unwrap();
    fs::write(appdata.file(), "tâche 1").unwrap();
    let out = todo(&appdata, &["add", "tâche 2"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "Tâche ajoutée : tâche 2\n");
    assert_eq!(
        fs::read_to_string(appdata.file()).unwrap(),
        "tâche 1\ntâche 2\n"
    );
    let listed = todo(&appdata, &["list"]);
    assert_eq!(stdout(&listed), "1. tâche 1\n2. tâche 2\n");
}

#[test]
fn list_empty_file_prints_empty_message() {
    let appdata = AppData::new("list-empty-file");
    fs::create_dir_all(appdata.dir()).unwrap();
    fs::write(appdata.file(), "").unwrap();
    let out = todo(&appdata, &["list"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "Aucune tâche.\n");
}

#[test]
fn list_invalid_utf8_file_exits_with_error() {
    let appdata = AppData::new("list-invalid-utf8");
    fs::create_dir_all(appdata.dir()).unwrap();
    fs::write(appdata.file(), [0xFF, 0xFE, b'\n']).unwrap();
    let out = todo(&appdata, &["list"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout(&out), "");
    assert!(stderr(&out).contains("Erreur"));
}

#[test]
fn missing_appdata_exits_with_error() {
    for args in [&["list"][..], &["add", "tâche"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_todo"))
            .args(args)
            .env_remove("APPDATA")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "arguments : {args:?}");
        assert_eq!(stdout(&out), "", "arguments : {args:?}");
        assert!(stderr(&out).contains("APPDATA"), "arguments : {args:?}");
    }
}

#[test]
fn invalid_arguments_print_usage() {
    let appdata = AppData::new("invalid-arguments");
    for args in [&[][..], &["frobnicate"], &["add", "a", "b"], &["list", "x"]] {
        let out = todo(&appdata, args);
        assert_eq!(out.status.code(), Some(2), "arguments : {args:?}");
        assert!(stderr(&out).contains(USAGE), "arguments : {args:?}");
        assert_eq!(stdout(&out), "", "arguments : {args:?}");
    }
}
