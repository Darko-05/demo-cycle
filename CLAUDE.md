# todo

Commande Rust `todo add <texte>` / `todo list`. Les tâches sont stockées dans `%APPDATA%\todo\todo.txt` (UTF-8, une par ligne).

## Commandes

- Format : `cargo fmt --check`
- Lint : `cargo clippy -- -D warnings`
- Tests : `cargo test`
- Build de production (mesures) : `cargo build --release`
- Audit : `cargo audit` non installé ; aucune dépendance, donc risque nul

## Services requis

Aucun (pas de base, pas de Redis).

## CI

`.github/workflows/ci.yml` : fmt, clippy, tests. Aucun dépôt distant configuré : la CI n'a jamais tourné.

## Documents

- `README.md` : usage et contrat.
- `etat-cycle.md` : état du cycle de développement.
