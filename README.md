# WoW Friendship Crawler

Action RPG cooperativo in terza persona, sviluppato in Rust con Bevy. Il progetto combina combattimento ispirato a World of Warcraft Classic, dungeon cooperativi, classi, abilità, talenti e contenuti modulari.

L'obiettivo è realizzare un gioco autonomo, multiplayer-first, giocabile anche in single-player. Non è una ricostruzione del client o del server originale di World of Warcraft.

## Tecnologie

- **Rust** — linguaggio di programmazione.
- **Bevy 0.18.1** — game engine.
- **Avian3D 0.6** — fisica.
- **Bevy Landmass** — navigazione.
- **RON e Serde** — definizione e caricamento dei contenuti.

## Caratteristiche del progetto

Il progetto è organizzato per domini funzionali e comprende già una base tecnica per:

- Movimento e telecamera in terza persona.
- Personaggi, razze, classi e statistiche.
- Combattimento, danni e mitigazione.
- Abilità attive e passive.
- Aure, effetti e risorse.
- Intelligenza artificiale dei nemici.
- Aggro e threat.
- Dungeon e incontri con boss.
- Talenti e configurazioni.
- Equipaggiamento, inventario e loot.
- Summon.
- Fellowship e gestione dei gruppi cooperativi.
- Caricamento di contenuti modulari tramite pack RON.

I sistemi sono in fase di integrazione e sviluppo: la loro presenza nel codice non implica che tutte le funzionalità siano già disponibili in un'esperienza di gioco completa.

## Contenuti

Il progetto utilizza pacchetti di contenuti separati dal runtime.

Attualmente sono presenti:

- `classic_1_12_1.ron` — contenuti di riferimento basati su WoW Classic 1.12.1.
- `ascended_expansion.ron` — contenuti aggiuntivi e sperimentali, utilizzati per verificare l'estensibilità del sistema.

L'architettura è progettata per supportare nuove classi, abilità, effetti, statistiche, nemici, dungeon e contenuti originali senza vincolare il gioco a una singola versione di riferimento.

## Struttura del repository

```text
.
├── .github/
│   └── workflows/
├── content/
│   └── packs/
├── src/
│   ├── camera/
│   ├── character/
│   ├── combat/
│   ├── content/
│   ├── fellowship/
│   ├── interaction/
│   ├── movement/
│   ├── navigation/
│   └── player/
├── Cargo.toml
├── Cargo.lock
└── README.md
```

La struttura effettiva può evolvere durante lo sviluppo.

## Sviluppo

Il progetto è attualmente in sviluppo attivo.

Le priorità sono:

1. Realizzare una prima esperienza di gioco completa e giocabile.
2. Integrare il combattimento con personaggi, nemici e dungeon.
3. Sviluppare il multiplayer cooperativo.
4. Completare classi, abilità, talenti e contenuti.
5. Ampliare progressivamente dungeon, boss e sistemi di gioco.

## Build e verifiche

Il repository include un workflow GitHub Actions per le verifiche automatiche del progetto, tra cui formattazione, compilazione, test e controlli headless sulle piattaforme supportate.

## Licenza

La licenza e le condizioni di distribuzione del progetto saranno definite separatamente.
