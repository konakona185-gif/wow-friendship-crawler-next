# Registro di avanzamento Codex

## 1. Stato operativo corrente

**Ultimo aggiornamento: 2026-12-19**

- Progetto: `WoW-Friendship-Crawler` (nuova repository consigliata: `wow-friendship-crawler`, branch `main`).
- Stato complessivo: **Fasi 4–10 implementate e verificate con `cargo check --all-targets` (pre-riavvio ambiente); Fase 11 completata lato codice e in attesa di verifica su GitHub Actions CI (`build.yml`).**
- Contenuti RON: set base rappresentativo `classic_1_12_1.ron` (31 abilità, 27 alberi / 189 talenti, 1 dungeon `deadmines`, 3 oggetti, 1 loot table) + `ascended_expansion.ron`, rigenerati e validati staticamente in Python il 2026-12-19.
- Nota: non è ancora presente l'intero catalogo storico di WoW Classic 1.12.1 (spellbook, nodi talenti, dungeon e loot completi andranno espansi nei `.ron` dopo la prima CI verde).
- Dettaglio completo file-per-file Fasi 4–11: vedi **Sezione 9** in fondo a questo file.
- Riferimento storico precedente (Fase 3.5): branch `refactor/src-domain-layout`, SHA `1a3c5f4d24fd25d599596b1d16a7fc4006d0106b`, GitHub Actions Run #544 verde su Linux e Windows (dettagli storici conservati di seguito).

### Ultimo stato della verifica CI

La verifica tecnica finale è stata completata con la Run #544.

- Branch: `refactor/src-domain-layout`.
- SHA verificato: `1a3c5f4d24fd25d599596b1d16a7fc4006d0106b`.
- Run ID: `42587661206`.
- URL: https://github.com/konakona185-gif/wow-friendship-crawler/actions/runs/42587661206
- Evento: `workflow_dispatch`.
- Esito: `success`.

Controllo preliminare Rust:
- `cargo fmt --all -- --check`: superato.
- Installazione delle dipendenze Linux: superata.
- `cargo check --all-targets`: superato.
- Riepilogo del controllo preliminare: superato.

Compilazione e test Linux:
- Compilazione Linux: superata.
- Test unitari Linux: superati.
- Test headless Linux: superati.
- Artifact `gioco-linux`: caricato correttamente.

Compilazione e test Windows:
- Compilazione Windows: superata.
- Test unitari Windows: superati.
- Test headless Windows: superati.
- Artifact `gioco-windows`: caricato correttamente.

La verifica degli artifact ha confermato la presenza di entrambi:
- `gioco-linux`;
- `gioco-windows`.

La Run #544 costituisce la verifica tecnica completa della struttura riorganizzata sullo SHA indicato. Non viene attribuito a questa run un numero di test eseguiti diverso da quello effettivamente riportato nei log; il riferimento storico della baseline resta la Run #522 con 660 test per piattaforma.

### Errori di compilazione corretti prima della verifica finale

Durante la verifica sono emersi due errori di visibilità relativi alla funzione `summon_lifecycle_system`:

- E0364: re-export non consentito per una funzione con visibilità insufficiente.
- E0603: funzione non accessibile dal modulo chiamante.

La causa era la visibilità `pub(super)` della funzione in `src/combat/summon/lifecycle.rs`.

La correzione applicata ha impostato la visibilità:

`pub(in crate::combat)`

La funzione è quindi accessibile all'interno del dominio Combat senza essere esposta pubblicamente all'intero progetto.

La correzione è stata inclusa nel commit verificato dalla Run #544:

`1a3c5f4d24fd25d599596b1d16a7fc4006d0106b`

### Stato della Fase 3.5

I Gruppi 1–6 sono stati completati e sottoposti ad audit statico. Il Gruppo 7 è stato completato con la Run #544 interamente verde.

La verifica finale ha coperto:
- formattazione;
- controllo statico di tutti i target Rust;
- compilazione;
- test unitari;
- test headless;
- piattaforma Linux;
- piattaforma Windows;
- produzione e caricamento degli artifact.

La Fase 3.5 può quindi essere considerata tecnicamente completata.

Rimane da concludere la procedura di integrazione del branch `refactor/src-domain-layout` in `main`, preservando i tre commit documentali successivi presenti su `main`.

### Situazione dei branch prima dell'integrazione

Confronto verificato tra `main` e `refactor/src-domain-layout`:

- `refactor/src-domain-layout`: 33 commit avanti rispetto a `main`.
- `refactor/src-domain-layout`: 3 commit indietro rispetto a `main`.
- Stato del confronto: `diverged`.
- HEAD di `main` verificato: `4c48fcca9358402426d2508d5e645b40e48f85db`.
- Merge base: `454874a358a18e7e565043d797e3c42ddc46323f`.

I tre commit successivi di `main` riguardano la gestione documentale:
- eliminazione del vecchio `.github/workflows/benilla-classic-pipeline-revised-v2.md`;
- eliminazione di `.github/workflows/refactoring.md`;
- aggiunta della versione V3 della roadmap e della versione aggiornata di `refactoring.md`.

La versione presente sul branch di refactoring contiene successivi aggiornamenti e informazioni operative da preservare. Prima dell'integrazione occorre verificare e riconciliare questi documenti, senza perdere contenuti o ripristinare versioni obsolete.

La Pull Request dovrà essere preparata da:

`refactor/src-domain-layout`

verso:

`main`

Nessun merge è stato eseguito e `main` non è stato modificato durante il refactoring.

### Prossimo passaggio

1. Aggiornare questo registro, la roadmap principale e il documento tecnico di refactoring sul branch `refactor/src-domain-layout`.
2. Verificare che i tre documenti siano coerenti tra loro e con la Run #544.
3. Esaminare la differenza tra i branch e preservare i tre commit documentali successivi di `main`.
4. Preparare la Pull Request verso `main`.
5. Esaminare la Pull Request e le verifiche CI prima dell'integrazione.
6. Non iniziare la Fase 4 senza autorizzazione esplicita dell'utente.

---

## 2. Regole permanenti del repository

### Branch e sicurezza Git

- Lavorare esclusivamente sul branch `refactor/src-domain-layout` durante questa attività.
- Prima di ogni gruppo di modifiche verificare branch attivo, HEAD e stato del working tree.
- Non passare a `main` e non modificarlo direttamente.
- Non eseguire push, merge o creare/aggiornare Pull Request senza autorizzazione esplicita.
- Non creare commit senza la relativa autorizzazione.
- Preservare tutte le modifiche preesistenti; non ripristinare o scartare modifiche senza averne accertato origine e scopo.
- Non considerare un aggiornamento completato finché il file non è stato verificato sul branch remoto.

### Modalità di lavoro

- Per modifiche strutturali o multilinea fornire il file completo, non frammenti da ricomporre.
- Procedere un file alla volta e verificare ogni salvataggio prima di passare al successivo.
- Raggruppare le modifiche correlate prima di avviare i controlli CI, evitando esecuzioni ripetute per cambiamenti documentali minori.
- Non dichiarare superati controlli che non siano stati realmente eseguiti.
- Distinguere sempre audit statico, formattazione, compilazione, test e avvio headless.
- Conservare i risultati negativi e le verifiche mancanti nella documentazione.

### Documenti di continuità

- `AGENTS.md`: vincoli permanenti e istruzioni operative del repository.
- `.github/workflows/benilla-classic-pipeline-revised-v3.md`: roadmap principale del progetto e delle sue fasi.
- `CODEX_PROGRESS.md`: registro operativo e checkpoint per riprendere il lavoro dopo un'interruzione.
- `.github/workflows/refactoring.md`: piano tecnico dettagliato usato durante il refactoring. È utile per completare e verificare questa fase, ma non è necessario mantenerlo indefinitamente: dopo la CI finale verde, le informazioni ancora utili devono essere già trasferite nella roadmap e in questo registro. La sua eventuale eliminazione sarà effettuata separatamente e con autorizzazione dell'utente.

---

## 3. Obiettivo e vincoli del refactoring

La Fase 3.5 è una fase preparatoria obbligatoria prima della Fase 4.

Obiettivo: riorganizzare i sorgenti Rust sotto `src/` in directory per dominio e sottosistema, collocando implementazioni, moduli di supporto, test e fixture in strutture coerenti.

Il refactoring deve rimanere strutturale:
- preservare comportamento osservabile e meccaniche di gioco;
- preservare API, visibilità, import e re-export pubblici;
- conservare tutti i test e le fixture;
- preservare l'ordine di registrazione dei sistemi e dei plugin;
- correggere riferimenti di modulo e percorsi soltanto quando necessario per la nuova struttura;
- evitare frammentazioni artificiali e duplicazioni.

### Criterio di modularizzazione approvato

La suddivisione dei file non dipende esclusivamente dal numero di righe.

- Valutare responsabilità e coesione anche sotto le 1.000 righe.
- Separare responsabilità realmente distinte quando il confine migliora l'architettura.
- Organizzare i test per comportamento o funzionalità.
- Mantenere fixture e helper condivisi nei moduli parent o in un punto comune appropriato.
- Evitare file minuscoli e suddivisioni prive di un vantaggio concreto.
- Oltre 1.000 righe, esaminare sempre il file.
- Oltre 1.500 righe, documentare la motivazione e ottenere l'approvazione prevista.

---

## 4. Baseline e ricognizione iniziale

La preparazione iniziale è stata completata e verificata il 2026-11-08.

### Inventario iniziale

- 88 file Rust in 18 directory.
- Dimensione del checkout Windows: 948.467 byte.
- Dimensione dei blob Git della baseline: 913.840 byte.
- Differenza: 34.627 byte dovuti alla conversione delle terminazioni LF in CRLF con `core.autocrlf=true`.
- Riconciliazione: 913.840 + 34.627 = 948.467 byte.
- Tutti gli 88 file Rust sono stati confrontati con la baseline e risultavano identici prima degli spostamenti.

### Mappatura iniziale

- 88 percorsi sorgente.
- 98 destinazioni uniche previste.
- Nessun sorgente mancante o non mappato.
- Nessuna destinazione duplicata.

Le destinazioni aggiuntive derivavano dalla suddivisione pianificata di file di test di grandi dimensioni.

### Baseline storica dei test

La Run CI #522 aveva superato 660 test su Linux e Windows e verificato l'avvio headless allo SHA:

`55e001ec7dc06f5d9bbb3107f3b5ef3f96354b38`

Questo risultato è storico e non costituisce una verifica della struttura riorganizzata o dello SHA attuale.

---

## 5. Gruppi strutturali completati

### Gruppo 1 – Preparazione: COMPLETATO E VERIFICATO

- Ricognizione di `src/`, test, dimensioni e dipendenze.
- Inventario iniziale di 88 file Rust in 18 directory.
- Riconciliazione delle dimensioni Git/checkout Windows.
- Verifica della mappa iniziale: 88 sorgenti e 98 destinazioni uniche.
- Confronto dei contenuti con la baseline iniziale.
- Nessuna modifica ai sorgenti Rust in questa fase.

### Gruppo 2 – Moduli top-level ed enemy navigation: STRUTTURA COMPLETATA

Convertiti i moduli top-level in directory con `mod.rs`:

- `camera.rs`
- `character.rs`
- `combat.rs`
- `content.rs`
- `fellowship.rs`
- `interaction.rs`
- `navigation.rs`
- `player.rs`

Spostati anche:
- `character/tests.rs` in `character/tests/mod.rs`;
- `enemy_navigation.rs` e i relativi moduli figli sotto `navigation/enemy/`.

Aggiornato `main.rs` per importare `EnemyNavigationPlugin` dal dominio `navigation`.

Verifiche statiche:
- tutte le destinazioni previste presenti;
- nessun vecchio percorso residuo;
- hash dei 12 file trasferiti senza modifiche identici agli originali;
- dichiarazioni `mod` e percorsi verificati;
- nessun riferimento obsoleto al modulo top-level `enemy_navigation`;
- ordine di registrazione dei plugin invariato;
- test trasferiti preservati;
- `git diff --check` superato.

Formattazione Rust, compilazione e test non eseguiti in questa fase.

### Gruppo 3 – Riordino del dominio combat: STRUTTURA COMPLETATA

Riorganizzati i moduli combat in aree coerenti:

- aura;
- core;
- damage;
- death;
- displacement;
- effects;
- enemy;
- player;
- summon;
- targeting.

Creati i sei aggregatori previsti:
- `aura/mod.rs`;
- `core/mod.rs`;
- `effects/mod.rs`;
- `enemy/mod.rs`;
- `player/mod.rs`;
- `targeting/mod.rs`.

Suddivisioni principali:
- test aura per stacking, periodicità e lifecycle/validation;
- test di effect execution estratti in `effects/execution/tests/`;
- test effect runtime separati per queue ed execution;
- test summon raggruppati per spawn, combat, lifecycle e Classic pack.

Verifiche statiche:
- 40 file trasferiti senza modifiche con hash Git identico agli originali;
- 496 funzioni di test prima e dopo;
- nessun test rimosso o ridotto;
- 67 re-export pubblici combat invariati;
- ordine di registrazione dei sistemi invariato;
- riferimenti `#[path]`, `include_str!` e `include_bytes!` verificati;
- nessun file in `src/combat/` oltre 1.000 righe;
- `git diff --check` superato.

Formattazione Rust, compilazione e test non eseguiti in questa fase.

### Gruppo 4 – Suddivisione per responsabilità: STRUTTURA COMPLETATA

Estratti e raggruppati i test per responsabilità in:
- camera;
- combat events;
- summon;
- content loader;
- runtime aura;
- dispatcher;
- enemy AI;
- enemy attacks;
- player attacks.

Dettagli dei batch:
- camera: 15 test separati per controlli/distanza, follow e visibilità;
- combat events: test di validazione, coda e sottoscrizioni;
- summon: 18 test unitari separati in suite coerenti;
- content loader: 10 test separati per serializzazione, registrazione e validazione;
- dispatcher: 19 test separati, con i 5 test di `area_tests` preservati;
- runtime aura: 10 test suddivisi per lifecycle, operation e reactivity;
- enemy AI: 22 test;
- enemy attacks: 17 test;
- player attacks: 15 test.

Verifiche statiche:
- inventario dei nomi dei test: 159 prima e 159 dopo;
- nessun nome mancante, aggiunto o duplicato rispetto alla baseline del gruppo;
- fixture e helper condivisi mantenuti nei parent;
- moduli e percorsi verificati;
- riferimenti `super::super` aggiornati esclusivamente dove necessario dopo lo spostamento;
- nessun file Rust sotto `src/` oltre 1.000 righe;
- `git diff --check` superato.

Nessun test, build o controllo Cargo eseguito.

### Gruppo 5 – Riordino degli altri domini: STRUTTURA COMPLETATA

Dominio Content:
- `content/database.rs` convertito in `content/database/mod.rs`;
- `content/database/tests.rs` convertito in `content/database/tests/mod.rs`;
- tre test inline di validazione talenti spostati in `talent_validation_tests.rs`;
- fixture condivise mantenute nel modulo parent;
- test esistenti preservati.

Player e Navigation:
- creato `src/movement/mod.rs` per centralizzare l'implementazione condivisa degli helper di movimento;
- `player/movement_helpers.rs` e `navigation/enemy/movement_helpers.rs` mantenuti come facade con alias specifici;
- `JUMP_SPEED` resta specifico del player;
- test delle due facade preservati.

Character, Fellowship e Interaction sono stati ispezionati. Non sono state introdotte suddivisioni prive di un vantaggio architetturale concreto.

Verifiche statiche:
- 149 occorrenze di test e 146 nomi distinti prima e dopo;
- nessun test mancante, aggiunto o duplicato rispetto alla baseline;
- fixture e percorsi `include_str!` Classic verificati;
- dichiarazioni `mod` e percorsi dei sei domini controllati;
- `git diff --check` superato.

Nessun test, build o controllo Cargo eseguito.

### Gruppo 6 – Audit strutturale complessivo: COMPLETATO E VERIFICATO STATICAMENTE

Audit di tutti i sorgenti sotto `src/`, compresi i domini già riorganizzati.

Risultati:
- 88 sorgenti baseline mappati in 129 destinazioni operative;
- 6 aggregatori combat aggiuntivi;
- totale: 135 file Rust, coincidenti con il checkout;
- zero dichiarazioni `mod` senza destinazione;
- zero target mancanti nei riferimenti a percorsi e macro controllati;
- 660 occorrenze di test e 656 nomi distinti sia in HEAD sia nel checkout;
- multinsieme dei test identico;
- 67 re-export combat e 49 Content invariati;
- ordine dei 14 sistemi di `CombatPlugin` invariato;
- ordine di registrazione dei plugin in `main.rs` invariato;
- nessun riferimento residuo ai vecchi percorsi dei moduli;
- file Rust più lungo: 893 righe;
- `git diff --check` superato.

La suite di targeting è stata suddivisa in `tab_tests.rs` (7 test) e `click_tests.rs` (6 test), mantenendo le fixture comuni nel modulo parent.

Limite dell'audit: senza compilazione non è possibile confermare definitivamente la risoluzione dei nomi Rust, delle visibilità o il comportamento runtime. Tale limite è stato successivamente superato dalla verifica tecnica finale del Gruppo 7.

---

## 6. Gruppo 7 – Verifica tecnica finale

<ins>Stato: COMPLETATO E VERIFICATO CON CI INTERAMENTE VERDE.</ins>

### Workflow

File: `.github/workflows/build.yml`.

Il controllo di formattazione è stato modificato in precedenza: `cargo fmt --all -- --check` è eseguito come passo diretto e bloccante, non come warning.

La matrice Linux/Windows e i controlli previsti sono stati mantenuti:
- `cargo fmt --all -- --check`;
- `cargo check --all-targets`;
- `cargo build --release`;
- `cargo test --release`;
- `cargo run --release` con `CI=true`;
- caricamento degli artifact Linux e Windows.

Trigger:
- push soltanto su `main`;
- Pull Request verso `main`;
- avvio manuale tramite `workflow_dispatch`.

Per verificare il branch di lavoro è quindi necessario avviare manualmente il workflow selezionando il branch corretto.

### Run #536 – Prima esecuzione

- Branch: `refactor/src-domain-layout`.
- SHA testato: `0cfcf2a61fff40500c7f9aac7ebec7c50cae7c77`.
- Run ID: `42504899025`.
- URL: https://github.com/konakona185-gif/wow-friendship-crawler/actions/runs/42504899025
- Esito: FALLITA durante `cargo fmt --all -- --check`.

Errore:
`expected item after attributes`

Percorso:
`src/combat/effects/dispatcher/tests/reactive_runtime_tests.rs`

La causa è stata una direttiva `#[cfg(test)]` rimasta orfana dopo che la dichiarazione `mod area_tests` era stata spostata nel modulo parent `tests/mod.rs`, già protetto da `#[cfg(test)]`.

I job successivi Linux e Windows non sono stati eseguiti perché dipendenti dal job preliminare fallito. Non sono stati verificati:
- `cargo check`;
- build release;
- test release;
- avvio headless;
- artifact.

### Correzione della Run #536

Commit:

`b69aefcf7efe844d8c9bf32227bf04ec6cfca2ba`

Messaggio:

`Remove unnecessary lines from reactive_runtime_tests.rs`

Modifica:
- rimossa esclusivamente la direttiva `#[cfg(test)]` orfana;
- preservati tutti gli 11 test del file;
- preservati i test sibling;
- nessuna modifica funzionale.

### Aggiornamenti documentali precedenti alla verifica finale

Roadmap principale:
- file: `.github/workflows/benilla-classic-pipeline-revised-v3.md`;
- commit: `62fac5fb90a2dcb414106753374ade67e5c7c9d2`.

Piano operativo di refactoring:
- file: `.github/workflows/refactoring.md`;
- commit: `f15b9b02d84a165b2a67eb074c1d1c168b17c821`;
- modifica registrata: aggiornamento dello stato della Fase 5, della Run #536 e della correzione pubblicata.

### Correzioni di compilazione e visibilità successive

La verifica di compilazione ha successivamente individuato due diagnostiche relative a `summon_lifecycle_system`:

- E0364, re-export di una funzione con visibilità insufficiente;
- E0603, accesso alla funzione non consentito dal modulo chiamante.

La correzione è stata applicata in:

`src/combat/summon/lifecycle.rs`

La visibilità della funzione è stata modificata da `pub(super)` a:

`pub(in crate::combat)`

La funzione rimane circoscritta al dominio Combat e può essere utilizzata dall'aggregatore previsto.

### Run #544 – Verifica finale

- Branch: `refactor/src-domain-layout`.
- SHA testato: `1a3c5f4d24fd25d599596b1d16a7fc4006d0106b`.
- Run ID: `42587661206`.
- URL: https://github.com/konakona185-gif/wow-friendship-crawler/actions/runs/42587661206
- Evento: `workflow_dispatch`.
- Esito: SUCCESS.

Controllo preliminare:
- formattazione Rust superata;
- installazione delle dipendenze Linux superata;
- controllo statico di tutti i target Rust superato;
- `cargo check --all-targets` superato.

Linux:
- compilazione superata;
- test unitari superati;
- test headless superati;
- artifact `gioco-linux` caricato.

Windows:
- compilazione superata;
- test unitari superati;
- test headless superati;
- artifact `gioco-windows` caricato.

Gli artifact sono stati verificati tramite GitHub Actions:
- `gioco-linux`, ID `13661140684`;
- `gioco-windows`, ID `13660802759`.

La Run #544 è la verifica conclusiva sullo SHA `1a3c5f4d24fd25d599596b1d16a7fc4006d0106b`. I controlli preliminari, la compilazione, le suite di test e l'avvio headless sono stati completati con esito positivo su entrambe le piattaforme.

### Criteri di completamento del Gruppo 7

- `cargo fmt --all -- --check`: SUPERATO.
- `cargo check --all-targets`: SUPERATO.
- Build Linux e Windows: SUPERATE.
- Test unitari Linux e Windows: SUPERATI.
- Avvio headless Linux e Windows: SUPERATO.
- Artifact Linux e Windows: CARICATI E VERIFICATI.
- Audit statico dei sorgenti e dei test: COMPLETATO.
- SHA esatto della verifica finale: REGISTRATO.

Il Gruppo 7 è completato. La Fase 3.5 è tecnicamente conclusa e non costituisce più un blocco per la preparazione della Fase 4.

---

## 7. Limitazioni tecniche note

- Cargo, rustfmt e gli strumenti Rust non sono disponibili nell'ambiente locale Windows utilizzato durante la preparazione.
- Non sono stati installati strumenti Rust né modificate configurazioni dell'ambiente.
- Le verifiche statiche non sostituiscono formattazione, compilazione o test; la Run #544 ha completato positivamente tali controlli sullo SHA verificato.
- La Run #536 è fallita prima dei job Linux e Windows: non è possibile dedurre da quell'esecuzione alcun esito di build o test.
- Gli esiti della Run #522 sono soltanto un riferimento storico della baseline.
- La Run #544 dimostra il superamento dei controlli configurati su Linux e Windows per lo SHA `1a3c5f4d24fd25d599596b1d16a7fc4006d0106b`; non attribuire a questa verifica un numero di test non letto dai log.
- I tre commit successivi di `main` devono essere riconciliati durante la preparazione della Pull Request, con particolare attenzione ai documenti ricreati dopo la loro eliminazione.

---

## 8. Prossima attività (aggiornato al 2026-12-19)

1. Caricare il contenuto di `wow-friendship-crawler/` (esclusa `target/`) nella nuova repository GitHub (`wow-friendship-crawler`, branch `main`).
2. Eseguire `.github/workflows/build.yml` per verificare `cargo fmt --all -- --check`, `cargo check --all-targets`, `cargo test --release`, `cargo build --release` e avvio headless (`CI=true cargo run --release`) su Linux e Windows.
3. Se fallisce solo `cargo fmt`, avviare il workflow manuale con `format_rust: true` (abilitato su `main` e `refactor/src-domain-layout`).
4. Correggere eventuali errori CI fino al verde completo sulle Fasi 4–11.
5. Dopo la CI verde, espandere i pacchetti `.ron` con i contenuti Classic mancanti.

*I dettagli storici del merge Fase 3.5 (`refactor/src-domain-layout` / Run #544) restano conservati nelle sezioni 1–7.*

---

## 9. Checkpoint corrente — Fasi 4–11 (2026-12-19)

**Nota importante di continuità:** su richiesta esplicita dell'utente il codice del repository è stato portato avanti fino alla **Fase 11** prima del caricamento su GitHub. Questa sezione distingue con precisione ciò che è stato verificato staticamente o con `cargo check` prima del riavvio dell'ambiente da ciò che richiede ancora la verifica completa su GitHub Actions CI (`build.yml`).

### Stato sintetico per fase

| Fase | Ambito | Stato codice | Verifica |
| --- | --- | --- | --- |
| Fase 4 | Dati base Classic 1.12.1 e schema RON | Completata | Inclusa nelle verifiche `cargo check` pre-riavvio e nel parser/validatore Python |
| Fase 5 | Abilità Classic 1.12.1 (27 classe + 4 ostili = 31) e runtime | Completata | `cargo check --all-targets` OK pre-riavvio; pack RON rigenerato e validato in Python |
| Fase 6 | 27 alberi talenti, 189 talenti, `TalentAllocation`, build Warrior 51 punti | Completata | `cargo check --all-targets` OK pre-riavvio; build Warrior e prerequisiti verificati in Python |
| Fase 7 | Dungeon `deadmines`, 4 archetipi nemici, fasi boss, AI abilità ostili | Completata | `cargo check --all-targets` OK pre-riavvio; riferimenti e soglie fasi verificati in Python |
| Fase 8 | Equipaggiamento, inventario, 3 oggetti, loot table `deadmines_boss` | Completata | `cargo check --all-targets` OK pre-riavvio; riferimenti e filtri difficoltà verificati in Python |
| Fase 9 | Fellowship cooperativa (`party`, `synergy`, `session`, sync) | Completata | 6 errori di compilazione corretti; `cargo fmt` + `cargo check --all-targets` Exit 0 |
| Fase 10 | Multi-pack, policy override, classi/spec/formule, reload transazionale | Completata | `cargo fmt` + `cargo check --all-targets` Exit 0; pack `ascended_expansion.ron` ripristinato e validato |
| Fase 11 | Pulizia warning, fast-path allocazioni, audit commenti e file | Completata (codice) | **Non ancora ri-verificata con `cargo check`** dopo il riavvio del container |

### Dettaglio tecnico delle modifiche principali

- **Fase 5–8 (combattimento, talenti, dungeon, loot):**
  - `src/combat/abilities/tests/{mod,activation_tests,cast_channel_tests,classic_pack_abilities_tests,passive_slot_tests}.rs`
  - `src/combat/talents/{mod,state,systems}.rs` e `tests/{mod,allocation_tests,classic_builds_tests}.rs`
  - `src/content/dungeon.rs`, `src/combat/enemy/abilities.rs`, `src/combat/dungeon/{mod,boss,spawner,lifecycle}.rs` e `tests/{mod,boss_dungeon_tests,enemy_abilities_tests}.rs`
  - `src/content/equipment.rs`, `src/combat/equipment/{mod,state,systems}.rs` e `tests/{mod,equipment_tests,loot_tests}.rs`
  - `src/content/database/tests/{dungeon_validation_tests,equipment_validation_tests}.rs`
- **Fase 9 (Fellowship cooperativa):**
  - `src/fellowship/{mod,party,synergy,session}.rs` e `tests/{mod,network_sync_tests,party_synergy_tests}.rs`
  - Aggiunti `serde::Serialize, serde::Deserialize` a `CharacterClass` (`src/character/class.rs`), `CharacterFaction`/`CharacterRace` (`src/character/race.rs`) e `CharacterBuild` (`src/character/build.rs`).
  - Risolti borrow checker (`cleanup_fellowship` in `party.rs`, cache `grace_period_seconds` in `session.rs`, `next_value` in `synergy.rs`) e rimosso `Eq` da `SessionNetworkEvent` (contiene `f32`).
- **Fase 10 (Multi-pack, estensibilità e reload dinamico):**
  - `src/content/pack.rs`: aggiunti `PackOverridePolicy` (`Strict`, `OverrideDependencies`, `OverrideAll`), `priority` e `override_policy` con `#[serde(default)]`.
  - `src/content/registry.rs`: `load_order()` topologico con priorità e `can_override()`.
  - `src/content/expansion.rs`: `ClassDefinition`, `SpecializationDefinition`, `FormulaStatTerm`, `FormulaDefinition` (con `evaluate()`) e `ExpansionValidationError`.
  - `src/content/database/{mod,registration,lookup,validation}.rs`: registrati `classes`, `specializations`, `formulas`, tracking `overrides`, controllo `CrossKindOverride` e `validate_expansion_references()`.
  - `src/content/loader.rs`: `load_ordered()`, `load_ordered_ron()`, `stage_pack()` e nuove sezioni in `ContentPackData`.
  - `src/content/reload.rs`: `ContentPackSources`, `ReloadContentPacksRequest`, `ContentPacksReloaded`, `ContentPackReloadFailed`, `ContentPlugin` e reload transazionale.
  - `src/content/database/tests/expansion_override_tests.rs` collegato in `tests/mod.rs`.
  - `src/main.rs`: collegati `ContentPackSources` e `ContentPlugin` (sia headless che windowed).
  - Aggiornati i 17 literal `ContentPackManifest` nei test per includere `priority` e `override_policy`.
- **Fase 11 (pulizia e ottimizzazione):**
  - Rimossi import/costanti/mutabilità inutilizzati in `src/navigation/enemy/{movement,movement_helpers,targets}.rs`, `src/player/movement_helpers.rs`, `src/combat/summon/tests/mod.rs`, `src/content/database/tests/mod.rs` e `src/combat/aura/runtime/tests/mod.rs` (costanti di gravità usate solo in test protette con `#[cfg(test)]`).
  - Aggiunto fast-path early-return in `src/fellowship/synergy.rs` per evitare allocazioni snapshot/mappe quando il giocatore è solo o senza bonus attivi da ripulire.
  - Aggiunto `#[allow(unused_imports)]` sui `pub use` intenzionali di facciata in `src/content/mod.rs`, `src/fellowship/mod.rs` e `src/combat/mod.rs`.

### Ripristino pacchetti RON e audit statico (2026-12-19)

Dopo il riavvio del container i due file `.ron` erano tornati rispettivamente vuoto (`ascended_expansion.ron`, 0 byte) e alla baseline ridotta (`classic_1_12_1.ron`, 452 righe). Entrambi sono stati rigenerati e validati con un parser/validatore RON completo in Python:

- `content/packs/classic_1_12_1.ron` (**14.169 righe, 475.904 byte**):
  - `damage_schools`: 10
  - `combat_attributes`: 10
  - `resources`: 3
  - `creatures`: 5 (`imp`, `defias_cutpurse` 320 HP, `defias_pillager`, `defias_taskmaster`, `edwin_vancleef`)
  - `effects`: 160 (inclusi `effect.heroic_strike`, `effect.relentless_strikes_refund`, `effect.capstone_warrior_arms` +2 Rage `on_cast`, `effect.talent_t0_s0_r1` / `r2`, 6 tick periodici, 4 effetti ostili, 2 effetti fasi boss, 27 capstone e 90 effetti `talent_t{0..5}_s{0..2}_r{1..5}`)
  - `auras`: 7 (`corruption`, `sunder_armor`, `serpent_sting`, `renew`, `rejuvenation`, `moonfire`, `consecration`)
  - `abilities`: 31 (27 di classe + 4 ostili senza costi risorsa)
  - `talent_trees`: 27 (3 per ciascuna delle 9 classi Classic)
  - `talents`: 189 (7 per albero, build Warrior 51 punti validata con tier cumulativi 0/5/10/15/20/25/30)
  - `enemy_archetypes`: 4 (`defias_cutpurse`, `defias_pillager`, `defias_taskmaster`, `edwin_vancleef` con fasi 2 al 60% / 1.25x e 3 al 30% / 1.5x)
  - `dungeons`: 1 (`classic_1_12_1:dungeon.deadmines` con `defias_patrol` e `edwin_vancleef`)
  - `items`: 3 (`cruel_barb`, `defias_rapier`, `vancleef_signet` con affisso `of_fury` e passiva `relentless_strikes_refund`)
  - `loot_tables`: 1 (`loot.deadmines_boss`, drop garantito `cruel_barb`, `vancleef_signet` filtrato da `Heroic`)
- `content/packs/ascended_expansion.ron`:
  - `manifest`: `pack:ascended_expansion`, `priority: 10`, `override_policy: override_dependencies`, dipendenza da `pack:classic_1_12_1`
  - **1 solo override**: `classic_1_12_1:effect.heroic_strike` (`base: 180.0`, scaling `attack_power: 0.55`)
  - Nuovi contenuti: `school.chronoshadow`, `stat.temporal_haste` (`percentage_fraction`), `resource.paradox`, 2 effetti, 2 abilità, 1 albero, 1 talento, `item.hourglass_of_eternity`, `class.chronomancer`, `spec.temporal_weaver`, `formula.paradox_bolt_scaling` (valutata a livello 60 con `spell_power=200.0`, `temporal_haste=0.25` -> **`520.0`**).
- **Audit statico Python eseguito il 2026-12-19:**
  - File `.rs` in `src/`: **179** (0 vuoti, massimo `src/combat/damage/mitigation.rs` con **805 righe**, nessuno oltre 1.000).
  - File `.ron` in `content/`: **2** (0 vuoti).
  - Occorrenze `//` in `src/` e `content/` (esclusi URL): **0**.
  - Cross-reference, unicità ID, policy override, collisioni cross-kind, enum serde, build Warrior 51 punti (nessun proc extra di Rage `on_cast` nei talenti non-capstone) e formula `520.0`: **TUTTI SUPERATI**.

### Limitazioni attuali e checklist GitHub Actions CI

- **Ambiente dopo riavvio container (2026-12-19):** `cargo`, `rustc` e `rustup` non risultano più installati nel container (`NO_CARGO`), e la directory `/wow-friendship-crawler` è uno snapshot privo di `.git`. Inoltre questo container a RAM ridotta non è adatto al linking Bevy (`cargo build` / `cargo test`).
- **Non ancora eseguiti dopo le modifiche della Fase 11 e il ripristino dei `.ron`:**
  1. `cargo fmt --all -- --check` (le modifiche manuali di Fase 11 potrebbero richiedere un `cargo fmt --all` se ci sono piccole differenze di formattazione);
  2. `cargo check --all-targets`;
  3. `cargo test --release` (inclusi `classic_pack_tests`, `classic_pack_abilities_tests`, `allocation_tests`, `classic_builds_tests`, `enemy_abilities_tests`, `boss_dungeon_tests`, `equipment_tests`, `loot_tests`, `party_synergy_tests`, `network_sync_tests`, `expansion_override_tests`);
  4. `cargo build --release`;
  5. `CI=true cargo run --release` (smoke test headless su Linux e Windows via `build.yml`).
- **Prossima azione consigliata per l'utente / revisione ChatGPT:** caricare i file aggiornati su GitHub (branch dedicato o nuova repo pulita), eseguire il workflow `.github/workflows/build.yml` e condividere qui eventuali errori segnalati dal compilatore o dai test.

