# Istruzioni per caricare il progetto su GitHub

Questa guida spiega esattamente **cosa caricare e cosa escludere** quando si esporta il progetto da AI Studio e lo si pubblica su una nuova repository GitHub (pensata sia per l'utente sia per una revisione con ChatGPT/Codex).

## 1. Nome e struttura della repository

- **Nome consigliato:** `wow-friendship-crawler` (in alternativa `fellowship-wow-crawler`, nome del crate in `Cargo.toml`).
- **Branch principale:** `main`.
- **Root della repository:** il contenuto interno della cartella `wow-friendship-crawler/` deve andare **direttamente nella root** della repository GitHub (non annidato dentro una sottocartella `wow-friendship-crawler/`), così `.github/workflows/build.yml` e `Cargo.toml` vengono rilevati automaticamente da GitHub Actions.

## 2. File e cartelle DA CARICARE (nella root della repo GitHub)

Caricare **solo** questi elementi presi da `wow-friendship-crawler/`:

- `.github/`
  - `.github/workflows/build.yml` (workflow CI già aggiornato per `main` e `refactor/src-domain-layout`)
  - `.github/workflows/benilla-classic-pipeline-revised-v3.md` (roadmap aggiornata al 19/12/2026)
  - `.github/workflows/refactoring_final_update.md`
- `.gitignore` (già pronto: ignora `/target/`, `cargo-check.log`, file IDE e OS)
- `AGENTS.md`
- `CODEX_PROGRESS.md` (registro di avanzamento aggiornato alle Fasi 4–11)
- `Cargo.toml`
- `GITHUB_UPLOAD.md` (questo file, opzionale ma utile per continuità)
- `README.md`
- `content/` (`content/packs/classic_1_12_1.ron` e `content/packs/ascended_expansion.ron`)
- `src/` (tutti i 179 file Rust)

## 3. File e cartelle DA ESCLUDERE (NON caricare su GitHub)

- **`wow-friendship-crawler/target/`** (~60 MB di cache di compilazione temporanea Rust).
- **`wow-friendship-crawler/cargo-check.log`** (se presente).
- **Tutti i file del wrapper esterno AI Studio/Vite** fuori da `wow-friendship-crawler/`, in particolare:
  - `node_modules/`
  - `package.json`
  - `bun.lock`
  - `vite.config.ts`
  - `tsconfig.json`
  - `index.html`
  - `metadata.json`
  - `.env.example`
  - `.gitignore` esterno della root di AI Studio (usare solo `wow-friendship-crawler/.gitignore`)
  - `src/` esterno della root di AI Studio (NON confonderlo con `wow-friendship-crawler/src/`!)
- File temporanei di sistema/editor (`.DS_Store`, `Thumbs.db`, `.vscode/`, `.idea/`).

## 4. Verifica su GitHub Actions dopo il caricamento

1. Dopo il push su `main`, GitHub Actions avvia automaticamente `.github/workflows/build.yml`.
2. Se fallisce **solo** `cargo fmt --all -- --check`: andare nella scheda **Actions**, selezionare **Controllo, Compila, Testa ed Esporta Eseguibile** → **Run workflow** → impostare **`format_rust: true`** sul branch **`main`**.
3. Attendere l'esito completo di:
   - `cargo check --all-targets`
   - `cargo build --release` (Linux e Windows)
   - `cargo test --release` (Linux e Windows)
   - `CI=true cargo run --release` (smoke test headless)
4. Nota sullo stato attuale: il codice delle **Fasi 4–11** è completo, ma i file `.ron` contengono il set base rappresentativo (31 abilità, 27 alberi / 189 talenti, 1 dungeon `deadmines`, 3 oggetti, 1 loot table), non l'intero catalogo storico di WoW Classic 1.12.1. Vedi `CODEX_PROGRESS.md` (Sezione 9) e `.github/workflows/benilla-classic-pipeline-revised-v3.md` (Sezione 12) per il dettaglio completo e per ciò che va ancora verificato sulla CI.
