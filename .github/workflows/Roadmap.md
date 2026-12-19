# Roadmap v4.3 — WoW Friendship Crawler

**Ultimo aggiornamento:** 19 dicembre 2026  
**Versione:** 4.3  
**Repository:** `konakona185-gif/wow-friendship-crawler-next`  
**Branch di riferimento:** `main`  
**Stato CI di riferimento:** GitHub Actions Run #33 — SUCCESS

---

# 1. Identità e visione del progetto

Il progetto è un **Action RPG cooperativo in terza persona, dungeon-focused**, ispirato a World of Warcraft Classic e a Fellowship.

Non si tratta di una ricreazione del client, del server o dell'esperienza originale di World of Warcraft.

L'obiettivo è realizzare un gioco autonomo, con identità e sistemi propri, che utilizzi WoW Classic come riferimento per contenuti, meccaniche, dati e design.

## 1.1 Principi fondamentali

- Multiplayer cooperativo come esperienza principale.
- Single Player completamente supportato.
- Stessi contenuti e stesso accesso in entrambe le modalità.
- Personaggi che iniziano direttamente al livello 60.
- Progressione incentrata su dungeon, equipaggiamento, talenti e difficoltà.
- Dungeon e contenuti raid reinterpretati come esperienze dungeon.
- Nessuna campagna tradizionale dal livello 1 al 60.
- Nessuna necessità di realizzare un open world con quest e progressione tradizionale.
- Contenuti progettati per essere estendibili attraverso definizioni data-driven.
- Possibilità di introdurre in futuro abilità, classi, talenti, effetti, meccaniche e contenuti originali o provenienti da espansioni successive.

## 1.2 Modello Single Player e Multiplayer — REQUISITO FONDAMENTALE

Il gioco deve utilizzare **un unico modello di contenuti condiviso tra Single Player e Multiplayer**.

Non devono esistere due versioni separate del gioco e non devono essere creati contenuti esclusivi per una delle due modalità.

Ogni dungeon, boss, nemico, abilità, oggetto e livello di difficoltà deve essere accessibile sia giocando da soli sia giocando in gruppo.

La differenza deve essere rappresentata dal livello di difficoltà effettivo dell'esperienza e dalle possibilità offerte dalla cooperazione.

### Single Player

Il giocatore deve poter affrontare autonomamente tutti i contenuti del gioco.

Questo comprende anche le difficoltà Mythic e Ascended.

Tuttavia:

- I contenuti devono risultare sensibilmente più impegnativi in solitaria.
- Le meccaniche dei boss devono richiedere maggiore attenzione, preparazione e precisione.
- Il giocatore deve gestire autonomamente sopravvivenza, danni, risorse, posizionamento e meccaniche.
- L'assenza degli altri ruoli deve rappresentare uno svantaggio significativo.
- Le difficoltà superiori devono poter diventare estremamente impegnative, fino a essere quasi impossibili da completare da soli senza preparazione, equipaggiamento e abilità adeguati.

Non bisogna rendere artificialmente impossibile il Single Player attraverso restrizioni arbitrarie o contenuti bloccati.

### Multiplayer

Gli stessi contenuti devono essere affrontabili sfruttando la cooperazione tra giocatori.

La presenza di più giocatori deve offrire vantaggi concreti attraverso:

- Divisione dei compiti.
- Ruoli Tank, Healer e DPS.
- Gestione condivisa delle minacce.
- Sinergie tra classi e abilità.
- Supporto reciproco.
- Coordinamento durante gli incontri.
- Possibilità di recuperare situazioni che sarebbero fatali in solitaria.

Il gruppo non deve semplicemente ricevere più HP e danni: deve poter affrontare le meccaniche attraverso strumenti e strategie che non sono disponibili a un singolo personaggio.

### Bilanciamento condiviso

Non implementare due set indipendenti di dungeon o boss.

Il bilanciamento deve tenere conto del numero di giocatori, della composizione del gruppo, dei ruoli disponibili, delle meccaniche degli incontri e delle possibilità effettive di un singolo personaggio.

Non limitare lo scaling a moltiplicatori di HP e danno.

Valutare anche:

- Numero e comportamento dei nemici.
- Pressione esercitata durante gli incontri.
- Meccaniche che richiedono più giocatori.
- Possibilità di interrompere, controllare o gestire le abilità nemiche.
- Tempi e finestre di esecuzione.
- Gestione di aggro, threat e sopravvivenza.
- Capacità di recupero dopo errori.
- Sinergie e complementarità tra classi.

Le meccaniche devono rimanere coerenti con l'identità di ciascun incontro.

Non tutte le meccaniche devono necessariamente essere eliminate o sostituite in Single Player: alcune possono diventare sfide individuali particolarmente impegnative.

**Regola definitiva: il contenuto non cambia, cambia il modo in cui il giocatore deve affrontarlo.**

---

# 2. Stack tecnologico e riferimenti

## 2.1 Stack

- Linguaggio: Rust.
- Engine: Bevy 0.18.1.
- Fisica: Avian3D 0.6.
- Navigazione: Bevy Landmass.
- Serializzazione: Serde.
- Definizioni dei contenuti: RON.
- Runtime: sistemi Rust data-driven.

## 2.2 Riferimenti principali

### World of Warcraft Classic

- Versione: 1.12.1.
- Build: 5875.
- Client originale disponibile per le successive attività di studio e verifica dei dati.

### Benilla

Repository di riferimento:

https://github.com/samwhosung/benilla

Revisione di riferimento:

`135ce8889217bf268d1dadbbabcba56df80f3108`

Benilla deve essere utilizzato come riferimento tecnico per comprendere e confrontare il comportamento delle meccaniche Classic, non come sostituto dell'architettura del nostro gioco.

## 2.3 Unità di misura

**1 game unit = 1 WoW yard.**

Mantenere questa convenzione in tutti i sistemi che utilizzano distanze, range, raggi e posizionamento.

---

# 3. Razze, classi e ruoli

## 3.1 Razze

Le razze previste sono:

- Human
- Dwarf
- Night Elf
- Gnome
- Orc
- Undead
- Tauren
- Troll

Sono ammesse combinazioni personalizzate non presenti nel WoW Classic originale, tra cui:

- Dwarf Shaman.
- Tauren Paladin.

Non applicare restrizioni razziali originali se incompatibili con le decisioni progettuali del gioco.

## 3.2 Classi

Le classi previste sono:

- Warrior
- Paladin
- Hunter
- Rogue
- Priest
- Shaman
- Mage
- Warlock
- Druid

La classe deve rimanere un'identità distinta dal ruolo.

## 3.3 Ruoli

I ruoli fondamentali sono:

- Tank
- Healer
- DPS

Il ruolo non deve sostituire o ridefinire la classe.

Il Druid deve poter ricoprire tutti e tre i ruoli attraverso le proprie configurazioni, abilità, talenti ed equipaggiamento.

Le altre classi devono mantenere le proprie caratteristiche e possibilità di specializzazione.

---

# 4. Difficoltà

Il gioco deve prevedere i seguenti livelli:

1. Normal
2. Heroic
3. Mythic
4. Mythic+
5. Ascended

Le difficoltà devono rappresentare una progressione significativa della sfida.

Non devono essere soltanto moltiplicatori arbitrari di salute e danno.

Le difficoltà superiori possono introdurre:

- Maggiore pressione dei nemici.
- Meccaniche aggiuntive o più complesse.
- Modifiche al comportamento degli avversari.
- Maggiore richiesta di coordinamento.
- Nuove combinazioni di abilità nemiche.
- Requisiti superiori di preparazione ed esecuzione.
- Ricompense adeguate alla difficoltà.

La modalità Ascended deve rappresentare una sfida particolarmente elevata.

Il bilanciamento deve rispettare il modello Single Player/Multiplayer descritto nella sezione 1.2.

---

# 5. Architettura e filosofia dei contenuti

## 5.1 Data-driven design

Il sistema deve consentire di aggiungere o modificare contenuti senza dover riscrivere il runtime per ogni nuova abilità, creatura o dungeon.

Le definizioni devono essere mantenute, ove appropriato, in file RON e caricate attraverso Serde.

Il runtime Rust deve interpretare tali definizioni e applicarle ai sistemi di gioco.

Gli elementi da rendere estendibili comprendono:

- Classi.
- Razze.
- Abilità.
- Rank delle abilità.
- Talenti.
- Specializzazioni.
- Effetti.
- Aure.
- Statistiche.
- Risorse.
- Formule.
- Scuole di danno.
- Nemici.
- Creature.
- Boss.
- Fasi dei boss.
- Dungeon.
- Oggetti.
- Equipaggiamento.
- Set.
- Loot.
- Difficoltà.
- Modificatori.
- Meccaniche originali.

Non introdurre definizioni duplicate quando un sistema generico può rappresentare correttamente più casi.

## 5.2 Separazione tra dati e runtime

Le definizioni dei contenuti devono essere separate dalla logica che le esegue.

Evitare di codificare direttamente nel runtime valori che dovrebbero essere definiti nei pack, salvo quando si tratta di regole fondamentali del motore.

Il sistema deve supportare più pack di contenuti.

## 5.3 Compatibilità futura

L'architettura deve consentire l'aggiunta futura di contenuti provenienti da espansioni successive o creati appositamente per il gioco.

Non assumere che tutte le regole del gioco debbano essere limitate al WoW Classic originale.

La compatibilità futura non deve però compromettere la correttezza del pack Classic.

---

# 6. Stato del repository e baseline

## 6.1 Repository

Repository di riferimento:

https://github.com/konakona185-gif/wow-friendship-crawler-next

Branch di lavoro:

`main`

Google AI Studio deve lavorare sul repository esistente, preservandone l'architettura e le funzionalità già implementate.

Non ricreare il progetto da zero.

## 6.2 Baseline verificata

Ultimo audit documentato:

- 190 file complessivi.
- 179 file Rust.
- 2 file RON.
- 78 file Rust nella struttura dei test.
- Nessuna directory `target/` o binario compilato da mantenere nel repository.

La struttura sorgente comprende:

- `src/camera`
- `src/character`
- `src/combat`
- `src/content`
- `src/fellowship`
- `src/interaction`
- `src/movement`
- `src/navigation`
- `src/player`

Questi numeri costituiscono la baseline dell'audit precedente, non un vincolo sul numero finale di file.

## 6.3 CI di riferimento

Ultima CI verificata:

**Run #33 — SUCCESS**

Commit:

`8281a730cc09455f3318f785c066fc78bf6b79ca`

URL:

https://github.com/konakona185-gif/wow-friendship-crawler-next/actions/runs/50494959143

Questa è la baseline di riferimento.

Non presumere che esista una Run #34.

Non dichiarare una nuova CI come superata senza averne verificato il risultato.

## 6.4 Regola sulla CI durante lo sviluppo

Durante le fasi di implementazione Google AI Studio deve concentrarsi sullo sviluppo effettivo del gioco.

**Non deve interrompere il lavoro per eseguire continuamente CI, build o test.**

Non deve chiedere all'utente di avviare una CI dopo ogni modifica.

Non deve trasformare l'implementazione in una lunga sequenza di verifiche intermedie.

Gli eventuali errori di compilazione, test o CI devono essere documentati e affrontati nella fase di verifica tecnica complessiva, successiva all'implementazione.

Questo non autorizza a ignorare consapevolmente problemi architetturali o a introdurre codice deliberatamente errato.

---

# 7. Stato dei contenuti RON

I pack attualmente presenti sono il riferimento per lo stato dei contenuti.

## 7.1 Pack Classic

Baseline documentata:

| Categoria | Quantità |
|---|---:|
| Scuole di danno | 10 |
| Attributi | 10 |
| Risorse | 3 |
| Creature | 5 |
| Effetti | 160 |
| Aure | 7 |
| Abilità | 31 |
| Alberi talenti | 27 |
| Nodi talento | 189 |
| Archetipi nemici | 4 |
| Dungeon | 1 |
| Oggetti | 3 |
| Loot table | 1 |

Il dungeon presente nella baseline è Deadmines.

I conteggi sono una fotografia del pack, non un obiettivo massimo.

## 7.2 Pack Ascended

Il pack Ascended contiene attualmente contenuti originali e override, tra cui:

- Chronoshadow.
- Chronomancer.
- Temporal Weaver.
- Paradox Bolt.
- Override di Heroic Strike.

Il loader predefinito carica attualmente il pack Classic.

Non modificare questa scelta senza una necessità architetturale concreta.

## 7.3 Regole sui pack

- Preservare la separazione tra Classic e Ascended.
- Non introdurre contenuti originali nel pack Classic senza una decisione esplicita.
- Non aggiungere combinazioni di scuole di danno al pack Classic senza approvazione.
- Gli override devono seguire le regole di precedenza e validazione già presenti.
- Non duplicare definizioni solo per ottenere comportamenti differenti quando è possibile usare override o configurazioni.

---

# 8. Regole di combattimento già stabilite

Queste regole costituiscono decisioni progettuali esistenti e non devono essere cambiate arbitrariamente.

## 8.1 Scuole di danno fondamentali

Le scuole base sono:

- Physical
- Holy
- Shadow
- Nature
- Frost
- Arcane
- Fire

Le scuole composite devono essere gestite dal sistema generico già previsto.

## 8.2 Mitigazione dei danni compositi

Per i danni compositi, la mitigazione considera la componente più alta, non la somma delle mitigazioni delle componenti.

Per composizioni Physical + magic, confrontare armor e resistance secondo le regole già definite.

Physical + Nature e Nature + Physical rappresentano Stormstrike.

## 8.3 Combinazioni previste nel pack Classic

Le combinazioni attualmente previste sono:

- Shadowfrost: Shadow + Frost.
- Entropy: Fire + Shadow.
- Frostfire: Frost + Fire.

Non aggiungere ulteriori combinazioni al pack Classic senza approvazione esplicita.

## 8.4 Armor

Formula:

`armor / (armor + 85 * attacker_level + 400)`

Cap massimo di mitigazione:

`75%`

## 8.5 Resistance

Formula:

`min(0.75, max(resistance, 0) / (max(attacker_level, 20) * 5) * 0.75)`

La resistenza Holy prevista è:

`holy_resistance`

## 8.6 HealthPool

HealthPool è la fonte autorevole per la gestione della salute.

CombatStats è un sistema legacy e non deve diventare accidentalmente la fonte primaria.

## 8.7 Aure e periodic effects

- Pandemic: carryover del 30%.
- Corruption: una singola applicazione rinnovata, non applicazioni duplicate.
- Deadly Poison: massimo 5 stack.

Preservare questi comportamenti nei refactoring e nelle estensioni.

## 8.8 Threat

La gestione della threat deve mantenere il comportamento signed già previsto, con minimo pari a zero.

Non introdurre conversioni o clamp che alterino arbitrariamente i valori intermedi.

## 8.9 Summon faction

La fazione di un summon deriva dal team del proprietario.

Non dedurre automaticamente Alliance o Horde.

## 8.10 Reactive effects

Gli effetti reattivi devono rispettare il ciclo di aggiornamento previsto.

Gli effetti generati durante l'elaborazione corrente devono essere applicati nel successivo Update quando richiesto dall'architettura esistente.

---

# 9. Fonti ufficiali e comunitarie per i dati di gioco

Questa sezione è fondamentale.

Google AI Studio deve ricercare autonomamente le informazioni necessarie per implementare correttamente abilità, talenti, nemici, dungeon, boss, oggetti, loot e meccaniche.

Non deve inventare valori quando le informazioni possono essere ricavate da fonti verificabili.

## 9.1 Client originale WoW Classic 1.12.1.5875

Il client originale disponibile per il progetto costituisce una fonte primaria per lo studio dei dati del gioco.

Quando necessario, analizzare:

- MPQ archive.
- DBC.
- Spell data.
- Spell ranks.
- Talent data.
- Creature data.
- Creature models.
- NPC data.
- Object data.
- Map data.
- Area e zone data.
- Texture.
- M2 models.
- WMO.
- ADT.
- Animazioni.
- Icone.
- Audio.

Utilizzare i dati del client per ricostruire correttamente nomi, identificativi, valori, relazioni e riferimenti.

Non presumere che il client contenga tutte le informazioni necessarie sul comportamento server-side.

## 9.2 CMaNGOS Classic

Repository:

https://github.com/cmangos/mangos-classic

Fonte di riferimento per:

- Logica delle spell.
- Comportamento delle abilità.
- Formule.
- Cooldown.
- Costi delle risorse.
- Aura.
- Effetti.
- Threat.
- Comportamento delle creature.
- Script.
- Boss.
- Dungeon.
- Regole server-side.

## 9.3 CMaNGOS Classic-DB

Repository:

https://github.com/cmangos/classic-db

Fonte di riferimento per:

- Creature.
- NPC.
- Spawn.
- Oggetti.
- Loot.
- Vendor.
- Dungeon.
- GameObject.
- Relazioni tra contenuti.
- Dati di progressione.
- Informazioni ambientali.

## 9.4 VMaNGOS

Repository:

https://github.com/vmangos/core

Utilizzare come ulteriore riferimento tecnico per confrontare:

- Implementazioni delle spell.
- Formule.
- Script.
- AI.
- Comportamenti delle creature.
- Meccaniche dei boss.
- Sistemi di combattimento.

Non considerare automaticamente tutte le implementazioni di emulatori come identiche al comportamento originale.

## 9.5 Benilla

Repository:

https://github.com/samwhosung/benilla

Revisione di riferimento:

`135ce8889217bf268d1dadbbabcba56df80f3108`

Utilizzare Benilla per confrontare il comportamento delle meccaniche Classic e individuare eventuali differenze nelle implementazioni.

## 9.6 Strumenti per l'analisi dei dati

Valutare l'utilizzo di:

- `warcraft-rs`
- `libwarcraft`
- WDBXEditor

Questi strumenti possono essere utilizzati per leggere, analizzare, convertire e confrontare i dati dei file di gioco.

Non introdurre dipendenze inutili nel runtime del progetto solo perché uno strumento è utile durante la fase di ricerca.

## 9.7 Documentazione tecnica

Utilizzare anche la documentazione della comunità WoWDev e le specifiche pubbliche dei formati.

Riferimento:

https://wowdev.wiki/

La documentazione tecnica è particolarmente utile per:

- Formati DBC.
- Struttura MPQ.
- Modelli M2.
- World Map Objects.
- ADT.
- Texture.
- Animazioni.
- Formati e identificativi interni.

---

# 10. Ricerca dei dati per categoria

Google AI Studio deve utilizzare fonti appropriate per ciascuna categoria.

Non usare una singola fonte come riferimento universale.

## 10.1 Abilità e spell

Per ogni abilità recuperare, quando disponibili:

- Identificativo.
- Nome.
- Classe.
- Livello richiesto.
- Rank.
- Costo delle risorse.
- Cooldown.
- Cast time.
- Channel time.
- Range.
- Tipo di target.
- Scuola di danno.
- Effetti.
- Durata.
- Tick interval.
- Coefficienti.
- Requisiti.
- Prerequisiti.
- Interazioni con altre abilità.
- Eventuali modifiche introdotte dai talenti.

I rank devono essere rappresentati correttamente.

Non eliminare rank inferiori se hanno una funzione specifica, ad esempio un costo ridotto o un utilizzo tattico differente.

La regola generale è utilizzare il rank massimo disponibile, salvo motivazioni concrete per mantenere rank inferiori.

## 10.2 Talenti

Per ogni talento recuperare:

- Albero.
- Classe.
- Tier.
- Posizione.
- Rank massimo.
- Prerequisiti.
- Costo in punti.
- Effetto per rank.
- Modifiche alle abilità.
- Modifiche alle statistiche.
- Modifiche alle risorse.
- Interazioni con altri talenti.

Non inventare alberi o prerequisiti.

I dati devono consentire la futura creazione di build e configurazioni differenti.

## 10.3 Creature e nemici

Per ogni creatura recuperare:

- Identificativo.
- Nome.
- Livello.
- Tipo.
- Fazione o appartenenza.
- Statistiche.
- Armatura.
- Resistenze.
- Abilità.
- Attacchi.
- Loot.
- Comportamento.
- Aggro.
- Threat.
- Movimento.
- Dimensioni.
- Modello.
- Animazioni.
- Relazioni con altri NPC o creature.

Quando il gioco richiede un archetipo nemico, utilizzare i dati originali come riferimento e adattare il comportamento alle esigenze dell'Action RPG.

## 10.4 AI dei nemici

Studiare:

- Aggro.
- Distanza di rilevamento.
- Leash.
- Movimento.
- Inseguimento.
- Attacchi.
- Abilità.
- Priorità dei target.
- Threat.
- Reazioni ai giocatori.
- Comportamento in gruppo.
- Reset.
- Evade.
- Interazioni con il boss.

L'AI deve essere progettata in modo coerente con il Single Player e il Multiplayer.

## 10.5 Boss

Per ogni boss recuperare, quando disponibili:

- Identità.
- Livello.
- Statistiche.
- Abilità.
- Cooldown.
- Target.
- Fasi.
- Trigger.
- Transizioni.
- Evocazioni.
- Adds.
- Meccaniche ambientali.
- Bersagli prioritari.
- Condizioni di vittoria.
- Loot.
- Collegamento al dungeon.

Non ridurre un boss a un semplice nemico con statistiche maggiorate.

Le meccaniche devono essere riprodotte o reinterpretate in modo coerente con il combattimento in terza persona.

Il bilanciamento deve considerare sia un singolo giocatore sia un gruppo.

## 10.6 Dungeon e raid

Per ogni dungeon recuperare:

- Identificativo.
- Nome.
- Descrizione.
- Mappa.
- Zone.
- Ingresso.
- Uscita.
- Percorsi.
- Incontri.
- Boss.
- Creature.
- Gruppi di nemici.
- Spawn.
- GameObject.
- Eventi.
- Progressione interna.
- Collegamenti tra aree.
- Loot.
- Requisiti.
- Difficoltà disponibili.

I contenuti raid devono poter essere reinterpretati come dungeon, mantenendo le caratteristiche fondamentali degli incontri.

Non è richiesto ricreare un open world completo.

## 10.7 Oggetti ed equipaggiamento

Per ogni oggetto recuperare:

- Identificativo.
- Nome.
- Tipo.
- Qualità.
- Livello richiesto.
- Livello oggetto.
- Slot.
- Statistiche.
- Effetti.
- Bonus.
- Requisiti.
- Classe o restrizioni.
- Fonte di ottenimento.
- Vendor.
- Loot.
- Drop rate, quando verificabile.

Gli oggetti devono poter essere collegati correttamente al sistema di equipaggiamento e alle statistiche del personaggio.

## 10.8 Set e bonus

Recuperare:

- Identità del set.
- Oggetti appartenenti.
- Numero di pezzi richiesto.
- Bonus per soglia.
- Effetti.
- Abilità modificate.
- Statistiche aggiuntive.

I bonus devono essere definiti in modo estendibile.

## 10.9 Loot

Recuperare:

- Loot table.
- Oggetti associati.
- Probabilità.
- Numero minimo e massimo.
- Condizioni.
- Drop garantiti.
- Drop condizionali.
- Collegamenti a creature e boss.

Non inventare percentuali di drop quando non sono verificabili.

Se i dati sono incompleti, mantenere esplicita l'incertezza.

## 10.10 Mappe e asset

Utilizzare i dati originali per ricostruire, quando possibile:

- Mappe.
- Zone.
- Coordinate.
- Percorsi.
- Ingressi.
- Uscite.
- Modelli.
- Texture.
- Animazioni.
- Icone.
- Audio.

Non è necessario implementare subito tutti gli asset originali.

La priorità iniziale è rendere il gioco giocabile e verificare correttamente i sistemi.

---

# 11. Metodo di ricerca e affidabilità dei dati

## 11.1 Non inventare informazioni

Quando un dato non è disponibile:

1. Cercare in una seconda fonte.
2. Confrontare le implementazioni.
3. Verificare eventuali differenze di versione.
4. Registrare ciò che è verificato.
5. Segnalare ciò che non è verificabile.
6. Evitare di presentare un valore ipotetico come dato originale.

## 11.2 Conflitti tra fonti

Quando due fonti presentano valori differenti:

- Verificare la versione di riferimento.
- Preferire i dati coerenti con WoW Classic 1.12.1.5875.
- Confrontare client e implementazioni server-side.
- Verificare eventuali correzioni o differenze note.
- Documentare la decisione adottata.

Non copiare automaticamente una versione moderna di una meccanica nel pack Classic.

## 11.3 Provenienza

Quando possibile, conservare informazioni sulla provenienza dei dati:

- Fonte.
- Versione.
- Identificativo originale.
- Eventuale trasformazione.
- Note sulle differenze.
- Grado di affidabilità.

Queste informazioni sono importanti per poter correggere o ampliare il database in futuro.

## 11.4 Conversione in RON

I dati recuperati devono essere convertiti in definizioni compatibili con l'architettura del progetto.

Non limitarsi a copiare tabelle grezze.

Occorre:

- Mappare gli identificativi.
- Validare i riferimenti.
- Controllare i tipi.
- Normalizzare i dati.
- Preservare le relazioni.
- Separare i dati Classic dai contenuti originali.
- Verificare che il runtime possa caricarli correttamente.

## 11.5 Licenze e proprietà intellettuale

Blizzard Entertainment mantiene i diritti sui propri contenuti e asset.

La disponibilità di dati in un client o in un repository comunitario non implica automaticamente il diritto di redistribuirli.

La licenza GPL di un database o di un emulator non rende liberamente redistribuibili i contenuti proprietari di Blizzard.

Non introdurre automaticamente nel repository asset o dati che non possono essere redistribuiti.

Separare, ove necessario, gli strumenti di estrazione e i dati locali dai contenuti effettivamente distribuiti.

---

# 12. Roadmap di sviluppo

Le seguenti fasi definiscono l'ordine di sviluppo.

Non trasformare il lavoro in un refactoring continuo.

L'obiettivo è arrivare a un gioco realmente utilizzabile.

## Fase 1 — Vertical Slice giocabile

**Priorità: MASSIMA**

Realizzare un primo ciclo di gioco completo e concretamente utilizzabile.

Obiettivi:

- Avvio del gioco.
- Creazione o selezione del personaggio.
- Personaggio Human Warrior di livello 60 come configurazione iniziale di riferimento.
- Movimento in terza persona.
- Camera funzionante.
- Combattimento di base.
- Targeting.
- Nemici funzionanti.
- Gestione della salute.
- Abilità utilizzabili.
- Morte e recupero.
- Primo incontro completo.
- Primo ambiente dungeon giocabile.
- Collegamento tra ingresso, incontro e completamento.
- Fondamenta per l'accesso sia Single Player sia Multiplayer.

La vertical slice deve dimostrare che il progetto può funzionare come un vero Action RPG e non soltanto come una raccolta di sistemi isolati.

La prima esperienza deve poter essere completata da un singolo giocatore.

La progettazione deve già considerare la futura cooperazione.

Non implementare un sistema Single Player separato.

**Criterio di completamento:** un giocatore può entrare in un ambiente, combattere, affrontare un incontro e completare un primo ciclo di gioco.

## Fase 2 — Multiplayer e sessioni

**Priorità: MASSIMA — da progettare fin dall'inizio**

Realizzare le fondamenta multiplayer senza compromettere la modalità Single Player.

Obiettivi:

- Architettura delle sessioni.
- Connessione tra giocatori.
- Gestione delle partite.
- Sincronizzazione dei personaggi.
- Sincronizzazione delle entità rilevanti.
- Sincronizzazione del combattimento.
- Gestione degli stati.
- Gestione delle disconnessioni.
- Gestione dei gruppi.
- Ruoli.
- Cooperazione.
- Compatibilità con i contenuti condivisi.

Il sistema deve consentire di utilizzare gli stessi contenuti in sessioni individuali e cooperative.

Non costruire un multiplayer parallelo e scollegato dai sistemi di gioco esistenti.

Non rimandare le decisioni architetturali fondamentali sul multiplayer fino alla fine del progetto.

**Criterio di completamento:** più giocatori possono partecipare alla stessa sessione e affrontare contenuti condivisi con una sincronizzazione coerente.

## Fase 3 — Classi, abilità e combattimento completo

Obiettivi:

- Implementare le nove classi previste.
- Abilità e rank.
- Risorse.
- Cooldown.
- Cast e channel.
- Effetti.
- Aure.
- Damage over time.
- Healing over time.
- Scuole di danno.
- Danni compositi.
- Mitigazioni.
- Threat.
- Controllo delle creature.
- Interazioni tra abilità.
- Sistema di statistiche.
- Sinergie tra classi.
- Ruoli Tank, Healer e DPS.
- Supporto completo del Druid per tutti e tre i ruoli.

Utilizzare le fonti della sezione 9 e le regole della sezione 8.

Le abilità devono essere definite in maniera data-driven quando possibile.

Non implementare le classi come semplici varianti estetiche dello stesso personaggio.

Ogni classe deve avere identità, risorse, abilità e possibilità di gioco riconoscibili.

**Criterio di completamento:** le classi previste possono utilizzare le proprie abilità e partecipare al combattimento con comportamenti coerenti.

## Fase 4 — Dungeon, nemici e boss

Obiettivi:

- Sistema completo dei dungeon.
- Caricamento delle aree.
- Ingressi e uscite.
- Spawn.
- Creature.
- Gruppi di nemici.
- AI.
- Aggro.
- Threat.
- Boss.
- Fasi dei boss.
- Meccaniche.
- Adds.
- Eventi.
- Progressione degli incontri.
- Completamento del dungeon.
- Gestione dei fallimenti.
- Supporto alle difficoltà.

Utilizzare CMaNGOS, Classic-DB, VMaNGOS, Benilla e i dati originali come fonti.

I dungeon devono essere accessibili sia da soli sia in gruppo.

Il bilanciamento deve applicare il modello condiviso descritto nella sezione 1.2.

**Criterio di completamento:** i dungeon possono essere completati attraverso incontri funzionanti, con nemici e boss dotati di comportamenti e meccaniche coerenti.

## Fase 5 — Equipaggiamento, inventario e loot

Obiettivi:

- Inventario.
- Equipaggiamento.
- Slot.
- Statistiche degli oggetti.
- Qualità.
- Requisiti.
- Bonus.
- Set.
- Loot table.
- Drop.
- Ricompense.
- Gestione degli oggetti ottenuti.
- Collegamento tra dungeon, boss e ricompense.

Gli oggetti devono influenzare correttamente il personaggio.

Il loot deve essere coerente con le fonti e le definizioni dei contenuti.

**Criterio di completamento:** il giocatore può ottenere oggetti, conservarli, equipaggiarli e verificare le modifiche al personaggio.

## Fase 6 — Talenti, configurazioni e build

Obiettivi:

- Alberi dei talenti.
- Punti talento.
- Prerequisiti.
- Rank.
- Configurazioni.
- Build.
- Modificatori delle abilità.
- Modificatori delle statistiche.
- Sinergie.
- Supporto alle nove classi.

I talenti devono modificare realmente il comportamento del personaggio.

Non limitarsi a visualizzare alberi statici.

Le build devono consentire differenti approcci a Tank, Healer e DPS, rispettando le possibilità di ciascuna classe.

**Criterio di completamento:** il giocatore può configurare il proprio personaggio e utilizzare build differenti con effetti reali sul gameplay.

## Fase 7 — UI/UX

Obiettivi:

- HUD.
- Barre della salute.
- Risorse.
- Abilità.
- Cooldown.
- Target.
- Informazioni sui nemici.
- Informazioni sui boss.
- Inventario.
- Equipaggiamento.
- Talenti.
- Statistiche.
- Interfaccia dei dungeon.
- Interfaccia di gruppo.
- Feedback del combattimento.
- Menu.
- Impostazioni.

L'interfaccia deve essere progettata per un Action RPG in terza persona.

Non replicare necessariamente l'interfaccia originale di WoW.

Privilegiare leggibilità, chiarezza e immediatezza.

**Criterio di completamento:** tutte le funzioni principali sono accessibili attraverso un'interfaccia coerente e utilizzabile.

## Fase 8 — Espansione dei contenuti Classic

Obiettivi:

- Ampliare il catalogo delle abilità.
- Completare i dati delle classi.
- Ampliare i talenti.
- Aggiungere creature.
- Aggiungere nemici.
- Aggiungere boss.
- Aggiungere dungeon.
- Aggiungere oggetti.
- Ampliare le loot table.
- Migliorare i dati ambientali.
- Verificare i contenuti contro le fonti Classic.

La priorità è aumentare la quantità e la correttezza dei contenuti effettivamente utilizzabili.

Non confondere il completamento del database con il completamento del gameplay.

**Criterio di completamento:** il pack Classic contiene una quantità significativa di contenuti giocabili, coerenti e verificati.

## Fase 9 — Difficoltà e bilanciamento

Obiettivi:

- Normal.
- Heroic.
- Mythic.
- Mythic+.
- Ascended.
- Scaling.
- Modificatori.
- Meccaniche aggiuntive.
- Progressione della sfida.
- Ricompense.
- Bilanciamento delle classi.
- Bilanciamento dei boss.
- Bilanciamento Single Player.
- Bilanciamento Multiplayer.

Questa fase deve verificare concretamente il modello di difficoltà condiviso.

Un dungeon deve rimanere lo stesso contenuto nelle due modalità, ma l'esperienza deve riflettere la differenza tra un singolo personaggio e un gruppo cooperativo.

Non risolvere ogni problema aumentando semplicemente gli HP o i danni.

**Criterio di completamento:** le difficoltà sono distinguibili, coerenti e affrontabili secondo il modello Single Player/Multiplayer stabilito.

## Fase 10 — Mondo, asset e presentazione visiva

Obiettivi:

- Ambienti.
- Modelli.
- Animazioni.
- Texture.
- Effetti visivi.
- Illuminazione.
- Materiali.
- Ambientazione.
- Identità visiva.
- Miglioramento degli ambienti dungeon.
- Asset dei personaggi.
- Asset dei nemici.
- Asset dei boss.

Utilizzare le fonti originali come riferimento quando appropriato, rispettando le regole di proprietà intellettuale e redistribuzione.

La priorità è migliorare la presentazione del gioco senza compromettere le prestazioni o la leggibilità del combattimento.

## Fase 11 — Audio, rifinitura e qualità

Obiettivi:

- Audio ambientale.
- Effetti sonori.
- Audio delle abilità.
- Audio dei nemici.
- Audio dei boss.
- Musiche.
- Feedback.
- Ottimizzazione.
- Stabilità.
- Gestione degli errori.
- Rifinitura generale.
- Qualità dell'esperienza.
- Verifica complessiva.

**Criterio di completamento:** il gioco presenta un'esperienza coerente, stabile e sufficientemente rifinita per essere utilizzato e ampliato.

---

# 13. Strategia di implementazione

## 13.1 Priorità al gioco funzionante

L'obiettivo non è costruire un'architettura teoricamente perfetta senza arrivare a un'esperienza giocabile.

Ogni sistema deve contribuire alla realizzazione del gioco.

Privilegiare implementazioni complete e integrate rispetto a numerosi sistemi isolati.

## 13.2 Multiplayer progettato fin dall'inizio

Anche quando una funzionalità viene inizialmente verificata in Single Player, evitare decisioni che impediscano la futura sincronizzazione multiplayer.

Non è necessario implementare immediatamente ogni componente di rete, ma l'architettura deve tenerne conto.

## 13.3 Single Player come esperienza reale

Non trattare il Single Player come una modalità di test.

Deve essere una modalità effettivamente utilizzabile, con accesso a tutti i contenuti.

Non aggiungere contenuti esclusivi o progressioni separate.

## 13.4 Evitare sistemi paralleli

Non creare due implementazioni indipendenti di:

- Dungeon.
- Nemici.
- Boss.
- Abilità.
- Loot.
- Progressione.
- Difficoltà.

Le differenze tra Single Player e Multiplayer devono essere gestite dal modello comune di gioco e dal bilanciamento.

## 13.5 Preservare il codice esistente

Prima di implementare una nuova funzionalità, analizzare il codice e i sistemi già disponibili.

Riutilizzare le implementazioni esistenti quando corrette.

Non riscrivere un sistema funzionante senza una motivazione concreta.

## 13.6 Refactoring

Non eseguire refactoring preventivi soltanto per ridurre la dimensione dei file.

È consentito intervenire sulla struttura quando necessario per implementare correttamente una funzionalità o risolvere un problema reale.

Evitare frammentazioni artificiali e moduli privi di responsabilità significativa.

Mantenere nomi descrittivi e coerenti con le responsabilità dei moduli.

## 13.7 Test

Preservare i test esistenti.

Non eliminare o indebolire test per far apparire il progetto funzionante.

Quando si aggiungono funzionalità, considerare:

- Unit test.
- Integration test.
- Test di combattimento.
- Test di caricamento RON.
- Test di progressione.
- Test di dungeon.
- Test headless.
- Test multiplayer.
- Test delle interazioni tra classi.
- Test del bilanciamento.

La verifica completa dei test e della CI verrà eseguita dopo il ciclo di implementazione.

---

# 14. Istruzioni operative per Google AI Studio

Google AI Studio deve utilizzare questa roadmap come riferimento progettuale e operativo.

## 14.1 Analisi iniziale

Prima di modificare il codice:

1. Analizzare il repository completo.
2. Leggere la struttura esistente.
3. Analizzare i sistemi implementati.
4. Analizzare i file RON.
5. Esaminare i test.
6. Individuare funzionalità mancanti o incomplete.
7. Individuare dipendenze tra sistemi.
8. Confrontare lo stato reale del codice con le fasi della roadmap.

Non presumere che un sistema sia assente soltanto perché non è immediatamente evidente.

Non presumere che un sistema sia completo soltanto perché esistono i relativi file.

Distinguere tra infrastruttura presente, implementazione parziale e funzionalità realmente utilizzabile.

## 14.2 Implementazione

Procedere secondo le fasi della roadmap.

Per ogni attività:

- Analizzare prima il codice esistente.
- Individuare i file coinvolti.
- Verificare le dipendenze.
- Implementare la funzionalità completa.
- Integrare il nuovo codice con i sistemi esistenti.
- Preservare i comportamenti già stabiliti.
- Non creare duplicati.
- Non rimuovere test.
- Non inventare meccaniche non approvate.
- Non modificare arbitrariamente le regole di combattimento.

## 14.3 Ricerca autonoma

Google AI Studio deve effettuare autonomamente le ricerche necessarie per recuperare i dati del gioco.

Non deve chiedere continuamente all'utente dove trovare informazioni che possono essere ricercate attraverso le fonti della sezione 9.

Deve confrontare le fonti, verificare la versione Classic e documentare le informazioni mancanti o in conflitto.

Non inventare dati per riempire le lacune.

## 14.4 Regola fondamentale Single Player/Multiplayer

Questa regola deve essere rispettata durante tutte le fasi:

**Stessi contenuti, stesso accesso, esperienze bilanciate diversamente.**

Non creare dungeon esclusivi per il multiplayer.

Non bloccare i dungeon Mythic o Ascended al Single Player.

Non creare una progressione Single Player separata.

Non rendere automaticamente ogni incontro facile da soli.

La cooperazione deve offrire vantaggi reali attraverso ruoli, sinergie, gestione delle minacce e meccaniche degli incontri.

Il bilanciamento deve essere più profondo di un semplice aumento o diminuzione delle statistiche.

## 14.5 CI e verifiche intermedie

Durante l'implementazione:

- Non avviare CI dopo ogni modifica.
- Non fermare il lavoro per errori temporanei di compilazione.
- Non chiedere continuamente all'utente di controllare le GitHub Actions.
- Non dedicare le fasi di implementazione a refactoring preventivi.
- Non bloccare lo sviluppo per avviare test completi a ogni passaggio.

Registrare gli eventuali problemi tecnici rilevati e affrontarli nella fase di verifica complessiva.

La baseline documentata è CI Run #33 SUCCESS.

## 14.6 Controllo delle modifiche

Non effettuare commit, push, merge, cancellazioni o altre modifiche Git irreversibili senza autorizzazione esplicita dell'utente.

Non creare branch aggiuntivi senza autorizzazione.

Il branch di riferimento è `main`.

Non cancellare file, test o contenuti esistenti soltanto perché sembrano inutilizzati senza averne verificato prima il ruolo.

## 14.7 Comunicazione dei progressi

Al termine di ogni fase o gruppo significativo di attività, fornire un resoconto che distingua chiaramente:

- Funzionalità implementate.
- Funzionalità già presenti e riutilizzate.
- Funzionalità parziali.
- Funzionalità ancora mancanti.
- File principali modificati.
- Dati recuperati dalle fonti.
- Problemi tecnici individuati.
- Dipendenze ancora da risolvere.
- Criteri di completamento soddisfatti.

Non dichiarare completata una fase soltanto perché il codice è stato scritto.

---

# 15. Verifica complessiva dopo l'implementazione

Al termine delle attività di implementazione deve essere effettuata una verifica completa del repository.

Questa fase non deve essere confusa con le verifiche intermedie.

Obiettivi:

1. Analizzare nuovamente l'intero repository.
2. Verificare la coerenza architetturale.
3. Individuare errori di compilazione.
4. Correggere gli errori di compilazione.
5. Eseguire i test.
6. Correggere i test falliti.
7. Verificare i caricamenti dei pack RON.
8. Verificare le integrazioni tra sistemi.
9. Verificare le classi.
10. Verificare le abilità.
11. Verificare talenti e build.
12. Verificare dungeon e boss.
13. Verificare equipaggiamento e loot.
14. Verificare il modello Single Player.
15. Verificare il modello Multiplayer.
16. Verificare la sincronizzazione delle sessioni.
17. Verificare le difficoltà.
18. Verificare i contenuti Classic e Ascended.
19. Eseguire le GitHub Actions.
20. Correggere gli eventuali errori Linux e Windows.
21. Ripetere le verifiche fino a ottenere una CI coerente e verde.

Non eliminare test per ottenere un risultato positivo.

Non alterare le meccaniche stabilite per aggirare errori.

Ogni correzione deve preservare il comportamento progettato.

---

# 16. Criteri di completamento delle fasi

Una fase può essere considerata:

**Implementata:** il codice e le funzionalità richieste sono stati realizzati.

**Verificata:** i comportamenti richiesti sono stati controllati attraverso test o verifiche appropriate.

**Completata:** i criteri di accettazione sono soddisfatti e le dipendenze necessarie sono disponibili.

Non confondere questi tre stati.

Una fase non deve essere dichiarata completata se presenta ancora funzionalità fondamentali mancanti.

---

# 17. Fonti di verità

In caso di dubbi o contraddizioni, utilizzare questo ordine di riferimento:

1. Decisioni progettuali esplicite dell'utente.
2. Questa roadmap.
3. Codice effettivamente presente nel repository.
4. Test esistenti.
5. Definizioni dei pack RON.
6. Fonti originali e tecniche della sezione 9.

Le fonti esterne servono a verificare e ricostruire i dati del gioco, ma non possono sovrascrivere le decisioni progettuali esplicite.

Non modificare una regola stabilita soltanto perché un emulator o una fonte esterna presenta un comportamento differente.

---

# 18. Primo obiettivo operativo

Il primo obiettivo è realizzare una **vertical slice giocabile**, mantenendo fin dall'inizio una progettazione compatibile con il Multiplayer.

Google AI Studio deve:

1. Analizzare il repository.
2. Confrontare il codice con questa roadmap.
3. Individuare le funzionalità già presenti.
4. Individuare le lacune reali.
5. Proseguire con l'implementazione della Fase 1.
6. Considerare fin dall'inizio i requisiti architetturali della Fase 2.
7. Proseguire ordinatamente con le fasi successive.

Non iniziare con un nuovo refactoring generale.

Non riscrivere i sistemi già funzionanti senza necessità.

Non introdurre funzionalità estranee alle priorità attuali.

Non chiedere all'utente di ripetere le decisioni già contenute in questa roadmap.

**Obiettivo finale: realizzare un Action RPG cooperativo completo, con contenuti condivisi tra Single Player e Multiplayer, classi riconoscibili, combattimento profondo, dungeon impegnativi, progressione significativa e un'architettura estendibile.**
