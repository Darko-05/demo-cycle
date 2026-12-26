# todo

Petite commande en ligne de commande pour ajouter et lister des tâches.

## Prérequis

Rust stable (cargo, rustfmt, clippy). Aucune dépendance externe.

## Build

```sh
cargo build --release
```

Le binaire est produit dans `target/release/todo.exe` (Windows).

## Usage

```sh
todo add "<texte>"   # ajoute une tâche
todo list            # liste les tâches, numérotées dans l'ordre d'ajout
```

Exemples :

```text
$ todo add "acheter du pain"
Tâche ajoutée : acheter du pain
$ todo add "ranger le bureau"
Tâche ajoutée : ranger le bureau
$ todo list
1. acheter du pain
2. ranger le bureau
```

Liste vide : `Aucune tâche.` (code 0, aucun fichier créé).

## Stockage

`%APPDATA%\todo\todo.txt`, encodé UTF-8, une tâche par ligne (`\n`). Le dossier et le fichier sont créés au premier ajout. Windows uniquement : si `APPDATA` est absent, la commande échoue avec le code 1.

## Codes de sortie

| Code | Signification |
|---|---|
| 0 | Succès |
| 1 | Erreur d'entrée/sortie ou `APPDATA` absent |
| 2 | Argument invalide, commande inconnue ; l'usage est affiché sur stderr |

Texte refusé par `add` (code 2, rien n'est écrit) : vide ou uniquement des espaces, ou contenant un saut de ligne. Arguments en trop (`todo add a b`, `todo list x`) : code 2.

Un fichier existant qui ne finit pas par un saut de ligne (édition manuelle) est complété avant l'ajout pour ne pas coller deux tâches.

## Développement

```sh
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```
