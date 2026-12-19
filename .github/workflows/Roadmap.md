# ROADMAP — WoW Friendship Crawler

**Versione:** 4.1  
**Ultimo aggiornamento:** 19 dicembre 2026  
**Repository:** `konakona185-gif/wow-friendship-crawler-next`  
**Branch di sviluppo:** `main`

---

# 1. Identità del progetto

WoW Friendship Crawler è un Action RPG cooperativo in terza persona, dungeon-focused, ispirato a World of Warcraft Classic e Fellowship.

Non deve essere una ricostruzione del client o del server originale di World of Warcraft.

L'obiettivo è realizzare un gioco autonomo, con sistemi di combattimento, classi, abilità, dungeon, boss, equipaggiamento e progressione ispirati all'esperienza di WoW Classic, ma con un'architettura moderna e predisposta per contenuti originali.

### Principi fondamentali

- Multiplayer cooperativo come priorità progettuale.
- Possibilità di giocare anche in single-player.
- Gameplay in terza persona.
- Dungeon come principale attività di gioco.
- Personaggi inizialmente al livello 60.
- Nessuna campagna di progressione dal livello 1 al 60.
- Nessun sistema di quest open-world come obiettivo principale.
- Raid e relativi contenuti possono essere realizzati come dungeon.
- Architettura predisposta per aggiungere contenuti originali e provenienti da espansioni successive.

# 2. Stack tecnologico e riferimenti

| Componente | Tecnologia |
|---|---|
| Linguaggio | Rust |
| Engine | Bevy 0.18.1 |
| Fisica | Avian3D 0.6 |
| Navigazione | Bevy Landmass |
| Definizioni contenuti | RON |
| Serializzazione | Serde |
| Riferimento gameplay | WoW Classic 1.12.1 |
| Build di riferimento | 5875 |
| Riferimento tecnico | Benilla |

Repository di riferimento Benilla:

`samwhosung/benilla`

Revisione:

`135ce8889217bf268d1dadbbabcba56df80f3108`

**Scala del mondo:** 1 unità di gioco equivale a 1 yard di World of Warcraft.

Il client WoW Classic 1.12.1 disponibile al proprietario del progetto potrà essere utilizzato successivamente per analisi e studio dei dati originali.

# 3. Razze, classi e ruoli

### Razze

- Human
- Dwarf
- Night Elf
- Gnome
- Orc
- Undead
- Tauren
- Troll

### Classi

- Warrior
- Paladin
- Hunter
- Rogue
- Priest
- Shaman
- Mage
- Warlock
- Druid

Le combinazioni razza/classe personalizzate sono consentite. Esempi: Dwarf Shaman e Tauren Paladin.

Non bisogna limitare il sistema alle combinazioni originali di WoW Classic.

### Ruoli

- Tank
- Healer
- DPS

Il ruolo non sostituisce la classe: è una caratteristica della configurazione del personaggio.

Il Druid deve poter ricoprire tutti e tre i ruoli attraverso le proprie configurazioni.

# 4. Difficoltà

Il gioco deve prevedere:

1. Normal
2. Heroic
3. Mythic
4. Mythic+
5. Ascended

Il sistema deve essere predisposto per modificare dinamicamente difficoltà, statistiche, abilità, comportamenti dei nemici e ricompense.

# 5. Architettura e contenuti

L'architettura deve essere data-driven.

Le definizioni di classi, razze, abilità, talenti, effetti, statistiche, risorse, nemici, dungeon, oggetti e altri contenuti devono poter essere estese senza dover riscrivere il runtime.

RON e Serde sono il sistema di riferimento per le definizioni dei contenuti.

Non limitare preventivamente il progetto ai soli contenuti Classic: la struttura deve permettere di aggiungere successivamente contenuti di espansioni successive e contenuti originali.

# 6. Stato del repository

Snapshot di riferimento del 19 dicembre 2026:

- 190 file complessivi.
- 179 file Rust.
- 2 pack RON.
- 78 file Rust dedicati ai test.
- CI Run #26 precedentemente verificata verde.

Questi numeri sono uno snapshot storico, non un vincolo architetturale.

### Sistemi già presenti

Il repository contiene già una base tecnica articolata:

- Movimento in terza persona.
- Telecamera e collisioni.
- Navigazione e integrazione con il mondo.
- Definizione dei personaggi.
- Statistiche, salute e risorse.
- Sistema di danno e mitigazione.
- Abilità, cooldown, costi, cast e channel.
- Targeting e interruzioni.
- Effetti, aure e threat.
- Intelligenza artificiale dei nemici.
- Aggro, targeting e comportamenti dei nemici.
- Infrastruttura per boss encounter.
- Sistema dungeon e lifecycle delle sessioni.
- Talenti e prerequisiti.
- Equipaggiamento, inventario e loot.
- Summon.
- Strutture per fellowship, membri e stato delle sessioni.

La presenza di questi sistemi non significa necessariamente che siano già collegati in un'esperienza end-to-end giocabile.

### Stato iniziale del gameplay

Il setup di riferimento in `src/main.rs` crea un personaggio Human Warrior di livello 60, alcuni nemici di prova, una telecamera e primitive di test.

Il primo obiettivo è trasformare questa base tecnica in un'esperienza realmente giocabile.

# 7. Stato dei contenuti RON

### Classic 1.12.1

Il pack Classic contiene attualmente:

- 10 scuole di danno.
- 10 attributi.
- 3 risorse.
- 5 creature.
- 160 effetti.
- 7 aure.
- 31 abilità.
- 27 alberi dei talenti, con 7 nodi ciascuno.
- 4 archetipi nemici.
- 1 dungeon: Deadmines.
- 3 oggetti.
- 1 loot table.

### Ascended

Il pack Ascended contiene una base di contenuti aggiuntivi, tra cui:

- Chronoshadow.
- Chronomancer.
- Temporal Weaver.
- Paradox Bolt.
- Override di abilità Classic.

Il caricamento automatico del pack Ascended non è ancora garantito: il sistema di caricamento predefinito attualmente utilizza il pack Classic.

L'implementazione dovrà completare il supporto ai pack multipli e alla loro gestione.

# 8. Regole di combattimento già stabilite

Le seguenti decisioni sono vincoli di gameplay da preservare.

### Salute e risorse

- HealthPool è il sistema autorevole per la salute.
- CombatStats rimane legacy e non deve diventare una seconda fonte di verità.

### Scuole di danno

Scuole base:

- Physical
- Holy
- Shadow
- Nature
- Frost
- Arcane
- Fire

Le mitigazioni dei danni compositi utilizzano la componente di mitigazione più alta, non la somma delle componenti.

Per danni fisici e magici combinati, il sistema confronta armor e resistance.

Physical + Nature e Nature + Physical rappresentano Stormstrike.

Il pack Classic prevede le combinazioni:

- Shadowfrost: Shadow + Frost.
- Entropy: Fire + Shadow.
- Frostfire: Frost + Fire.

Non aggiungere nuove combinazioni al pack Classic senza approvazione.

### Mitigazione

Formula armor:

`armor / (armor + 85 * attacker_level + 400)`

Cap massimo armor: 75%.

Formula resistance:

`min(0.75, max(resistance, 0) / (max(attacker_level, 20) * 5) * 0.75)`

È prevista anche `holy_resistance`.

### Aure ed effetti

- Pandemic: carryover del 30%.
- Corruption: una singola applicazione rinnovabile.
- Deadly Poison: massimo 5 stack.
- Gli effetti reattivi vengono elaborati nel successivo Update.
- La threat deve mantenere il comportamento signed previsto dal sistema.
- La faction dei summon deriva dal team del proprietario, non da Alliance/Horde.

Queste regole non devono essere modificate arbitrariamente.

# 9. Roadmap di sviluppo

Le seguenti fasi descrivono lo sviluppo effettivo del gioco. Non rappresentano una sequenza di refactoring o preparazione tecnica.

Le fasi possono essere affrontate in modo incrementale, mantenendo le dipendenze architetturali necessarie.

## Fase 1 — Vertical Slice giocabile

**Priorità massima.**

Trasformare l'attuale setup di test in una prima esperienza di gioco completa.

Obiettivi:

- Avvio del gioco e caricamento del personaggio.
- Controllo completo del personaggio in terza persona.
- Movimento, rotazione e telecamera.
- Interazione con il mondo.
- Nemici realmente combattibili.
- Sistema di combattimento collegato al gameplay.
- Salute, risorse, danni e morte.
- Abilità utilizzabili durante il combattimento.
- Prima interfaccia di gioco.
- Primo incontro dungeon completabile.
- Vittoria, sconfitta e ripristino della sessione.

La vertical slice deve dimostrare che i sistemi esistenti possono funzionare insieme.

## Fase 2 — Multiplayer cooperativo

**Priorità massima e progettazione da avviare fin dalle prime fasi.**

Obiettivi:

- Architettura client-server.
- Connessione tra giocatori.
- Creazione e gestione delle sessioni.
- Creazione dei gruppi.
- Sincronizzazione dei personaggi.
- Sincronizzazione del movimento.
- Sincronizzazione delle azioni di combattimento.
- Autorità sulle azioni di gioco.
- Gestione di disconnessioni e riconnessioni.
- Gestione della sessione in caso di uscita di un giocatore.
- Possibilità di giocare da soli.
- Supporto a gruppi cooperativi.

Il multiplayer non deve essere aggiunto come semplice estensione finale: deve essere considerato nelle decisioni architetturali sin dall'inizio.

## Fase 3 — Classi e combattimento completo

Obiettivi:

- Implementazione effettiva delle nove classi.
- Abilità attive e passive.
- Risorse specifiche delle classi.
- Cooldown e costi.
- Cast e channel.
- Interruzioni.
- Effetti periodici.
- Aure.
- Buff e debuff.
- Danni e cure.
- Minacce e aggro.
- Ruoli Tank, Healer e DPS.
- Supporto alle configurazioni e alle specializzazioni.
- Interazioni tra abilità e talenti.

Il sistema deve permettere l'aggiunta di nuove abilità tramite contenuti data-driven.

## Fase 4 — Dungeon, nemici e boss

Obiettivi:

- Sistema completo di dungeon.
- Spawn e gestione dei nemici.
- Archetipi e comportamenti AI.
- Aggro e threat.
- Pattugliamenti e leash.
- Incontri con boss.
- Fasi dei boss.
- Abilità speciali dei boss.
- Trigger e condizioni degli encounter.
- Reset e completamento dei dungeon.
- Progressione degli incontri.
- Ricompense finali.

I dungeon devono essere strutturati per supportare le diverse difficoltà.

## Fase 5 — Equipaggiamento, inventario e loot

Obiettivi:

- Inventario funzionante.
- Equipaggiamento.
- Slot e tipologie di oggetti.
- Statistiche degli oggetti.
- Oggetti specifici delle classi.
- Drop dei nemici.
- Loot table.
- Distribuzione del loot in gruppo.
- Ricompense dei boss.
- Confronto tra oggetti.
- Gestione dell'equipaggiamento durante le sessioni.

## Fase 6 — Talenti e configurazioni

Obiettivi:

- Alberi dei talenti completi.
- Punti talento.
- Prerequisiti.
- Limiti e budget.
- Reset dei talenti.
- Configurazioni salvabili.
- Specializzazioni.
- Sinergie tra abilità e talenti.
- Supporto a configurazioni originali.

Le configurazioni devono poter essere estese attraverso i dati, senza imporre vincoli esclusivi a WoW Classic.

## Fase 7 — UI e UX

Obiettivi:

- Creazione e selezione del personaggio.
- Interfaccia di gruppo.
- Barre della salute e delle risorse.
- Barre delle abilità.
- Cooldown visibili.
- Target frame.
- Nemici e boss frame.
- Inventario.
- Equipaggiamento.
- Talenti.
- Dungeon finder o sistema equivalente, se previsto dal design.
- Interfaccia delle sessioni multiplayer.
- Menu e impostazioni.

## Fase 8 — Espansione dei contenuti Classic

Obiettivi:

- Ampliare il catalogo delle abilità.
- Completare i talenti delle classi.
- Ampliare il catalogo degli oggetti.
- Ampliare i nemici e gli archetipi.
- Implementare ulteriori dungeon.
- Implementare contenuti raid come dungeon.
- Ampliare le loot table.
- Completare le meccaniche caratteristiche dei contenuti Classic.

L'obiettivo è rendere il gioco sufficientemente ricco da offrire una vera esperienza dungeon-based.

## Fase 9 — Difficoltà e bilanciamento

Obiettivi:

- Normal.
- Heroic.
- Mythic.
- Mythic+.
- Ascended.
- Scaling dei nemici.
- Modificatori degli encounter.
- Modificatori delle abilità.
- Ricompense specifiche.
- Bilanciamento delle classi.
- Bilanciamento dei ruoli.
- Bilanciamento dei gruppi.
- Progressione della difficoltà.

Le difficoltà devono essere supportate dal sistema dati e non da duplicazioni manuali dei contenuti.

## Fase 10 — Mondo, asset e presentazione visiva

Obiettivi:

- Ambientazioni dungeon.
- Modelli dei personaggi.
- Modelli dei nemici.
- Animazioni.
- Animazioni di combattimento.
- Effetti visivi.
- Particellari.
- Illuminazione.
- Materiali.
- Audio-visivi degli encounter.
- Ottimizzazione del rendering.

## Fase 11 — Audio, rifinitura e qualità

Obiettivi:

- Effetti sonori.
- Musiche.
- Audio delle abilità.
- Audio degli encounter.
- Feedback delle azioni.
- Miglioramenti dell'esperienza utente.
- Ottimizzazione delle prestazioni.
- Stabilità multiplayer.
- Rifinitura generale.
- Preparazione a distribuzione e aggiornamenti.

# 10. Strategia di implementazione

Lo sviluppo deve essere orientato alla realizzazione concreta del gioco.

### Regole principali

1. Dare priorità alle funzionalità di gioco rispetto alla preparazione teorica.
2. Riutilizzare e completare i sistemi già presenti nel repository.
3. Collegare i sistemi esistenti invece di creare implementazioni parallele.
4. Integrare il multiplayer nelle scelte architetturali fin dall'inizio.
5. Evitare refactoring preventivi che non siano necessari all'implementazione.
6. Non riscrivere componenti funzionanti senza una ragione tecnica concreta.
7. Non introdurre funzionalità non approvate che cambino il design del gioco.
8. Non limitare il sistema alle sole meccaniche originali di WoW Classic quando l'architettura deve supportare contenuti futuri.
9. Mantenere separati i dati dei contenuti e la logica runtime.
10. Dare priorità a una prima esperienza giocabile completa.

# 11. Regole operative per Google AI Studio

Questa sezione ha priorità sulle eventuali istruzioni operative precedenti presenti in documenti storici.

## 11.1 Obiettivo principale

Google AI Studio deve concentrarsi sull'implementazione delle funzionalità previste dalla roadmap.

Non deve trasformare il lavoro in un'attività di manutenzione preventiva del repository.

Deve analizzare il codice esistente, comprendere le dipendenze e implementare le funzionalità richieste utilizzando l'architettura già disponibile quando possibile.

## 11.2 Nessun refactoring preventivo per la dimensione dei file

La dimensione dei file non costituisce un vincolo rigido.

- Non dividere file soltanto perché superano 1.000 righe.
- Non creare nuovi moduli esclusivamente per ridurre il numero di righe.
- Non effettuare refactoring strutturali preventivi.
- Non rinominare o spostare file senza una motivazione tecnica concreta.
- È consentito mantenere file di grandi dimensioni quando la loro struttura è ancora ragionevole.
- Quando una modifica richiede una separazione logica reale, è possibile organizzare il codice in più file.

La priorità è la correttezza dell'implementazione e la coerenza architetturale, non il rispetto di un limite numerico.

## 11.3 Nessuna verifica CI durante l'implementazione

**Google AI Studio non deve interrompere il lavoro per occuparsi delle CI.**

Durante l'implementazione:

- Non deve avviare workflow CI come attività di verifica periodica.
- Non deve richiedere che Linux e Windows siano verdi prima di procedere.
- Non deve fermarsi per correggere immediatamente ogni errore di compilazione.
- Non deve trasformare il lavoro in una sequenza di correzioni CI.
- Non deve chiedere autorizzazione per proseguire a causa di errori CI.
- Non deve dedicare fasi della roadmap alla manutenzione dei workflow.

Gli eventuali errori di compilazione, test o CI verranno analizzati e risolti successivamente, dopo il completamento dell'implementazione pianificata.

**Questa regola non autorizza a ignorare deliberatamente la correttezza del codice:** significa soltanto che la verifica e la correzione complessiva verranno affrontate in una fase successiva.

## 11.4 Preservazione del progetto

- Non eliminare test per far apparire funzionante un sistema.
- Non rimuovere funzionalità esistenti senza una ragione documentata.
- Non sostituire sistemi funzionanti con implementazioni incomplete.
- Non modificare meccaniche già stabilite senza autorizzazione.
- Non inventare contenuti o regole di gioco che contraddicano questa roadmap.
- Non introdurre dipendenze inutili.
- Non duplicare sistemi già disponibili.
- Non modificare arbitrariamente la struttura dei pack RON.

## 11.5 Analisi prima dell'implementazione

Prima di ogni gruppo significativo di modifiche:

1. Analizzare i file coinvolti.
2. Individuare i sistemi già esistenti.
3. Comprendere le dipendenze.
4. Individuare le funzionalità mancanti.
5. Implementare la soluzione utilizzando il codice esistente quando possibile.

Non è necessario produrre lunghi report di analisi prima di ogni modifica: l'obiettivo è procedere concretamente con lo sviluppo.

## 11.6 Modifiche al repository

Google AI Studio deve preparare modifiche coerenti con il branch di lavoro autorizzato.

Non deve effettuare autonomamente:

- Push non autorizzati.
- Merge non autorizzati.
- Eliminazioni massive di file.
- Modifiche distruttive non concordate.

Le modifiche devono rimanere verificabili e comprensibili.

# 12. Verifica complessiva dopo l'implementazione

La verifica tecnica completa verrà affrontata dopo il completamento del lavoro previsto.

In questa fase verranno analizzati:

- Errori di compilazione.
- Errori di dipendenze e tipi.
- Test unitari falliti.
- Test di integrazione falliti.
- Test headless.
- Problemi multipiattaforma.
- Problemi di integrazione tra sistemi.
- Problemi di gameplay.
- Problemi di sincronizzazione multiplayer.

La correzione degli errori deve preservare le funzionalità previste e i test esistenti.

Non si devono eliminare test o ridurre artificialmente la copertura per ottenere un risultato verde.

Il completamento di una fase di sviluppo e la verifica tecnica complessiva sono due attività distinte.

# 13. Criteri di completamento

Una fase può essere considerata implementata quando le funzionalità previste sono state sviluppate.

Una fase può essere considerata verificata quando le sue funzionalità sono state controllate e i problemi individuati sono stati risolti.

Una fase può essere considerata completata quando sono soddisfatti entrambi i criteri.

La presenza di codice non ancora verificato non deve bloccare automaticamente l'avanzamento delle attività di implementazione successive.

# 14. Fonti di verità

In caso di incongruenze, utilizzare il seguente ordine:

1. Questa roadmap.
2. Codice sorgente attualmente presente nel repository.
3. Test esistenti, come documentazione del comportamento atteso.
4. Definizioni dei pack RON.
5. Documentazione storica, soltanto come riferimento.

Le decisioni progettuali esplicitamente stabilite in questa roadmap non devono essere sostituite da supposizioni.

---

# 15. Primo obiettivo operativo

**Realizzare una prima esperienza di gioco realmente funzionante, costruendo sopra i sistemi già presenti nel repository.**

Il lavoro deve procedere verso un gioco concreto, con combattimento, personaggi, nemici, dungeon e multiplayer cooperativo.

Non dedicare il progetto a refactoring preventivi, controlli CI continui o preparazioni tecniche che non producano funzionalità effettive.

La priorità è costruire il gioco.
