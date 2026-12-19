# Pipeline dei contenuti e struttura del progetto

Ultimo aggiornamento: 19 dicembre 2026  
Branch stabile di riferimento: `main` (nuova repository pulita consigliata: `wow-friendship-crawler`)  
Branch storico di refactoring: `refactor/src-domain-layout`  
SHA iniziale storico del branch di refactoring: `454874a358a18e7e565043d797e3c42ddc46323f`  
Ultimo commit di codice verificato prima del refactoring: `55e001ec7dc06f5d9bbb3107f3b5ef3f96354b38` (`Update main.rs`)  
Stato attuale: **Fasi 3, 3.5 e 4–10 implementate e verificate fino a `cargo check --all-targets` (pre-riavvio ambiente); Fase 11 completata lato codice e in attesa di verifica completa su GitHub Actions CI (`build.yml`).**  
Pacchetti dati attuali: set base rappresentativo Classic 1.12.1 (`classic_1_12_1.ron`) + esempio espansione (`ascended_expansion.ron`), rigenerati e validati staticamente in Python il 19 dicembre 2026.  
CI storica di riferimento della Fase 3: Run #522, verde su Linux e Windows, 660 test superati per piattaforma e avvio headless verificato.  
CI storica finale della Fase 3.5: Run #544, verde su Linux e Windows, controllo statico, compilazione, test, avvio headless e artifact verificati sullo SHA `1a3c5f4d24fd25d599596b1d16a7fc4006d0106b`.

---

## 1. Identità e obiettivi del progetto

Action RPG cooperativo in terza persona, incentrato sui dungeon e ispirato a World of Warcraft Classic e Fellowship. Il progetto non intende riprodurre un client o un server di World of Warcraft.

### Riferimenti tecnici

- Repository: https://github.com/konakona185-gif/wow-friendship-crawler
- Linguaggio: Rust.
- Motore: Bevy 0.18.1.
- Fisica: Avian3D 0.6.
- Navigazione: Bevy Landmass.
- Base dei contenuti: World of Warcraft Classic 1.12.1, build 5875.
- Client di riferimento: Benilla.
- Revisione Benilla: `135ce8889217bf268d1dadbbabcba56df80f3108`.
- Unità di misura: 1 unità di gioco corrisponde a 1 yard di World of Warcraft.

### Fondamenti di gioco

I personaggi iniziano al livello 60. Il progetto è focalizzato sui dungeon e sulle attività cooperative: non è prevista una progressione tradizionale dal livello 1 al 60 né una campagna open world basata su missioni. Le abilità devono utilizzare il grado massimo disponibile, salvo casi in cui un grado inferiore abbia una funzione specifica.

Razze di riferimento: Human, Dwarf, Night Elf, Gnome, Orc, Undead, Tauren e Troll.

Classi di riferimento: Warrior, Paladin, Hunter, Rogue, Priest, Shaman, Mage, Warlock e Druid.

Sono approvate combinazioni personalizzate come Dwarf Shaman e Tauren Paladin. La razza determina le classi disponibili; il ruolo non sostituisce la classe. Ruoli Fellowship: Tank, Healer e DPS. Il Druid deve poter ricoprire tutti e tre i ruoli.

Difficoltà previste per dungeon e contenuti raid trattati come dungeon: Normal, Heroic, Mythic, Mythic+ e Ascended. Ascended è una difficoltà personalizzata ispirata ad Ascension. Il gioco deve essere utilizzabile sia in multiplayer cooperativo sia in single-player.

## 2. Principi architetturali e decisioni permanenti

L'architettura deve essere modulare, estendibile e data-driven. I contenuti devono essere separati dal codice che ne implementa il comportamento.

- RON per le definizioni, Serde per serializzazione/deserializzazione e Rust per regole e runtime.
- Classic 1.12.1 è il primo pacchetto di contenuti, non il limite tecnico del motore.
- In futuro dovrà essere possibile aggiungere contenuti originali o ispirati a espansioni successive: abilità, talenti, specializzazioni, classi, effetti, statistiche, formule, risorse e scuole di danno.
- Le meccaniche già supportate dal motore devono essere configurabili tramite dati. Una meccanica nuova richiede un'implementazione specifica, da rendere riutilizzabile.
- Evitare duplicazioni, responsabilità sovrapposte e dipendenze eccessive dalle singole classi.
- Preferire componenti e risorse ECS riutilizzabili; valutare confini modulari chiari in base alle responsabilità a qualunque dimensione dei file ed evitare frammentazioni artificiali.
- Non modificare meccaniche esistenti senza spiegare prima le conseguenze e ottenere l'approvazione dell'utente.

### Decisioni sul combattimento

- `HealthPool` è la fonte autorevole della salute; `CombatStats` conserva valori legacy e non deve diventare una seconda fonte di verità.
- La threat usa modifiche signed e non può scendere sotto zero.
- Gli effetti reattivi accodati durante un Update vengono eseguiti nell'Update successivo.
- Gli eventi `OnExpire` mantengono come sorgente il caster originale e come target il proprietario dell'aura.
- Le aure supportano scope `Shared` e `PerCaster`, stacking configurabile, refresh e Pandemic.
- Pandemic conserva la durata residua entro il limite del 30% della durata base e la aggiunge alla nuova durata.
- Gli effetti periodici supportano scaling per stack, disattivabile oppure lineare.
- Le scuole composite applicano soltanto la mitigazione più alta tra i componenti, mai la somma.
- Per Physical + magia si confrontano le percentuali effettive di mitigazione fisica e magica.
- Interrupt runtime completo, cast e channel sono assegnati alla Fase 4.

### Fazioni runtime e Summon

La fazione runtime di un'evocazione deriva dalla squadra del proprietario, non da Alliance/Horde:

- `Character` giocante → `Allies`.
- `Enemy` ostile → `Enemies`.
- Evocazione alleata che evoca → evocazione alleata.
- Evocazione nemica che evoca → evocazione nemica.

Le evocazioni alleate sono NPC controllati dall'IA, non `Character` giocanti. Le evocazioni nemiche sono entità ostili. Non assegnare `Enemy` a un'evocazione alleata per riutilizzare impropriamente i sistemi esistenti.

Il comportamento previsto comprende spawn, statistiche, durata, despawn, morte, cleanup dell'owner, navigazione, acquisizione dei bersagli, threat e combattimento.

## 3. Organizzazione del codice

La Fase 3.5 ha completato il refactoring strutturale dei sorgenti Rust sotto `src/`, organizzando implementazioni, sottosistemi e test per dominio e responsabilità.

La mappa della struttura iniziale, la tracciabilità degli spostamenti e il dettaglio delle verifiche sono conservati nel documento operativo:

`.github/workflows/refactoring.md`

Al checkpoint del 7 novembre 2026, l'inventario di `src/` su `main` comprendeva 88 file Rust in 18 directory. L'audit iniziale delle righe fisiche aveva individuato quattro file oltre 1.000 righe (nessuno oltre 1.500). Questa era la baseline da cui è stato creato `refactor/src-domain-layout`.

Il refactoring è stato eseguito sul branch dedicato, mantenendo `main` come baseline stabile. La struttura riorganizzata è stata verificata staticamente e successivamente sottoposta a formattazione, controllo statico, compilazione, test e avvio headless tramite GitHub Actions #544.

La struttura organizza il codice per dominio/sistema (per esempio `combat/summon/` per implementazione, sottosistemi e relativi test), mantiene chiari i confini tra moduli e lascia in root soltanto i moduli di ingresso e gli aggregatori necessari. Il refactoring non ha introdotto modifiche intenzionali alle meccaniche di gioco.

Il branch di refactoring deve ancora essere integrato in `main` tramite Pull Request. Fino a tale integrazione, `main` rimane intatto e la struttura riorganizzata è disponibile su `refactor/src-domain-layout`.

## 4. Stato del sistema contenuti

Sono presenti identificatori con namespace, metadati, manifesti e dipendenze dei pacchetti, registro dei pacchetti, definizioni di scuole di danno, attributi, risorse, effetti, aure, abilità, talenti, database centrale, registrazione, lookup, validazione dei riferimenti e loader RON transazionale.

`ContentDatabase` è utilizzabile come `Resource` Bevy. Questo non significa che ogni pacchetto sia automaticamente caricato o che tutti i contenuti siano già collegati ai runtime.

### Creature e contenuti RON (aggiornato al 19 dicembre 2026)

`CreatureDefinition` contiene metadati e parametri runtime quali Health, Attack damage, Attack interval, Melee range, Aggro range, Leash range e Movement speed. Il database supporta registrazione, lookup, conteggio e validazione per creature, effetti, aure, abilità, alberi talenti, talenti, archetipi nemici, dungeon, oggetti, loot table, classi, specializzazioni e formule.

- `content/packs/classic_1_12_1.ron` (14.169 righe, set base rappresentativo): 10 scuole, 10 attributi, 3 risorse, 5 creature, 160 effetti, 7 aure, 31 abilità (27 di classe + 4 ostili), 27 alberi talenti, 189 talenti (7 per albero), 4 archetipi nemici, 1 dungeon (`deadmines`), 3 oggetti e 1 loot table (`deadmines_boss`).
- `content/packs/ascended_expansion.ron`: esempio di espansione multi-pack con `priority: 10`, `override_policy: override_dependencies`, 1 override su `classic_1_12_1:effect.heroic_strike`, `class.chronomancer`, `spec.temporal_weaver` e `formula.paradox_bolt_scaling`.
- **Nota sui contenuti:** il motore e i sistemi sono completi fino alla Fase 11, ma i file `.ron` contengono ancora un set rappresentativo e **non** l'intero catalogo storico di WoW Classic 1.12.1. Nuove spell, talenti completi, dungeon e loot andranno aggiunti nei `.ron` dopo la prima CI verde.

## 5. Stato del sistema di combattimento

### Statistiche, salute e risorse

Sono presenti `CombatStats`, `CombatAttributes`, `CombatLevel`, `HealthPool`, `CombatResources`, `ResourcePool`, `HealingRequest`, `HealingResolution`, `ResourceRequest` e `ResourceResolution`. Le pool supportano validazione, aggiornamento e applicazione delle operazioni. `HealthPool` resta l'unica fonte autorevole per la salute.

### Scuole di danno

Le sette scuole fondamentali sono Physical, Holy, Shadow, Nature, Frost, Arcane e Fire. Restano distinte dalle scuole composite. Il motore supporta genericamente le composite, ma il pack Classic attuale contiene soltanto tre definizioni: `Shadowfrost`, `Entropy` e `Frostfire`.

#### Catalogo progettuale delle scuole ibride a due componenti

La tabella conserva il catalogo progettuale completo. Le righe non presenti nel pack sono riferimenti per contenuti futuri e non implicano che siano già caricabili nel gioco.

| Scuola | Componenti | Stato nel pack Classic |
|---|---|---|
| `Holystrike` | Physical + Holy | Progettuale |
| `Shadowstrike` | Physical + Shadow | Progettuale |
| `Stormstrike` | Physical + Nature | Progettuale |
| `Icestrike` | Physical + Frost | Progettuale |
| `Spellstrike` | Physical + Arcane | Progettuale |
| `Firestrike` | Physical + Fire | Progettuale |
| `Twilight` | Holy + Shadow | Progettuale |
| `Anima` | Holy + Nature | Progettuale |
| `Holyfrost` | Holy + Frost | Progettuale |
| `Divine` | Holy + Arcane | Progettuale |
| `Radiant` | Holy + Fire | Progettuale |
| `Plague` | Shadow + Nature | Progettuale |
| `Shadowfrost` | Shadow + Frost | **Definita nel pack** |
| `Curse` | Shadow + Arcane | Progettuale |
| `Entropy` | Fire + Shadow | **Definita nel pack** |
| `Rainstorm` | Nature + Frost | Progettuale |
| `Astral` | Nature + Arcane | Progettuale |
| `Firestorm` | Nature + Fire | Progettuale |
| `Spellfrost` | Frost + Arcane | Progettuale |
| `Frostfire` | Frost + Fire | **Definita nel pack** |
| `Spellfire` | Arcane + Fire | Progettuale |

L'ordine dei componenti non cambia la scuola risultante: Physical + Nature e Nature + Physical identificano la stessa combinazione `Stormstrike`.

#### Esempi progettuali di scuole composite con tre o più componenti

| Scuola | Componenti |
|---|---|
| `Chaos` | Physical + Holy + Shadow + Nature + Frost + Arcane + Fire |
| `Cosmic` | Arcane + Holy + Nature + Shadow |
| `Elemental` | Fire + Frost + Nature |
| `Blood` | Physical + Nature + Shadow |
| `Chi` | Nature + Holy + Shadow |
| `Magical` | Arcane + Frost + Fire |

Queste composizioni sono esempi progettuali, non definizioni già presenti nel pack Classic.

#### Regole di mitigazione

Per ogni scuola composita si applica soltanto la mitigazione più alta tra quelle dei componenti; le mitigazioni non si sommano. Per combinazioni Physical + magia si confrontano le percentuali effettive di mitigazione fisica tramite armatura e mitigazione magica tramite resistenza. L'ordine dei componenti non cambia la mitigazione.

Formula dell'armatura:

`armor / (armor + 85 * attacker_level + 400)`

Mitigazione massima: 75%.

Formula della resistenza:

`min(0.75, max(resistance, 0) / (max(attacker_level, 20) * 5) * 0.75)`

La mitigazione è deterministica, senza tiri casuali per le mitigazioni parziali. A livello 60: 100 resistenza = 25%, 200 = 50%, 300 = 75%. La resistenza Holy dovrà essere supportata tramite un attributo dedicato `holy_resistance`.

Non aggiungere nuove combinazioni al pack senza una decisione esplicita dell'utente.

### Colpi critici, threat e displacement

Il calcolo dei colpi critici è nel modulo dedicato `damage/critical.rs`: riceve probabilità, moltiplicatore e tiro già generato. La probabilità deve rimanere tra 0 e 100 e il moltiplicatore deve essere almeno 1.

La threat supporta incrementi e riduzioni signed con clamp a zero e protezione da valori non validi. `PendingDisplacement` raccoglie richieste, risolve il vettore e applica lo spostamento attraverso il sistema fisico con collisioni; è integrato nel movimento dei giocatori, dei nemici e delle entità evocate.

## 6. Meccaniche provvisorie del combattimento

Queste meccaniche sono segnaposto e non rappresentano il bilanciamento definitivo.

### Ability 1 — Tank

- 15 danni.
- 20 risorse generate.
- Moltiplicatore threat 3.

### Ability 1 — DPS

- Con almeno 30 risorse: consuma 30 e infligge 40 danni.
- Altrimenti: 10 danni e 15 risorse generate.
- Moltiplicatore threat 1.

### Ability 1 — Healer

- Con almeno 20 risorse: consuma 20 e infligge 25 danni.
- Senza risorse sufficienti: l'abilità non viene eseguita.
- Moltiplicatore threat 1.

### Nemici

Valori provvisori: Aggro 20, Leash 40, portata melee 2,5, danno 5 e intervallo attacchi 2 secondi.

Non trasformare questi valori in regole definitive. Non applicare automaticamente critici, mitigazioni o nuove formule agli attacchi provvisori prima dell'integrazione nel sistema definitivo.

## 7. Stato delle fasi

### Fase 1 — Struttura dei contenuti

**Stato: COMPLETATA.**

Sono state realizzate le fondamenta data-driven: identificatori, metadati, manifesti, dipendenze, registro, database, registrazione, lookup, validazione e loader RON. Sono presenti definizioni per abilità, effetti, aure, risorse, scuole di danno, attributi, talenti e creature.

### Fase 2 — Fondamenta del combattimento

**Stato: COMPLETATA.**

Sono state realizzate le fondamenta per statistiche, attributi, livelli, salute, risorse, danno, mitigazioni, critici, cure, threat, eventi e displacement. Il sistema supporta le scuole di danno fondamentali e le definizioni composite. L'integrazione definitiva con tutte le abilità e gli attacchi viene sviluppata nelle fasi successive.

### Fase 3 — Sistema di esecuzione degli effetti

**Stato: COMPLETATA — 7 novembre 2026.**

È stato realizzato e verificato il runtime centralizzato che risolve le definizioni degli effetti e le applica alle entità ECS. La fase comprende:

- Risoluzione e calcolo della magnitudine degli effetti, scaling e validazione.
- Coda ed esecuzione ECS per danno, cure, risorse, aure e operazioni composte.
- Runtime delle aure con durata, stack, scope `Shared`/`PerCaster`, refresh e Pandemic.
- Effetti periodici, timer, tick, scadenze e scaling per stack.
- Eventi reattivi, dispatcher, sottoscrizioni e generazioni con protezione dai cicli incontrollati.
- Targeting AoE con validazione, relazioni tra entità, esclusione di bersagli non validi e deduplicazione.
- Registry ed esecuzione degli effetti personalizzati, inclusi test con definizioni caricate da RON.
- Integrazione di threat e displacement nel runtime previsto.
- Sistema Summon completo: catalogo creature, definizioni RON, spawn, fazione derivata dall'owner, statistiche, durata, despawn, morte, cleanup, IA, navigazione, targeting e combattimento per evocazioni alleate e nemiche.
- Test unitari, test end-to-end e audit di regressione per i sistemi sopra elencati.

Il pack Classic contiene Corruption come contenuto dimostrativo collegato al runtime periodico e le tre composite attualmente definite: Shadowfrost, Entropy e Frostfire. Le sette scuole fondamentali restano distinte dalle tre composite.

**Interrupt completo, stato di cast e channel non fanno parte della Fase 3:** sono rimandati alla Fase 4, dove potranno essere implementati insieme al runtime delle abilità.

La Fase 3 è stata chiusa con la Run #522: controllo preliminare Rust superato; 660 test superati e 0 falliti su Linux e Windows; avvio headless superato su entrambe le piattaforme. SHA verificato: `55e001ec7dc06f5d9bbb3107f3b5ef3f96354b38`.

### Fase 3.5 — Refactoring e riorganizzazione strutturale

**Stato: COMPLETATA TECNICAMENTE — 9 novembre 2026. GRUPPI 1–6 COMPLETATI E SOTTOPOSTI AD AUDIT STATICO. GRUPPO 7 COMPLETATO CON CI FINALE VERDE SU LINUX E WINDOWS, COMPILAZIONE, TEST, AVVIO HEADLESS E ARTIFACT VERIFICATI. INTEGRAZIONE IN `main` ANCORA DA ESEGUIRE TRAMITE PULL REQUEST.**

Prima di sviluppare il sistema di esecuzione delle abilità, riorganizzare in modo pulito e coerente l'intera struttura dei sorgenti sotto `src/`.

Obiettivi:

- Raggruppare codice, sottosistemi e test in directory per dominio/responsabilità. Esempio: `src/combat/summon/` deve contenere tutto ciò che riguarda Summon e i relativi test.
- Dare una collocazione coerente anche ai sistemi aura, danno, effetti, nemici, giocatori, targeting, contenuti, navigazione e agli altri moduli presenti.
- Ridurre la dispersione dei file nella root di `src/` e rendere i confini tra moduli chiari.
- Valutare tutti i moduli e i test per responsabilità separabili, anche quando sono molto sotto le 1.000 righe. Raggruppare test simili per funzionalità e comportamento, separare gruppi che verificano responsabilità differenti, e mantenere fixture/helper condivisi in moduli comuni senza duplicazioni. La soglia di 1.000 righe fisiche è un limite di attenzione che richiede una valutazione, non il criterio minimo per suddividere. Le suddivisioni devono migliorare concretamente coesione e architettura, senza creare file minuscoli o frammenti artificiali. Oltre 1.000 righe effettuare comunque una valutazione e suddividere quando le responsabilità sono separabili; oltre 1.500 righe serve una motivazione documentata e approvazione esplicita.
- Aggiornare dichiarazioni `mod`, import, re-export, visibilità e percorsi dei test.
- Conservare tutti i file, i test e il comportamento attuale: questo passaggio è strutturale, non una modifica alle meccaniche di gioco.

Il documento operativo seguito durante il lavoro è:

`.github/workflows/refactoring.md`

Quel documento contiene l'inventario e la mappatura dei file, la struttura proposta, i passaggi operativi e le checklist. È stato aggiornato durante il lavoro per registrare progressi, decisioni e nuovi percorsi.

Procedura completata:

1. Usare `main` soltanto come baseline stabile e verificare che il branch attivo sia `refactor/src-domain-layout`.
2. Eseguire gli spostamenti e gli aggiornamenti di moduli esclusivamente su `refactor/src-domain-layout`; non committare direttamente su `main`.
3. Seguire e correggere la mappa dei percorsi in `refactoring.md` prima degli spostamenti.
4. Riorganizzare un gruppo coerente alla volta, mantenendo tutti i file e test.
5. Valutare in tutti i domini ogni modulo e test per responsabilità separabili, indipendentemente dalle righe; suddividere quando c'è un vantaggio architetturale concreto. Usare 1.000 righe come soglia di attenzione e non come requisito minimo, raggruppare i test per funzione e riutilizzare fixture/helper condivisi. Evitare frammentazione artificiale; oltre 1.500 righe servono motivazione documentata e approvazione.
6. Aggiornare moduli, import, re-export, visibilità e percorsi dei test.
7. Controllare che non siano state introdotte modifiche funzionali involontarie.
8. Completare l'intera riorganizzazione ed eseguire la verifica CI finale.
9. Verificare compilazione, test Linux e Windows e avvio headless.
10. Aggiornare questo documento con la struttura definitiva, il commit e la CI finale.
11. Preparare una Pull Request da `refactor/src-domain-layout` verso `main` e integrare il branch soltanto dopo la revisione della Pull Request.

Risultati dell'audit strutturale:

- 88 sorgenti baseline mappati in 129 destinazioni operative.
- 6 aggregatori combat aggiuntivi.
- Totale: 135 file Rust.
- Zero dichiarazioni `mod` senza destinazione.
- Zero target mancanti nei riferimenti a percorsi e macro controllati.
- 660 occorrenze di test e 656 nomi distinti sia in HEAD sia nel checkout.
- Multinsieme dei test identico.
- 67 re-export combat e 49 Content invariati.
- Ordine dei 14 sistemi di `CombatPlugin` invariato.
- Ordine di registrazione dei plugin in `main.rs` invariato.
- Nessun riferimento residuo ai vecchi percorsi dei moduli.
- File Rust più lungo: 893 righe.
- `git diff --check` superato.

La Run #544 ha verificato la struttura riorganizzata sullo SHA:

`1a3c5f4d24fd25d599596b1d16a7fc4006d0106b`

Controlli conclusivi:
- `cargo fmt --all -- --check`: superato.
- `cargo check --all-targets`: superato.
- Compilazione Linux: superata.
- Test unitari Linux: superati.
- Test headless Linux: superati.
- Compilazione Windows: superata.
- Test unitari Windows: superati.
- Test headless Windows: superati.
- Artifact Linux e Windows: caricati correttamente.

Run ID: `42587661206`.

Link: https://github.com/konakona185-gif/wow-friendship-crawler/actions/runs/42587661206

Artifact:
- `gioco-linux`, ID `13661140684`.
- `gioco-windows`, ID `13660802759`.

**Gate di avanzamento (superato nel snapshot 2026-12-19):** le Fasi 4–10 sono state implementate e verificate con `cargo check --all-targets` prima del riavvio dell'ambiente; la Fase 11 è completata lato codice. Resta obbligatoria la verifica finale su GitHub Actions CI (`build.yml`).

### Fase 4 — Sistema di esecuzione delle abilità

**Stato: IMPLEMENTATA (verificata con `cargo check --all-targets` pre-riavvio; da ri-verificare su CI `build.yml`).**

Implementato il runtime che gestisce attivazione delle abilità, selezione e validazione dei bersagli, distanza e portata, costi delle risorse, tempi di recupero, tempi di lancio e canalizzazioni, interruzioni, abilità passive, attivazioni basate su eventi, prerequisiti, restrizioni di classe, collegamento agli effetti e sottoscrizioni automatiche agli eventi reattivi.

### Fase 5 — Contenuti originali Classic

**Stato: IMPLEMENTATA CON SET BASE RAPPRESENTATIVO (31 abilità totali: 27 di classe + 4 ostili; espansione integrale del catalogo Classic prevista dopo CI verde).**

Inserite in `content/packs/classic_1_12_1.ron` 3 abilità per ciascuna delle 9 classi Classic (27 totali) e 4 abilità ostili per gli archetipi di *The Deadmines*, con 7 aure e 160 effetti validati. Non è ancora presente l'intero spellbook storico di WoW Classic 1.12.1.

### Fase 6 — Talenti e configurazioni

**Stato: IMPLEMENTATA CON SET BASE (27 alberi, 189 talenti — 7 per albero; build Warrior 51 punti validata).**

Implementati `TalentAllocation`, validazione tier/prerequisiti/classi, reset talenti, sblocco abilità, build completa Warrior livello 60 da 51 punti e supporto ad alberi/talenti personalizzati. Tutti i 27 alberi Classic sono presenti con 7 nodi per albero (non ancora tutti i nodi storici completi di Vanilla).

### Fase 7 — Nemici e dungeon

**Stato: IMPLEMENTATA CON SET BASE (`deadmines`, 4 archetipi nemici, fasi boss e difficoltà).**

Implementati `src/content/dungeon.rs`, `src/combat/enemy/abilities.rs`, `src/combat/dungeon/{mod,boss,spawner,lifecycle}.rs`, difficoltà `Normal`/`Heroic`/`Mythic`/`MythicPlus`/`Ascended`, 4 archetipi Defias e boss `edwin_vancleef` con fasi 2 e 3. È incluso il primo dungeon *The Deadmines* (gli altri dungeon Classic andranno aggiunti nei file `.ron`).

### Fase 8 — Equipaggiamento e ricompense

**Stato: IMPLEMENTATA CON SET BASE (3 oggetti e 1 loot table `deadmines_boss`).**

Implementati `src/content/equipment.rs`, `src/combat/equipment/{mod,state,systems}.rs`, inventario, modificatori/affissi, passive su equipaggiamento, restrizioni livello/slot/classe, drop garantiti e filtro difficoltà. Inclusi `cruel_barb`, `defias_rapier`, `vancleef_signet` e `loot.deadmines_boss`.

### Fase 9 — Sistema cooperativo

**Stato: IMPLEMENTATA (verificata con `cargo fmt` + `cargo check --all-targets` Exit 0 pre-riavvio; da testare su CI `build.yml`).**

Implementati i moduli `src/fellowship/{mod,party,synergy,session}.rs` e relativi test (`network_sync_tests`, `party_synergy_tests`), inclusi serializzazione `serde` di classe/razza/build, sinergie di gruppo, sessione e gestione eventi di sincronizzazione.

### Fase 10 — Espansione contenuti

**Stato: IMPLEMENTATA (verificata con `cargo fmt` + `cargo check --all-targets` Exit 0 pre-riavvio; pack `ascended_expansion.ron` ripristinato e validato in Python).**

Implementati multi-pack con dipendenze e priorità (`PackOverridePolicy`, `load_ordered()`, `load_ordered_ron()`), `ClassDefinition`, `SpecializationDefinition`, `FormulaDefinition` (con `evaluate()`), tracking override, controllo `CrossKindOverride`, `ContentPlugin` e reload dinamico transazionale.

### Fase 11 — Rifinitura e ottimizzazione

**Stato: CODICE COMPLETATO — IN ATTESA DI VERIFICA SU GITHUB ACTIONS CI (`build.yml`).**

Completate la pulizia di warning/import/costanti non usati, protezione `#[cfg(test)]` per costanti di gravità usate solo nei test, `#[allow(unused_imports)]` sui `pub use` di facciata, fast-path early-return in `src/fellowship/synergy.rs` e audit statico (179 file `.rs`, max 805 righe, zero commenti `//`). Dopo il riavvio del container `cargo` non è disponibile localmente: la verifica di `cargo fmt`, `cargo check`, `cargo test --release`, `cargo build --release` e avvio headless va eseguita su GitHub Actions.

## 8. CI e checkpoint verificati

### Run #450 — correzione storica di PendingDisplacement

- Run ID: `42356059517`.
- Commit: `aabedbb03cc071857a19370006e6c3bff5ebf734` (`Update movement.rs`).
- Esito: success su controllo preliminare Rust, Linux e Windows.
- Correzione: import di `PendingDisplacement` spostato da `super` a `crate::combat` in `src/player/movement.rs`.
- Run: https://github.com/konakona185-gif/wow-friendship-crawler/actions/runs/42356059517

Le Run 446–448 erano fallite per l'import non risolto; la Run 449 era stata annullata dopo un tentativo intermedio errato. La Run #450 è il checkpoint storico che conferma la correzione.

### Run #522 — CI finale della Fase 3

- Run ID: `42401651307`.
- Commit/SHA: `55e001ec7dc06f5d9bbb3107f3b5ef3f96354b38` (`Update main.rs`).
- Esito finale: **success**.
- Controllo preliminare Rust: success.
- Linux: success, 660 test superati, 0 falliti e avvio headless superato.
- Windows: success, 660 test superati, 0 falliti e avvio headless superato.
- Run: https://github.com/konakona185-gif/wow-friendship-crawler/actions/runs/42401651307

Questa è la CI usata per dichiarare completata la Fase 3. Una CI è verde soltanto quando `conclusion = success` sulla run associata allo SHA esatto. `cancelled`, `failure`, `in_progress` e `pending` non sono esiti verdi.

### Run #536 — prima verifica tecnica della Fase 3.5

- Run ID: `42504899025`.
- Branch: `refactor/src-domain-layout`.
- Commit/SHA testato: `0cfcf2a61fff40500c7f9aac7ebec7c50cae7c77`.
- Evento: `workflow_dispatch`.
- Esito finale: **failure**.
- Il job preliminare Rust è fallito durante `cargo fmt --all -- --check`.
- Errore: `expected item after attributes` in `src/combat/effects/dispatcher/tests/reactive_runtime_tests.rs`, riga 488.
- Causa: una direttiva `#[cfg(test)]` era rimasta orfana dopo lo spostamento della dichiarazione `mod area_tests` nel modulo parent.
- I job di compilazione e test Windows e Linux sono stati saltati perché dipendenti dal controllo preliminare.
- Compilazione, test release e avvio headless non sono stati verificati in questa esecuzione.
- Run: https://github.com/konakona185-gif/wow-friendship-crawler/actions/runs/42504899025

### Correzione successiva alla Run #536

- Correzione applicata: rimossa esclusivamente la direttiva `#[cfg(test)]` orfana da `src/combat/effects/dispatcher/tests/reactive_runtime_tests.rs`.
- La dichiarazione `mod area_tests` rimane nel modulo parent `tests/mod.rs`, già protetto da `#[cfg(test)]`.
- Gli 11 test di `reactive_runtime_tests.rs` e le suite sibling sono stati preservati.
- Commit della correzione: `b69aefcf7efe844d8c9bf32227bf04ec6cfca2ba`.
- Messaggio: `Remove unnecessary lines from reactive_runtime_tests.rs`.
- Il commit modifica esclusivamente `src/combat/effects/dispatcher/tests/reactive_runtime_tests.rs`, rimuovendo la direttiva orfana e la riga vuota finale.
- La modifica è stata verificata leggendo il file aggiornato e confrontando il diff del commit su GitHub.

### Correzioni di visibilità e import emerse durante la compilazione

Durante la verifica sono stati affrontati errori di visibilità e import nei moduli riorganizzati.

Per `summon_lifecycle_system` erano presenti due diagnostiche:
- E0364: re-export non consentito per una funzione con visibilità insufficiente.
- E0603: funzione non accessibile dal modulo chiamante.

La correzione è stata applicata in `src/combat/summon/lifecycle.rs`, portando la visibilità della funzione da `pub(super)` a `pub(in crate::combat)`.

Sono state inoltre corrette le visibilità dei sistemi e gli import necessari nei moduli e nei test interessati. Le correzioni sono state verificate dalla compilazione finale della Run #544.

### Run #544 — CI finale della Fase 3.5

- Run ID: `42587661206`.
- Branch: `refactor/src-domain-layout`.
- Commit/SHA testato: `1a3c5f4d24fd25d599596b1d16a7fc4006d0106b`.
- Evento: `workflow_dispatch`.
- Esito finale: **success**.
- Run: https://github.com/konakona185-gif/wow-friendship-crawler/actions/runs/42587661206

Controllo preliminare Rust:
- Formattazione Rust: superata.
- Installazione dipendenze Linux: superata.
- Controllo statico di tutti i target Rust (`cargo check --all-targets`): superato.

Linux:
- Compilazione: superata.
- Test unitari: superati.
- Test headless: superati.
- Artifact `gioco-linux`: caricato correttamente.

Windows:
- Compilazione: superata.
- Test unitari: superati.
- Test headless: superati.
- Artifact `gioco-windows`: caricato correttamente.

Artifact verificati:
- `gioco-linux`, ID `13661140684`.
- `gioco-windows`, ID `13660802759`.

La Run #544 è il checkpoint conclusivo della Fase 3.5. I controlli configurati dal workflow sono stati completati con esito positivo sullo SHA esatto indicato. Non attribuire alla run un numero di test non riportato dai log.

## 9. Regole operative di sviluppo

### File e modifiche

- Prima di intervenire verificare che il branch attivo sia `refactor/src-domain-layout`.
- Per i file non ancora toccati, confrontare il contenuto completo con la baseline di `main`; per i file già spostati o modificati, recuperare sempre la versione corrente dal branch di refactoring.
- Non ricostruire file dalla memoria o da vecchi messaggi.
- Dopo ogni conferma `fatto`, verificare che la modifica sia presente nel branch di refactoring, non su `main`.
- Per modifiche strutturali o multilinea fornire il file completo aggiornato; se l'utente chiede il file completo, fornirlo integralmente.
- Per modifiche semplici di una sola riga indicare percorso e testo esatto da sostituire.
- Evitare istruzioni ambigue sulla posizione delle modifiche.

### Struttura e qualità

- Nomi di file e directory devono descrivere la responsabilità.
- Ogni spostamento richiede controllo di moduli, import, test, re-export e visibilità.
- Preservare tutte le funzionalità e i test esistenti.
- Non aggiungere commenti al codice (`//` o `#`), salvo attributi Rust necessari.
- Preferire sistemi modulari, riutilizzabili e data-driven; evitare duplicazioni e frammentazioni artificiali.
- Valutare la coesione di ogni file Rust sotto `src/`, inclusi i test, indipendentemente dal numero di righe. La soglia di **1.000 righe fisiche** (comprese righe vuote e commenti) è un limite di attenzione che richiede una valutazione, non il criterio minimo per suddividere.
- Suddividere file di qualunque dimensione quando responsabilità distinte possono essere organizzate in unità coerenti con un vantaggio architetturale concreto. Oltre 1.000 righe la valutazione è obbligatoria; oltre 1.500 righe serve una motivazione tecnica documentata e approvazione esplicita.
- Per i test, raggruppare i casi simili per funzionalità e comportamento e separare i gruppi che verificano responsabilità diverse; mantenere fixture e helper condivisi in moduli comuni ed evitare duplicazioni. Non creare file minuscoli o frammenti senza vantaggio concreto.
- **1.500 righe è il limite eccezionale**: un file oltre tale soglia richiede motivazione tecnica documentata e approvazione esplicita.
- Prima della chiusura della Fase 3.5 eseguire un audit dimensionale completo e registrare tutte le eccezioni.
- I test devono essere suddivisi per aree funzionali; fixture e helper condivisi possono rimanere nel rispettivo `tests/mod.rs`.
- Spiegare le conseguenze delle modifiche alle meccaniche e ottenere approvazione prima di applicarle.

### CI e commit

- Tutti i commit del refactoring devono essere creati su `refactor/src-domain-layout`; `main` non va modificato direttamente durante la Fase 3.5.
- Raggruppare modifiche compatibili prima di avviare nuove verifiche; evitare run intermedie inutili.
- Non è necessario attendere una CI verde per ogni singolo file se è sicuro proseguire.
- Dichiarare una CI superata solo dopo aver verificato l'esito e lo SHA esatto del branch interessato.
- Non confondere il risultato di un commit precedente con quello attuale.
- L'unione in `main` avviene solo tramite Pull Request dopo audit e CI finale verde.

### Continuità

Questa roadmap è la memoria progettuale primaria. Prima di ogni sessione verificare repository, commit, file interessati e CI corrente. Aggiornare la roadmap dopo milestone o cambiamenti architetturali significativi, non dopo ogni commit.

Il documento operativo del refactoring è `.github/workflows/refactoring.md` e va mantenuto sincronizzato durante la Fase 3.5. Dopo la conclusione tecnica della Fase 3.5, le informazioni ancora utili dovranno essere conservate nella roadmap e nel registro di avanzamento prima di un'eventuale eliminazione del documento operativo.

Durante queste sessioni concentrarsi esclusivamente sul progetto WoW, non sul progetto Godot.

## 10. Prossimi passaggi immediati

1. **Caricare su una nuova repository GitHub** (`wow-friendship-crawler`, branch `main`) tutto il contenuto di `wow-friendship-crawler/` **esclusa la cartella `target/`** (già ignorata da `.gitignore`).
2. **Eseguire GitHub Actions (`.github/workflows/build.yml`)** per verificare `cargo fmt --all -- --check`, `cargo check --all-targets`, `cargo test --release`, `cargo build --release` e avvio headless (`CI=true cargo run --release`) su Linux e Windows.
3. Se fallisce solo la formattazione, lanciare manualmente il workflow in **Actions** con `format_rust: true` (ora abilitato sia su `main` sia su `refactor/src-domain-layout`).
4. Correggere eventuali errori di compilazione o test segnalati dai log CI fino al verde completo (baseline Fasi 4–11).
5. Dopo la CI verde, **espandere i contenuti Classic nei file `.ron`** (spellbook completo, nodi completi dei 27 alberi talenti, ulteriori dungeon, boss e loot table) aggiornando i relativi test di conteggio.

*Nota storica:* le Run #522 (Fase 3) e #544 (Fase 3.5) restano documentate nella Sezione 8 come riferimenti storici dello stato precedente al salto Fasi 4–11.

## 11. Posizione dei documenti e fonti di verità

Questa roadmap si trova in:

`.github/workflows/benilla-classic-pipeline-revised-v3.md`

Il piano operativo del refactoring si trova in:

`.github/workflows/refactoring.md`

Entrambi sono collocati nella cartella `.github/workflows/`, insieme al workflow YAML. Non spostarli durante il refactoring dei sorgenti, salvo decisione esplicita.

In caso di discrepanza:

- `main` rappresenta la baseline stabile del progetto e non deve essere modificato direttamente durante la Fase 3.5.
- `refactor/src-domain-layout` è la fonte di verità per lo stato corrente dei lavori di riorganizzazione fino all'integrazione.
- Le decisioni progettuali approvate e registrate qui stabiliscono il comportamento desiderato.
- `refactoring.md` governa la mappatura e l'avanzamento della riorganizzazione strutturale.
- I log CI stabiliscono gli errori effettivamente verificatisi sullo SHA testato.

L'obiettivo è costruire un sistema di gioco modulare, coerente, testabile ed espandibile, con i contenuti Classic come base e senza limiti artificiali alle estensioni future.

---

## 12. Aggiornamento snapshot Fasi 4–11 (2026-12-19)

Su richiesta esplicita dell'utente il codice di `wow-friendship-crawler` è stato completato fino alla **Fase 11** prima del trasferimento su GitHub e della verifica finale su CI (`build.yml`). I dettagli puntuali file-per-file sono registrati in `CODEX_PROGRESS.md` (Sezione 9).

### Riepilogo stato delle fasi

- **Fase 4 (dati base Classic 1.12.1):** completata e inclusa nei pacchetti RON.
- **Fase 5 (abilità Classic 1.12.1 e runtime):** completata — 31 abilità totali (27 di classe + 4 ostili), 7 aure, 160 effetti.
- **Fase 6 (alberi talenti e build):** completata — 27 alberi talenti, 189 talenti (7 per albero), `TalentAllocation`, build Warrior 51 punti validata.
- **Fase 7 (dungeon, archetipi, AI ostile e boss):** completata — `classic_1_12_1:dungeon.deadmines`, 4 archetipi (`defias_cutpurse`, `defias_pillager`, `defias_taskmaster`, `edwin_vancleef` con fasi 2/3), difficoltà `Normal`/`Heroic`/`Mythic`/`MythicPlus`/`Ascended`.
- **Fase 8 (equipaggiamento e loot):** completata — `cruel_barb`, `defias_rapier`, `vancleef_signet`, loot table `loot.deadmines_boss` con filtro difficoltà.
- **Fase 9 (Fellowship cooperativa):** completata — moduli `src/fellowship/{mod,party,synergy,session}.rs` e relativi test; risolti tutti gli errori `serde` e borrow checker e verificati con `cargo fmt` + `cargo check --all-targets` Exit 0 prima del riavvio ambiente.
- **Fase 10 (multi-pack, policy override, classi/spec/formule e reload transazionale):** completata — `PackOverridePolicy`, `priority`, `load_ordered()` / `load_ordered_ron()`, `ClassDefinition`, `SpecializationDefinition`, `FormulaDefinition`, `ContentPlugin` e `reload_content_packs_system`; verificati con `cargo fmt` + `cargo check --all-targets` Exit 0 prima del riavvio ambiente.
- **Fase 11 (pulizia warning, fast-path e audit):** applicate le pulizie su import/costanti/mutabilità non usate, `#[cfg(test)]` per costanti di gravità solo-test, `#[allow(unused_imports)]` sui `pub use` di facciata e fast-path early-return in `src/fellowship/synergy.rs`. **Non ancora ri-verificata con `cargo check`** dopo il riavvio dell'ambiente.

### Stato pacchetti RON e audit statico

Dopo il riavvio dell'ambiente i due file `.ron` erano tornati vuoto (`ascended_expansion.ron`) e alla baseline a 452 righe (`classic_1_12_1.ron`). Entrambi sono stati rigenerati e controllati con parser e validatore cross-reference in Python:

- `content/packs/classic_1_12_1.ron`: 14.169 righe, 10 scuole, 10 attributi, 3 risorse, 5 creature, 160 effetti, 7 aure, 31 abilità, 27 alberi, 189 talenti, 4 archetipi, 1 dungeon, 3 oggetti, 1 loot table.
- `content/packs/ascended_expansion.ron`: 1 override controllato (`classic_1_12_1:effect.heroic_strike` a `base: 180.0`), `school.chronoshadow`, `stat.temporal_haste` (`percentage_fraction`), `resource.paradox`, `class.chronomancer`, `spec.temporal_weaver`, `formula.paradox_bolt_scaling` (valutata `520.0` nello scenario di test).
- Audit statico sorgenti: **179 file `.rs`** (nessuno vuoto, max **805 righe**), **2 file `.ron`**, **0 occorrenze di commenti `//`** (esclusi URL).

### Cosa resta da verificare su GitHub Actions CI

Nel container attuale dopo il riavvio non sono presenti `cargo`, `rustc` o `rustup` (`NO_CARGO`) né la cartella `.git`. Per chiudere definitivamente la verifica della Fase 11 è necessario caricare il progetto su GitHub ed eseguire `build.yml`:

1. `cargo fmt --all -- --check` (eventualmente `cargo fmt --all` sulle piccole modifiche manuali di Fase 11);
2. `cargo check --all-targets`;
3. `cargo test --release`;
4. `cargo build --release`;
5. `CI=true cargo run --release` su Linux e Windows.

