# wow-friendship-crawler

Gioco cooperativo in Rust e Bevy 0.18.1 (`fellowship_wow_crawler`) basato su un'architettura data-driven a pacchetti RON, con sistemi modulari per combattimento, abilità, aure, talenti, dungeon, archetipi nemici, fasi boss, equipaggiamento, loot, Fellowship cooperativa e reload transazionale multi-pack.

## Struttura del repository

- `Cargo.toml` — manifest Rust (`fellowship_wow_crawler`, Bevy 0.18.1, Avian3D, Recast, Benilla).
- `src/` — 179 moduli Rust organizzati per dominio (`character`, `combat`, `content`, `fellowship`, `navigation`, `player`, ecc.).
- `content/packs/` — pacchetti dati RON:
  - `classic_1_12_1.ron`: base Classic 1.12.1 (10 scuole danno, 10 attributi, 3 risorse, 5 creature, 160 effetti, 7 aure, 31 abilità, 27 alberi talenti, 189 talenti, 4 archetipi nemici, dungeon `deadmines`, 3 oggetti, 1 loot table).
  - `ascended_expansion.ron`: esempio di espansione multi-pack con override controllato (`heroic_strike`), nuova classe `chronomancer`, specializzazione `temporal_weaver` e formula `paradox_bolt_scaling`.
- `.github/workflows/build.yml` — workflow CI per controllo formattazione, `cargo check --all-targets`, compilazione release, test unitari, avvio headless (`CI=true`) e upload artifact Linux/Windows.
- `CODEX_PROGRESS.md` e `.github/workflows/benilla-classic-pipeline-revised-v3.md` — documentazione di continuità e roadmap progettuale (Fasi 4–11).
- `GITHUB_UPLOAD.md` — istruzioni esatte su cosa caricare e cosa escludere su una nuova repository GitHub (esclusi `target/` e i file Vite esterni).

## Stato attuale (Fasi 4–11)

- Architettura e sistemi completati fino alla Fase 11 (combattimento, talenti, dungeon, loot, Fellowship, multi-pack/override/reload, pulizia warning e fast-path allocazioni).
- I pacchetti RON contengono il set base rappresentativo per validare tutti i sistemi e i test; nuovi dungeon, abilità, talenti e loot possono essere aggiunti direttamente nei file `.ron`.
- Dopo il push su `main`, eseguire GitHub Actions (`build.yml`) per la verifica completa di formattazione, compilazione, test e smoke test headless su Linux e Windows.

## Formattazione automatica su GitHub Actions

Se un controllo `cargo fmt --all -- --check` fallisce, puoi lanciare manualmente il workflow **Controllo, Compila, Testa ed Esporta Eseguibile** dalla scheda **Actions** con l'opzione `format_rust: true` sul branch `main` o `refactor/src-domain-layout`.
