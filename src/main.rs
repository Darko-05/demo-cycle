use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "Usage : todo add <texte> | todo list";

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn fail(error: impl std::fmt::Display) -> ExitCode {
    eprintln!("Erreur : {error}");
    ExitCode::from(1)
}

fn storage_path() -> Result<PathBuf, String> {
    let appdata = env::var_os("APPDATA")
        .filter(|value| !value.is_empty())
        .ok_or("variable APPDATA introuvable")?;
    Ok(PathBuf::from(appdata).join("todo").join("todo.txt"))
}

fn add(path: &Path, text: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    // Un fichier édité à la main peut ne pas finir par un saut de ligne.
    let separator = match fs::read(path) {
        Ok(content) if content.last().is_some_and(|&byte| byte != b'\n') => "\n",
        Ok(_) => "",
        Err(error) if error.kind() == io::ErrorKind::NotFound => "",
        Err(error) => return Err(error),
    };
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(format!("{separator}{text}\n").as_bytes())
}

fn list(path: &Path) -> io::Result<Vec<String>> {
    match fs::read_to_string(path) {
        Ok(content) => Ok(content
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_owned)
            .collect()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

fn output(lines: &[String]) -> ExitCode {
    let mut stdout = io::stdout().lock();
    for line in lines {
        if let Err(error) = writeln!(stdout, "{line}") {
            return fail(error);
        }
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let mut args = Vec::new();
    for arg in env::args_os().skip(1) {
        match arg.into_string() {
            Ok(value) => args.push(value),
            Err(_) => return usage(),
        }
    }

    match args.as_slice() {
        [command, text] if command == "add" => {
            if text.trim().is_empty() || text.contains(['\n', '\r']) {
                return usage();
            }
            let path = match storage_path() {
                Ok(path) => path,
                Err(error) => return fail(error),
            };
            if let Err(error) = add(&path, text) {
                return fail(format!("{} : {error}", path.display()));
            }
            output(&[format!("Tâche ajoutée : {text}")])
        }
        [command] if command == "list" => {
            let path = match storage_path() {
                Ok(path) => path,
                Err(error) => return fail(error),
            };
            let tasks = match list(&path) {
                Ok(tasks) => tasks,
                Err(error) => return fail(format!("{} : {error}", path.display())),
            };
            if tasks.is_empty() {
                return output(&["Aucune tâche.".to_owned()]);
            }
            let lines: Vec<String> = tasks
                .iter()
                .enumerate()
                .map(|(index, task)| format!("{}. {task}", index + 1))
                .collect();
            output(&lines)
        }
        _ => usage(),
    }
}
