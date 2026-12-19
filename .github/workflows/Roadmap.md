# ROADMAP — WoW Friendship Crawler

**Versione:** 4.2  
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

https://github.com/samwhosung/benilla

Revisione:

`135ce8889217bf268d1dadbbabcba56df80f3108`

**Scala del mondo:** 1 unità di gioco equivale a 1 yard di World of Warcraft.

Il client WoW Classic 1.12.1 disponibile al proprietario del progetto potrà essere utilizzato per analisi e studio dei dati originali.

### 2.1 Versione di riferimento obbligatoria

La versione originale di riferimento è World of Warcraft Classic 1.12.1, build 5875.

Non confondere questa versione con:

- WoW Classic moderno.
- Classic Era aggiornato.
- Season of Discovery.
- Burning Crusade.
- Wrath of the Lich King.
- Versioni Retail.
- Database e progetti emulator destinati a build differenti.

Eventuali informazioni provenienti da versioni successive possono essere utilizzate soltanto quando il contenuto è destinato a un pack successivo, a un override o a una meccanica originale.

La versione di provenienza deve essere identificabile.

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

### 5.1 Separazione tra dati e runtime

- I dati descrivono i contenuti.
- Il runtime implementa i comportamenti generali.
- Le abilità devono poter essere definite attraverso i dati quando supportate dall'architettura.
- I talenti devono essere estendibili senza riscrivere il sistema.
- I nemici devono poter utilizzare archetipi e configurazioni dati.
- I dungeon devono poter descrivere encounter, spawn, boss e ricompense.
- Gli oggetti devono poter definire statistiche, slot, requisiti ed effetti.
- Le difficoltà devono poter modificare i parametri senza duplicare manualmente ogni contenuto.

Non creare sistemi paralleli quando il repository possiede già un'implementazione riutilizzabile.

# 6. Stato del repository

Snapshot di riferimento del 19 dicembre 2026:

- 190 file complessivi.
- 179 file Rust.
- 2 pack RON.
- 78 file Rust dedicati ai test.
- CI Run #33 completata con successo.

### 6.1 Baseline CI

<badge color="success">Run #33 — Success</badge>

**Ultima esecuzione verificata:** GitHub Actions Run #33.

Commit:

`8281a730cc09455f3318f785c066fc78bf6b79ca`

Risultato: `success`.

Link:

https://github.com/konakona185-gif/wow-friendship-crawler-next/actions/runs/50494959143

Questa è la baseline tecnica di riferimento prima dell'avvio della nuova fase di sviluppo.

La numerazione #33 identifica l'ultima esecuzione verificata al momento della stesura di questa roadmap. Non presumere l'esistenza di una Run #34.

Non avviare CI durante l'implementazione delle fasi, secondo le regole della sezione 11.

### 6.2 Sistemi già presenti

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

### 6.3 Stato iniziale del gameplay

Il setup di riferimento in `src/main.rs` crea un personaggio Human Warrior di livello 60, alcuni nemici di prova, una telecamera e primitive di test.

Il primo obiettivo è trasformare questa base tecnica in un'esperienza realmente giocabile.

# 7. Stato dei contenuti RON

### 7.1 Classic 1.12.1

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

Questi numeri rappresentano lo stato attuale del pack e non costituiscono un limite.

### 7.2 Ascended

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

### 8.1 Salute e risorse

- HealthPool è il sistema autorevole per la salute.
- CombatStats rimane legacy e non deve diventare una seconda fonte di verità.

### 8.2 Scuole di danno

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

### 8.3 Mitigazione

Formula armor:

`armor / (armor + 85 * attacker_level + 400)`

Cap massimo armor: 75%.

Formula resistance:

`min(0.75, max(resistance, 0) / (max(attacker_level, 20) * 5) * 0.75)`

È prevista anche `holy_resistance`.

### 8.4 Aure ed effetti

- Pandemic: carryover del 30%.
- Corruption: una singola applicazione rinnovabile.
- Deadly Poison: massimo 5 stack.
- Gli effetti reattivi vengono elaborati nel successivo Update.
- La threat deve mantenere il comportamento signed previsto dal sistema.
- La faction dei summon deriva dal team del proprietario, non da Alliance/Horde.

Queste regole non devono essere modificate arbitrariamente.

# 9. Fonti dei dati, ricerca e acquisizione dei contenuti

Questa sezione stabilisce da dove Google AI Studio deve reperire le informazioni necessarie per sviluppare il gioco.

**È obbligatorio consultare le fonti indicate prima di inventare o definire arbitrariamente contenuti che possono essere ricavati da fonti attendibili.**

L'obiettivo è recuperare dati originali, verificare i comportamenti e trasformare le informazioni utili nei contenuti del nostro progetto.

Non è necessario ricostruire un server WoW originale.

## 9.1 Gerarchia generale delle fonti

Le fonti devono essere valutate in base alla categoria di informazione.

### Fonte 1 — Client originale WoW Classic 1.12.1.5875

Il client originale disponibile al proprietario del progetto è il riferimento primario per i dati contenuti negli archivi originali.

Quando accessibile, analizzare:

- Archivi MPQ.
- Tabelle DBC.
- Spell e abilità.
- Talenti e alberi delle classi.
- Creature e relativi modelli.
- Oggetti e relative definizioni.
- Mappe e informazioni geografiche.
- Texture e materiali.
- Modelli M2.
- Oggetti ambientali WMO.
- Terreno ADT.
- Animazioni e relativi dati.
- Icone.
- Informazioni visive.
- Suoni e altri riferimenti agli asset.

Non assumere che ogni informazione di gameplay sia contenuta nei DBC.

Alcuni comportamenti dipendono dal server e devono essere verificati separatamente.

Build obbligatoria di riferimento: `1.12.1.5875`.

Non utilizzare automaticamente dati di client successivi.

### Fonte 2 — CMaNGOS Classic

Repository:

https://github.com/cmangos/mangos-classic

Utilizzo:

- Studio delle meccaniche server-side.
- Gestione delle spell.
- Gestione delle creature.
- Comportamenti AI.
- Aggro e threat.
- Cooldown e risorse.
- Effetti e aure.
- Gestione degli encounter.
- Comportamenti delle classi.
- Regole di combattimento.
- Logiche di gioco non direttamente ricavabili dal client.

CMaNGOS è un riferimento tecnico e comportamentale.

Non copiare la sua architettura nel nostro progetto: comprendere le regole e implementarle nel runtime Rust/Bevy.

### Fonte 3 — CMaNGOS Classic-DB

Repository:

https://github.com/cmangos/classic-db

Utilizzo principale:

- Creature.
- NPC.
- Spawn.
- Oggetti.
- Statistiche.
- Spell e relativi riferimenti.
- Dungeon.
- GameObject.
- Loot table.
- Drop rate.
- Informazioni sui boss.
- Collegamenti tra contenuti.
- Dati ambientali e di popolamento del mondo.

Verificare la compatibilità della versione del database con il client 1.12.1.5875.

Non assumere che tutti i record siano completi o perfettamente corretti.

### Fonte 4 — VMaNGOS

Repository:

https://github.com/vmangos/core

Utilizzo:

- Verifica del comportamento delle classi.
- Verifica delle spell.
- Meccaniche di combattimento.
- Script dei boss.
- AI delle creature.
- Comportamenti dei dungeon.
- Effetti periodici.
- Aura e buff.
- Gestione delle risorse.
- Regole di threat.
- Progressione e differenze delle meccaniche Vanilla.

VMaNGOS deve essere utilizzato come fonte indipendente di confronto con CMaNGOS.

Quando i due progetti presentano comportamenti differenti, verificare se la differenza dipende dalla versione, da una correzione, da una scelta di implementazione o da una meccanica non documentata.

Non scegliere automaticamente una delle due implementazioni senza analisi.

### Fonte 5 — Benilla

Repository:

https://github.com/samwhosung/benilla

Revisione:

`135ce8889217bf268d1dadbbabcba56df80f3108`

Utilizzo:

- Studio dell'integrazione con il mondo.
- Organizzazione dei dati geografici.
- Riferimenti tecnici per mappe e ambientazioni.
- Studio delle informazioni necessarie per costruire ambienti compatibili con il nostro motore.

Benilla è un riferimento tecnico per il mondo e l'integrazione ambientale.

Non è la fonte primaria per le meccaniche di classe, le abilità o il comportamento dei boss.

### Fonte 6 — Strumenti e librerie di analisi

Consultare, quando necessario:

- https://github.com/wowemulation-dev/warcraft-rs
- https://github.com/WowDevTools/libwarcraft
- https://github.com/WowDevTools/WDBXEditor

Questi strumenti possono essere utilizzati per leggere, analizzare o convertire formati del client.

Verificare concretamente il supporto alla build 1.12.1.5875 prima di considerarli affidabili.

Non assumere che il supporto dichiarato a un formato garantisca la corretta estrazione di ogni variante.

### Fonte 7 — Documentazione tecnica e community

Quando necessario, utilizzare:

- Documentazione tecnica dei formati DBC, MPQ, M2, BLP, WMO, ADT e WDT.
- Documentazione tecnica della community WoWDev.
- Database storici specifici per WoW Vanilla 1.12.1.
- Documentazione e analisi delle meccaniche originali.
- Discussioni tecniche che contengano informazioni verificabili.

Le discussioni della community non devono essere considerate automaticamente fonti definitive.

Verificare le informazioni importanti attraverso dati, codice o fonti indipendenti.

## 9.2 Fonti specifiche per categoria

Utilizzare questa mappatura per sapere dove cercare.

| Categoria | Fonti prioritarie |
|---|---|
| Classi | Client DBC, CMaNGOS, VMaNGOS |
| Razze | Client DBC, dati originali e documentazione Classic |
| Abilità | Client DBC, CMaNGOS, VMaNGOS |
| Spell rank | Client DBC, database Classic |
| Costi e risorse | Client DBC, CMaNGOS, VMaNGOS |
| Cooldown | Dati originali e implementazioni server-side |
| Cast e channel | Client DBC, CMaNGOS, VMaNGOS |
| Effetti | Client DBC, CMaNGOS, VMaNGOS |
| Aure e buff | Client DBC, CMaNGOS, VMaNGOS |
| Debuff e DoT | Client DBC, CMaNGOS, VMaNGOS |
| Talenti | Client DBC, Classic-DB, CMaNGOS |
| Prerequisiti talenti | DBC e database Classic |
| Statistiche | Client DBC, database Classic e formule server-side |
| Creature | Classic-DB, client DBC e CMaNGOS |
| NPC | Classic-DB e client originale |
| Nemici | Classic-DB, CMaNGOS e VMaNGOS |
| AI | CMaNGOS e VMaNGOS |
| Aggro e threat | CMaNGOS e VMaNGOS |
| Boss | Classic-DB, script CMaNGOS, VMaNGOS |
| Boss phases | Script degli encounter e documentazione Classic |
| Dungeon | Database Classic, mappe del client e script server-side |
| Raid | Database Classic, mappe e script degli encounter |
| Oggetti | Client DBC e Classic-DB |
| Equipaggiamento | Client DBC e Classic-DB |
| Set e bonus | Database Classic e dati originali |
| Loot table | Classic-DB e dati server-side |
| Drop rate | Classic-DB e fonti di riferimento verificabili |
| GameObject | Classic-DB e client originale |
| Mappe | Client MPQ, DBC, ADT, WDT e Benilla |
| Texture e materiali | Asset originali come riferimento |
| Modelli | Asset originali come riferimento |
| Animazioni | Asset originali come riferimento |
| Audio | Asset originali come riferimento |

## 9.3 Abilità e spell

Per ogni abilità recuperare, quando disponibile:

- Nome originale.
- Identificativo originale.
- Classe associata.
- Rank.
- Livello di apprendimento.
- Costo e tipo di risorsa.
- Cooldown.
- Tempo di cast.
- Channel.
- Gittata.
- Bersaglio.
- Scuola di danno.
- Effetti.
- Durata.
- Tick periodici.
- Coefficienti.
- Requisiti.
- Condizioni di utilizzo.
- Interazioni con altre abilità.
- Eventuali differenze tra rank.

Non appiattire tutti i rank in una sola abilità senza verificare il loro comportamento.

Il progetto parte dal livello 60 e deve privilegiare il rank massimo utile, ma i rank inferiori devono poter essere mantenuti quando hanno una funzione specifica.

Non inventare coefficienti, tempi, costi o valori mancanti.

## 9.4 Talenti e specializzazioni

Per ogni albero e talento recuperare:

- Classe.
- Albero di appartenenza.
- Nome.
- Identificativo.
- Posizione nell'albero.
- Numero massimo di punti.
- Punti richiesti nei livelli precedenti.
- Prerequisiti.
- Effetto per ogni punto.
- Modifiche alle abilità.
- Modifiche alle statistiche.
- Sinergie.
- Eventuali interazioni con altri talenti.

Verificare le informazioni con il client e le fonti server-side.

Non ricostruire gli alberi basandosi soltanto su immagini o guide non verificate.

Le configurazioni personalizzate del nostro gioco devono rimanere possibili.

## 9.5 Creature e nemici

Per ogni creatura o nemico recuperare, quando disponibile:

- Identificativo.
- Nome.
- Livello.
- Livello minimo e massimo.
- Tipo.
- Fazione.
- Statistiche.
- Salute.
- Armatura.
- Resistenze.
- Abilità.
- Danni.
- Portata degli attacchi.
- Velocità.
- Comportamento AI.
- Aggro.
- Threat.
- Pattugliamento.
- Leash.
- Reazioni.
- Immunità.
- Resistenze.
- Loot.
- Spawn.
- Collegamenti con dungeon ed encounter.

Distinguere le creature originali dalle varianti e dai boss.

Non creare un nemico generico quando esistono dati attendibili sulla creatura originale.

## 9.6 Boss e encounter

Per ogni boss recuperare, quando possibile:

- Identificativo e nome.
- Dungeon o raid di appartenenza.
- Statistiche.
- Abilità.
- Cooldown.
- Fasi.
- Trigger delle fasi.
- Condizioni di transizione.
- Bersagli prioritari.
- Meccaniche speciali.
- Evocazioni.
- Adds.
- Eventi periodici.
- Posizionamento.
- Condizioni di vittoria.
- Condizioni di reset.
- Ricompense.
- Loot table.

Studiare gli script degli encounter nelle fonti server-side.

Non limitarsi a copiare le statistiche del boss: è necessario comprenderne le meccaniche.

Le meccaniche originali devono essere adattate al combattimento in terza persona e al sistema cooperativo del nostro gioco, senza perdere la loro identità.

## 9.7 Dungeon e raid

Per ogni dungeon recuperare:

- Nome e identificativo.
- Mappa.
- Dimensioni e coordinate.
- Ingressi e uscite.
- Percorsi.
- Aree.
- Creature.
- Spawn.
- Pattugliamenti.
- Boss.
- Encounter.
- Trigger.
- GameObject.
- Porte e interazioni.
- Condizioni di completamento.
- Condizioni di reset.
- Ricompense.
- Loot.

Per i raid, utilizzare le stesse regole.

I contenuti raid possono essere adattati al formato dungeon del nostro gioco.

Non limitarsi a creare ambientazioni vuote: i dungeon devono contenere incontri, nemici, progressione e ricompense.

## 9.8 Oggetti, equipaggiamento e loot

Per ogni oggetto recuperare, quando disponibile:

- Identificativo.
- Nome.
- Rarità.
- Tipologia.
- Slot.
- Livello richiesto.
- Classe e requisiti.
- Statistiche.
- Bonus.
- Effetti.
- Set.
- Fonte di ottenimento.
- Prezzo, se pertinente.
- Loot table.
- Drop rate.

Verificare le relazioni tra boss, creature, dungeon e oggetti.

Non inventare drop rate o probabilità quando non esistono informazioni attendibili.

## 9.9 Mappe e asset

Per le mappe e gli ambienti, studiare:

- Struttura geografica.
- Coordinate.
- Terreno.
- Disposizione delle aree.
- Oggetti ambientali.
- Modelli.
- Collisioni, quando ricavabili.
- Riferimenti visivi.
- Percorsi e collegamenti.

Gli asset originali possono essere studiati come riferimento tecnico e visivo.

Non presumere che i file estratti dal client siano liberamente redistribuibili.

## 9.10 Informazioni mancanti

Quando un dato non è disponibile:

1. Cercare nel client originale.
2. Consultare CMaNGOS.
3. Consultare VMaNGOS.
4. Confrontare database Classic indipendenti.
5. Consultare documentazione tecnica attendibile.
6. Registrare ciò che è stato verificato e ciò che rimane incerto.

Non inventare valori numerici, percentuali, probabilità, tempi, statistiche o comportamenti per riempire i dati mancanti.

Se un comportamento non è verificabile, indicarlo come non verificato.

Se il gioco necessita comunque di un comportamento provvisorio per proseguire, identificarlo chiaramente come scelta progettuale temporanea e non come ricostruzione fedele di Classic.

## 9.11 Differenze tra fonti

Le fonti potrebbero non essere perfettamente concordi.

Distinguere:

- Differenze tra patch.
- Differenze tra build.
- Differenze tra implementazioni server-side.
- Correzioni introdotte nel tempo.
- Errori nei database.
- Comportamenti custom dei progetti di riferimento.
- Informazioni incomplete o non verificate.

Per la versione Classic, la build 1.12.1.5875 rimane il riferimento.

Una fonte riferita a una versione successiva non può sovrascrivere automaticamente un dato Classic.

Quando non è possibile stabilire quale comportamento sia corretto, mantenere la questione documentata e non introdurre modifiche arbitrarie alle meccaniche già stabilite.

## 9.12 Tracciabilità delle informazioni

Ogni gruppo significativo di contenuti acquisiti deve mantenere informazioni sufficienti a ricostruirne la provenienza.

Quando possibile, registrare:

- Nome del contenuto.
- Identificativo originale.
- Categoria.
- Versione e build di riferimento.
- Fonte utilizzata.
- Repository e revisione consultata, se applicabile.
- Tabella o file di origine.
- Identificativo del record originale.
- Eventuali fonti di confronto.
- Differenze riscontrate.
- Livello di verifica.
- Eventuali adattamenti necessari per il nostro gioco.

Non è obbligatorio inserire tutti questi metadati direttamente nel file RON se il modello dati attuale non li supporta.

È possibile utilizzare documentazione o manifest separati per la provenienza.

Non modificare inutilmente lo schema dei contenuti soltanto per introdurre metadati.

## 9.13 Conversione nel formato del progetto

Le informazioni recuperate non devono essere copiate indiscriminatamente nel codice Rust.

Il processo deve essere:

1. Reperimento del dato originale.
2. Verifica della versione.
3. Normalizzazione.
4. Identificazione dei riferimenti.
5. Conversione nel modello dati del progetto.
6. Serializzazione RON.
7. Validazione attraverso il loader esistente.
8. Collegamento con il runtime.
9. Verifica del comportamento nel gioco.

Le definizioni devono rimanere data-driven.

Il codice Rust deve implementare le regole e i sistemi generali, mentre i file RON devono contenere le definizioni dei singoli contenuti quando l'architettura lo consente.

Non creare una seconda fonte di verità per dati già presenti nei pack.

## 9.14 Separazione tra Classic e contenuti originali

Ogni contenuto deve essere riconoscibile come appartenente a una delle seguenti categorie:

- Classic 1.12.1.
- Contenuto proveniente da espansioni successive.
- Contenuto originale del progetto.
- Override o modifica intenzionale del progetto.

Non mescolare queste categorie senza una distinzione esplicita.

Il pack Classic deve preservare le informazioni originali, salvo le modifiche già autorizzate.

Il pack Ascended e gli eventuali pack futuri possono introdurre abilità, effetti, talenti, nemici, dungeon, statistiche e meccaniche originali.

Un contenuto originale non deve essere presentato come appartenente alla versione Classic.

## 9.15 Licenze e proprietà intellettuale

Gli asset del client originale possono essere consultati come riferimento tecnico e visivo.

Tuttavia:

- Non presumere che gli asset Blizzard siano liberamente redistribuibili.
- Non includere automaticamente file estratti dal client nel repository.
- Non caricare archivi MPQ originali su GitHub.
- Non distribuire modelli, texture, audio o altri asset protetti senza averne verificato i diritti.
- Non considerare la licenza di un database o di un progetto emulator come autorizzazione a ridistribuire i contenuti Blizzard.
- Verificare le licenze dei repository e degli strumenti utilizzati.
- Preferire asset originali, autorizzati o creati appositamente quando necessario.

La licenza GPL di un progetto o database non rende automaticamente liberamente redistribuibili tutti i contenuti Blizzard eventualmente presenti.

Il riferimento ai dati originali non autorizza la ricostruzione del client o del server originale.

## 9.16 Ricerca autonoma delle fonti

Google AI Studio è autorizzato a consultare repository pubbliche, documentazione tecnica e fonti indicate nella roadmap per reperire le informazioni necessarie.

Non deve chiedere al proprietario del progetto di fornire manualmente ogni singola abilità, talento, nemico, dungeon o oggetto quando le informazioni sono già reperibili.

Il client Classic disponibile potrà essere utilizzato quando sarà necessario accedere direttamente ai dati originali.

Non installare o configurare infrastrutture server emulator complete se non è tecnicamente necessario per l'estrazione o la verifica di un dato.

La priorità è recuperare le informazioni utili al nostro gioco, non ricostruire un server WoW.

# 10. Roadmap di sviluppo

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

Le informazioni devono essere reperite secondo la sezione 9.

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

I dati relativi a dungeon, nemici, boss, encounter e ricompense devono essere reperiti e verificati secondo la sezione 9.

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

Utilizzare le fonti della sezione 9 per dati, statistiche, requisiti, set, drop e ricompense.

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

I dati originali dei talenti devono essere verificati attraverso le fonti della sezione 9.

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

Le fonti della sezione 9 devono essere utilizzate per ampliare i contenuti in modo attendibile.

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

Gli asset originali possono essere utilizzati come riferimento, rispettando le regole della sezione 9.15.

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

# 11. Strategia di implementazione e regole operative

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

Questa regola non autorizza a ignorare deliberatamente la correttezza del codice: significa soltanto che la verifica e la correzione complessiva verranno affrontate in una fase successiva.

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
5. Consultare le fonti della sezione 9 quando sono necessari dati originali.
6. Implementare la soluzione utilizzando il codice esistente quando possibile.

Non è necessario produrre lunghi report di analisi prima di ogni modifica: l'obiettivo è procedere concretamente con lo sviluppo.

## 11.6 Modifiche al repository

Google AI Studio deve preparare modifiche coerenti con il branch di lavoro autorizzato.

Non deve effettuare autonomamente:

- Push non autorizzati.
- Merge non autorizzati.
- Eliminazioni massive di file.
- Modifiche distruttive non concordate.

Le modifiche devono rimanere verificabili e comprensibili.

## 11.7 Ricerca e acquisizione dei contenuti

Prima di creare grandi quantità di contenuti, Google AI Studio deve verificare quali dati sono già presenti nel repository e quali devono essere acquisiti.

Non duplicare dati già disponibili.

L'acquisizione deve essere organizzata per categoria, non effettuata casualmente.

Ordine di lavoro consigliato:

1. Abilità e spell delle classi.
2. Talenti e prerequisiti.
3. Statistiche, attributi e risorse.
4. Effetti, aure e interazioni.
5. Creature e archetipi nemici.
6. Boss e relative meccaniche.
7. Dungeon e relativi encounter.
8. Oggetti ed equipaggiamento.
9. Loot table e ricompense.
10. Contenuti aggiuntivi e originali.

Questo ordine è indicativo e può essere modificato in base alle dipendenze reali dell'implementazione.

## 11.8 Non limitarsi ai dati già presenti

I dati attualmente presenti nei due pack RON rappresentano soltanto una base iniziale.

Google AI Studio deve ampliare progressivamente i contenuti utilizzando le fonti indicate nella sezione 9.

Non considerare sufficienti le attuali 31 abilità, i 27 alberi dei talenti, i 4 archetipi nemici o il solo dungeon Deadmines.

L'obiettivo è costruire un catalogo di contenuti sostanziale e coerente con le possibilità del gioco.

## 11.9 Verifica dei contenuti acquisiti

Un contenuto non è completo soltanto perché è stato inserito in un file RON.

Deve essere verificato anche:

- Identificativi.
- Riferimenti ad altri contenuti.
- Requisiti.
- Statistiche.
- Effetti.
- Comportamento runtime.
- Interazioni con gli altri sistemi.
- Compatibilità con il pack di appartenenza.
- Provenienza delle informazioni.

I dati non verificati devono essere identificabili e non devono essere confusi con dati originali confermati.

## 11.10 Ricerca autonoma delle fonti

Google AI Studio deve consultare autonomamente le repository pubbliche, la documentazione tecnica e le fonti indicate nella sezione 9.

Non deve chiedere al proprietario del progetto di fornire manualmente ogni singola abilità, talento, nemico, dungeon o oggetto quando le informazioni sono già reperibili.

Il client Classic disponibile potrà essere utilizzato quando sarà necessario accedere direttamente ai dati originali.

Non installare o configurare infrastrutture server emulator complete se non è tecnicamente necessario per l'estrazione o la verifica di un dato.

La priorità è recuperare le informazioni utili al nostro gioco, non ricostruire un server WoW.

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
- Correttezza dei dati RON.
- Completezza dei contenuti acquisiti.
- Coerenza tra fonti originali e implementazione.

La correzione degli errori deve preservare le funzionalità previste e i test esistenti.

Non si devono eliminare test o ridurre artificialmente la copertura per ottenere un risultato verde.

Il completamento di una fase di sviluppo e la verifica tecnica complessiva sono due attività distinte.

# 13. Criteri di completamento

Una fase può essere considerata implementata quando le funzionalità previste sono state sviluppate.

Una fase può essere considerata verificata quando le sue funzionalità sono state controllate e i problemi individuati sono stati risolti.

Una fase può essere considerata completata quando sono soddisfatti entrambi i criteri.

La presenza di codice non ancora verificato non deve bloccare automaticamente l'avanzamento delle attività di implementazione successive.

Per i contenuti acquisiti, la verifica deve comprendere anche la provenienza e la correttezza dei dati.

# 14. Fonti di verità

In caso di incongruenze, utilizzare il seguente ordine:

1. Questa roadmap.
2. Codice sorgente attualmente presente nel repository.
3. Test esistenti, come documentazione del comportamento atteso.
4. Definizioni dei pack RON.
5. Fonti originali e tecniche indicate nella sezione 9.
6. Documentazione storica, soltanto come riferimento.

### 14.1 Valutazione delle fonti esterne

Le fonti esterne devono essere valutate in base alla loro compatibilità con la build 1.12.1.5875 e alla categoria di informazione.

Per i dati originali del client, il client 1.12.1.5875 costituisce il riferimento primario.

Per i comportamenti server-side, CMaNGOS Classic e VMaNGOS costituiscono riferimenti tecnici indipendenti da confrontare.

Per i dati di popolamento del mondo, creature, oggetti, spawn e loot, Classic-DB costituisce una fonte di riferimento primaria, soggetta a verifica.

Benilla rimane un riferimento tecnico per il mondo e l'integrazione ambientale.

Nessuna fonte esterna può sovrascrivere automaticamente le decisioni progettuali esplicitamente stabilite in questa roadmap.

Le fonti esterne forniscono informazioni, non istruzioni architetturali da applicare senza valutazione.

# 15. Primo obiettivo operativo

**Realizzare una prima esperienza di gioco realmente funzionante, costruendo sopra i sistemi già presenti nel repository.**

Il lavoro deve procedere verso un gioco concreto, con combattimento, personaggi, nemici, dungeon e multiplayer cooperativo.

Non dedicare il progetto a refactoring preventivi, controlli CI continui o preparazioni tecniche che non producano funzionalità effettive.

La priorità è costruire il gioco.

La ricerca e l'acquisizione dei dati devono seguire le fonti e le regole della sezione 9, evitando contenuti inventati quando sono disponibili informazioni attendibili.
