# État du cycle — commande `todo`

## Repère

- Dépôt nouveau : aucun commit avant ce lot.
- Travail isolé dans le worktree `.claude/worktrees/todo-commande`, branche `todo-commande` (créée orpheline car `main` n'a aucun commit).
- Dépôt distant : `https://github.com/Darko-05/demo-cycle` (privé), remote `origin`, branche par défaut distante `todo-commande` (`main` n'existe pas encore à distance).
- CI : `.github/workflows/ci.yml`, runner `windows-latest`, sur push et pull_request.
- Référence : sans objet.
- Fichier d'état : `etat-cycle.md`.
- Point de reprise : aucun — lot terminé (CI du commit de documentation suivie après push).

## Lot 1 — commande `todo` (`add`, `list`)

Plan approuvé par le propriétaire le 2026-12-26.

### T1 Inventaire — fait

Dépôt nouveau, aucune référence à comparer. Contrat retenu :

- Stockage : `%APPDATA%\todo\todo.txt`, UTF-8, une tâche par ligne (`\n`). Windows uniquement ; `APPDATA` absent ou vide → erreur, code 1.
- `todo add <texte>` : crée dossier et fichier si besoin, ajoute la tâche en fin de fichier (complète par un saut de ligne si le fichier existant n'en finit pas). Refuse texte vide/espaces seuls ou contenant un saut de ligne. Sortie `Tâche ajoutée : <texte>`. Codes 0 / 1 (E/S) / 2 (argument invalide).
- `todo list` : tâches numérotées dans l'ordre d'ajout (`1. <texte>`), ou `Aucune tâche.`. Fichier absent ou vide = liste vide, sans création. Codes 0 / 1 (E/S).
- Autre, arguments manquants ou en trop : `Usage : todo add <texte> | todo list` sur stderr, code 2.
- Consommateurs : l'utilisateur en ligne de commande. Aucune API publique, aucun service.

### T2 Plan — fait

- Périmètre : `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `tests/cli.rs`, `README.md`, `CLAUDE.md`, `etat-cycle.md`, `.gitignore`, `.github/workflows/ci.yml`.
- Écarts voulus : pas d'échéance, priorité, suppression ni case à cocher ; pas de verrouillage entre processus ; pas de repli hors Windows ; pas de commit intermédiaire à T3 (chaque commit demande la validation explicite du propriétaire, un seul commit est fait à T11).
- Tests prévus à T2 : 7 tests d'intégration. Complétés à T8 : 11 tests au total.
- Budget de performance absolu : `add` et `list` ≤ 100 ms en release sur 1 000 tâches.

### T3 Rouge — fait

7 tests écrits avant l'implémentation, 7 échecs attendus (binaire non implémenté, code 1 au lieu de 0 ou 2), aucune erreur de harnais.

### T4 Implémentation — fait

`src/main.rs` seul, sans dépendance. Raccourcis connus : pas de verrouillage entre processus simultanés (écart voulu T2) ; Windows uniquement (`APPDATA`).

### T5 Vert — fait

- `cargo fmt --check` : exit 0.
- `cargo clippy -- -D warnings` : exit 0.
- `cargo test` : 11 passés, 0 échec, 0 ignoré.
- Scénarios manuels (APPDATA temporaire) : liste vide, deux ajouts, liste numérotée, fichier conforme, texte vide (code 2), commande inconnue (code 2), `APPDATA` absent (code 1), fichier sans saut de ligne final, pipe fermé (code 1, pas de panique).
- Audit : `cargo audit` non installé ; aucune dépendance, donc risque nul.

### T6 Performance — fait

Mesure du 2026-12-26, binaire release compilé depuis l'arbre git `ce16c84122010487f38da53cb5041bd0dcf875ec` (SHA-256 du binaire `40ec83da9a0522718be8d3090f7c72715801e4f7ac6d7b79388e6598933113bd`), médiane de 5 mesures PowerShell, `APPDATA` sur un dossier temporaire contenant 1 000 tâches :

| Commande | Médiane | Budget |
|---|---|---|
| `todo list` | 41,1 ms | ≤ 100 ms |
| `todo add` | 24,7 ms | ≤ 100 ms |

Lancement du processus seul (commande d'usage sans travail) : ~22 ms. Budget tenu, aucune optimisation nécessaire. Les premières mesures via bash MSYS (135 à 222 ms) étaient gonflées par le surcoût de `date` et du lancement MSYS ; elles ne mesuraient pas la commande.

### T7 Parité — sans objet

Surface nouvelle, aucune version de référence.

### T8 Revue — fait

- `/ponytail:ponytail-review` : test manquant pour `APPDATA` absent, ligne écrite en deux appels système (risque d'entrelacement entre deux `add`) → corrigés.
- Sous-agent neuf en lecture seule :
  - ajout collé si le fichier ne finit pas par un saut de ligne → corrigé (`src/main.rs`, test ajouté) ;
  - `println!` paniquait (code 101) sur pipe fermé → écriture via `writeln!` sur stdout verrouillé, code 1 ;
  - message d'erreur sans chemin → chemin ajouté ;
  - tests manquants (arguments en trop, fichier vide, fichier non UTF-8, `add` sans `APPDATA`) → ajoutés ;
  - CI sur `ubuntu-latest` alors que la cible est Windows → `windows-latest` ;
  - doc périmée et absence de mention `rust-anything` → corrigées ici.
- Zéro must-fix.

### T9 Suite — fait

Sur l'arbre `ce16c84122010487f38da53cb5041bd0dcf875ec` (tout indexé) :

- `cargo fmt --check` : exit 0.
- `cargo clippy -- -D warnings` : exit 0.
- `cargo test` : tests unitaires 0 passés ; tests d'intégration **11 passés, 0 échec, 0 ignoré** ; doc-tests 0.

### T10 Documentation — fait

`README.md`, `CLAUDE.md` et ce fichier à jour. Seule la documentation diffère de l'arbre testé.

### T11 Publication — fait

- Commit `53e083755e06108869c6326b22344b3ccda2bff6` (« Ajoute la commande todo (ajout et liste des tâches) ») sur `todo-commande`, poussé sur `origin/todo-commande` (sans mention de Claude ni `Co-Authored-By`).
- CI run `51952832487` : succès sur ce SHA (job `test` sous Windows : fmt, clippy, tests).
- Commit de documentation suivant : met à jour ce fichier et passe `actions/checkout` de v4 à v7 (supprime l'annotation Node 20 déprécié) ; sa CI est suivie après push.
- Aucun push sur `main` (branche inexistante à distance), aucune fusion effectuée.

### rust-anything

`analyze` : non applicable — nouveau projet Rust, aucune migration depuis un autre langage.
