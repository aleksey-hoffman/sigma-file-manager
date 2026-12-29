# Registro delle modifiche

## [2.4.0] - December 2026

**Riepilogo:** Trasferimenti che si possono mettere in pausa e riprendere dopo un'interruzione, cestino e ripiano dei file dentro l'app, archivi 7z, RAR e tar che si aprono come cartelle, rinomina in blocco, cronologia di annullamento, filtri di ricerca, dettagli multimediali, foto RAW, zoom delle immagini nell'anteprima rapida, uno strumento che mostra cosa tiene in uso un file, avvio e indicizzazione della ricerca molto più veloci e un sostituto sperimentale delle finestre Apri e Salva su Windows.

- [Nuove funzionalità](#nuove-funzionalità)
  - [Pausa, coda e ripresa dei trasferimenti](#pausa-coda-e-ripresa-dei-trasferimenti)
  - [Cestino](#cestino)
  - [Ripiano dei file](#ripiano-dei-file)
  - [Archivi](#archivi)
  - [Rinomina in blocco](#rinomina-in-blocco)
  - [Cronologia di annullamento e ripetizione](#cronologia-di-annullamento-e-ripetizione)
  - [Filtri di ricerca](#filtri-di-ricerca)
  - [Dettagli multimediali](#dettagli-multimediali)
  - [Foto RAW e altre miniature](#foto-raw-e-altre-miniature)
  - [Zoom delle immagini nell'anteprima rapida](#zoom-delle-immagini-nellanteprima-rapida)
  - [Sbloccare i file in uso](#sbloccare-i-file-in-uso)
  - [Elementi fissati](#elementi-fissati)
  - [Finestre Apri e Salva](#finestre-apri-e-salva)
- [Nuove impostazioni](#nuove-impostazioni)
- [Nuove scorciatoie](#nuove-scorciatoie)
- [Nuove lingue](#nuove-lingue)
- [Prestazioni](#prestazioni)
- [Miglioramenti UX](#miglioramenti-ux)
  - [Operazioni sui file](#operazioni-sui-file)
  - [Ricerca globale](#ricerca-globale)
  - [Opzioni delle cartelle e vista divisa](#opzioni-delle-cartelle-e-vista-divisa)
  - [Unità e posizioni di rete](#unità-e-posizioni-di-rete)
  - [Integrazione con Windows](#integrazione-con-windows)
  - [macOS](#macos)
  - [Estensioni](#estensioni)
  - [Accessibilità e lingue da destra a sinistra](#accessibilità-e-lingue-da-destra-a-sinistra)
- [Miglioramenti dell'interfaccia](#miglioramenti-dellinterfaccia)
- [Sicurezza](#sicurezza)
- [Correzioni di bug](#correzioni-di-bug)

### Nuove funzionalità

#### Pausa, coda e ripresa dei trasferimenti

Controlla copie e spostamenti in corso dal centro stato.

- **Pausa e ripresa**: metti in pausa un trasferimento o tutti e riprendili quando vuoi;
- **Coda**: i trasferimenti grandi sulla stessa unità vengono eseguiti uno dopo l'altro invece di rallentarsi a vicenda; cambia l'ordine o avviane uno subito;
- **Limite di velocità**: limita la velocità di tutti i trasferimenti insieme, anche mentre sono in corso;
- **Ripresa dopo un'interruzione**: se l'app o il computer si ferma a metà di un trasferimento, o un'unità viene scollegata, riprendi da dove si era fermato oppure elimina i file incompleti e tieni quelli completati;
- **Avanzamento per dimensione**: i trasferimenti mostrano la quantità di dati copiati, la velocità e il tempo rimanente, quindi un singolo file grande non sembra più bloccato;
- **Uscita sicura**: uscendo dall'area di notifica durante un trasferimento, l'app chiede se uscire subito o al termine;

![transfers](./public/changelog/assets/2.4.0/transfers.webp)

#### Cestino

Apri il cestino dalla barra laterale o con `Alt+6` come una normale scheda del navigatore.

- **Ripristino**: rimetti gli elementi nella posizione originale, oppure copiali e spostali altrove;
- **Pulizia**: elimina definitivamente gli elementi selezionati o rimuovi tutto con `Svuota cestino`;
- **Dettagli**: vedi da dove e quando è stato eliminato ogni elemento;
- **Sempre aggiornato**: l'elenco e l'icona nella barra laterale seguono le modifiche fatte in altre app;

Su macOS, per vedere il cestino serve l'accesso completo al disco.

![recycle-bin](./public/changelog/assets/2.4.0/recycle-bin.webp)

#### Ripiano dei file

Raccogli file e cartelle da posizioni diverse sul ripiano nella barra laterale, poi copiali o spostali insieme.

- **Aggiungere elementi**: trascinali sul ripiano dal navigatore o da altre app, premi `Ctrl+D` o usa `Aggiungi al ripiano` nel menu contestuale;
- **Usarli**: trascina fuori gli elementi uno alla volta o insieme, copiali o spostali nella cartella aperta, condividili o eliminali;
- **Tenerlo aperto**: fissa il pannello del ripiano perché resti aperto mentre navighi; premi `Alt+7` per aprirlo o chiuderlo;

Il ripiano conserva i suoi elementi dopo un riavvio.

![shelf](./public/changelog/assets/2.4.0/shelf.webp)

#### Archivi

- **Più formati**: estrai archivi 7z, RAR e tar, compresi gz, bz2, xz e zst; crea archivi 7z e tar.gz oltre a zip. Alcuni archivi RAR, come quelli cifrati, richiedono 7-Zip o WinRAR sul computer;
- **Aprire come cartelle**: fai doppio clic su un archivio per guardarci dentro, aprire i file e copiare o trascinare fuori gli elementi senza estrarre tutto. Il contenuto di un archivio non può essere modificato;

Per aprire gli archivi nel programma predefinito, disattiva `Impostazioni > Generale > Vista file > Apri gli archivi come cartelle`.

![open-archive](./public/changelog/assets/2.4.0/open-archive.webp)

#### Rinomina in blocco

Seleziona più elementi e premi `F2` per rinominarli tutti insieme.

- **Regole**: combina trova e sostituisci (anche con espressioni regolari), modelli di nome con contatore, data o cartella superiore, inserimento e rimozione di testo e maiuscole/minuscole;
- **Anteprima dal vivo**: vedi tutti i nuovi nomi prima di qualsiasi modifica, con conflitti e nomi non validi segnalati;
- **Sicura**: i file esistenti non vengono mai sovrascritti, gli elementi possono scambiarsi i nomi e l'intera rinomina si annulla in un solo passaggio;

![bulk-rename](./public/changelog/assets/2.4.0/bulk-rename.webp)

#### Cronologia di annullamento e ripetizione

L'annullamento non è più limitato al pulsante nella notifica.

- **Annulla**: premi `Ctrl+Z` per tornare indietro tra le ultime 100 operazioni sui file: copia, creazione, rinomina, spostamento e spostamento nel cestino;
- **Ripeti**: premi `Ctrl+Y` o `Ctrl+Shift+Z` per eseguirle di nuovo;
- **Gli elementi modificati restano**: l'annullamento non tocca gli elementi cambiati nel frattempo;

La cronologia resta fino alla chiusura dell'app. Gli elementi sostituiti non possono essere recuperati.

#### Filtri di ricerca

Restringi i risultati della ricerca globale e della ricerca rapida aggiungendo filtri alla richiesta.

- **Per tipo**: `kind:image`, `kind:video`, `kind:audio`, `kind:document`, `kind:archive`, `kind:code`, `kind:app`, `kind:font`, `kind:folder`;
- **Per estensione**: `ext:pdf`;
- **Escludere**: aggiungi un segno meno per tralasciare degli elementi, ad esempio `-ext:tmp`;
- **Testo esatto**: metti il testo tra virgolette per cercarlo esattamente come scritto;

I suggerimenti compaiono mentre scrivi. Nella ricerca globale, usa un filtro senza nome per vedere gli elementi corrispondenti più recenti.

![search-filters](./public/changelog/assets/2.4.0/search-filters.webp)

#### Dettagli multimediali

Consulta i dettagli di immagini, video e file audio senza aprirli.

- **Pannello informativo**: dimensioni, durata, data di scatto, fotocamera, obiettivo, esposizione, artista, album, codec, velocità in bit e altro;
- **Colonne dell'elenco**: aggiungi le colonne `Dimensioni`, `Durata`, `Data di scatto`, `Fotocamera`, `Artista`, `Album` e `Velocità in bit` e ordina in base a esse;
- **Durata totale**: seleziona più brani o video per vedere quanto durano insieme;

![media-columns-menu](./public/changelog/assets/2.4.0/media-columns-menu.webp)

![media-columns-music](./public/changelog/assets/2.4.0/media-columns-music.webp)

#### Foto RAW e altre miniature

- **Foto RAW**: DNG, CR2, CR3, NEF, ARW, ORF, RAF, RW2 e altri formati RAW ora hanno le miniature e si aprono nell'anteprima rapida, usando l'anteprima che la fotocamera salva nel file;
- **Miniature di Windows**: i file che l'app non può mostrare da sola, come HEIC, PSD, documenti e video HEVC o FLV, hanno le stesse miniature di Esplora file. Alcuni formati richiedono un codec o un'altra app;
- **Senza ritaglio**: se vuoi, mostra l'immagine o il video per intero nelle miniature della griglia e nel pannello informativo invece di ritagliarli;

#### Zoom delle immagini nell'anteprima rapida

- **Zoom**: usa la rotellina del mouse o `+` e `-`; fai doppio clic per passare dalla dimensione adattata al 100%, oppure premi `0` e `1`;
- **Spostamento**: trascina un'immagine ingrandita per spostarla;
- **Barra informativa**: una nuova barra mostra nome del file, dimensioni, peso e posizione, con i pulsanti per lo zoom e lo schermo intero;
- **Striscia dei file**: la striscia delle miniature è più piccola e si può nascondere con `T`;
- **TIFF**: le immagini TIFF ora si aprono su Windows e Linux;

![quick-view-zoom](./public/changelog/assets/2.4.0/quick-view-zoom.webp)

#### Sbloccare i file in uso

Scopri cosa impedisce di rinominare, spostare o eliminare un file o una cartella.

- **Vedere i processi**: scegli `Sblocca` nel menu contestuale per elencare i processi che usano l'elemento;
- **Liberare l'elemento**: termina un processo oppure, su Windows, chiudi solo i suoi handle;
- **Da un errore**: quando un'operazione non riesce perché un elemento è in uso, la notifica ha un pulsante che apre la stessa finestra;

![unlock](./public/changelog/assets/2.4.0/unlock.webp)

#### Elementi fissati

Tieni file e cartelle importanti in cima alla loro cartella con `Fissa in alto` nel menu contestuale. I preferiti possono essere fissati automaticamente dalle impostazioni.

#### Finestre Apri e Salva

Sperimentale. Su Windows, usa Sigma File Manager quando altre app chiedono di aprire un file, salvarlo o selezionare una cartella.

- **Schede e posizioni**: la finestra mostra come schede le cartelle aperte nell'app, le cartelle recenti dell'app che l'ha aperta, l'accesso rapido e le unità;
- **Anteprime**: per le immagini si apre in griglia, e i file selezionati mostrano un'anteprima;
- **Conflitti di nomi**: quando il nome del file è già usato, la finestra lo segnala subito e ne propone uno libero;
- **Finestra di Windows**: puoi passare alla normale finestra di Windows in qualsiasi momento;

Attivala in `Impostazioni > Sperimentale > Usa Sigma File Manager per le finestre Apri e Salva`. Non è disponibile nelle versioni Microsoft Store, portatile e ARM. Le app eseguite come amministratore e quelle a 32 bit mantengono la finestra di Windows.

![save-dialog](./public/changelog/assets/2.4.0/save-dialog.webp)

### Nuove impostazioni

- **Quando la finestra viene chiusa**: lascia l'app attiva nell'area di notifica o chiudila;
  `Impostazioni > Generale > Quando la finestra viene chiusa`
- **Quando la finestra viene aperta**: ripristina le schede precedenti o inizia con una scheda predefinita;
  `Impostazioni > Schede > Quando la finestra viene aperta`
- **Copia e spostamento**: scegli se i trasferimenti sulla stessa unità procedono a turno e imposta un limite di velocità;
  `Impostazioni > Generale > Copia e spostamento`
- **Animazioni**: scegli animazioni brevi o lunghe. Ora le animazioni sono disattivate per impostazione predefinita;
  `Impostazioni > Aspetto UI > Animazioni`
- **Fissa i preferiti in alto**: mostra i preferiti in una sezione separata in cima alla loro cartella;
  `Impostazioni > Generale > Vista file > Fissa i preferiti in alto`
- **Apri gli archivi come cartelle**: guarda dentro gli archivi nel navigatore o aprili nel programma predefinito;
  `Impostazioni > Generale > Vista file > Apri gli archivi come cartelle`
- **Adattamento delle miniature nella griglia**: ritaglia le miniature per riempire la scheda o mostra l'immagine intera;
  `Impostazioni > Generale > Vista file > Adattamento delle miniature nella griglia`
- **Adattamento di immagini e video**: la stessa scelta per l'anteprima nel pannello informativo;
  `Impostazioni > Aspetto UI > Pannello informativo > Adattamento di immagini e video`
- **Monitora le cartelle utente**: aggiorna l'indice di ricerca quando altre app modificano i file nelle tue cartelle utente;
  `Impostazioni > Ricerca > Ricerca globale > Monitora le cartelle utente`
- **Scarica automaticamente gli aggiornamenti**: ora gli aggiornamenti vengono scaricati in background per impostazione predefinita, e l'app avvisa quando il programma di installazione è pronto;
  `Impostazioni > Informazioni > Aggiornamenti dell'app > Scarica automaticamente gli aggiornamenti`
- **Estensioni della shell escluse**: su Windows, vedi quali estensioni del menu contestuale di altre app sono state escluse perché non rispondevano più, e usale di nuovo;
  `Impostazioni > Generale > Estensioni della shell escluse`

### Nuove scorciatoie

- **Annulla l'ultima operazione sui file** (`Ctrl+Z`);
- **Ripeti l'ultima operazione sui file annullata** (`Ctrl+Y` / `Ctrl+Shift+Z`);
- **Apri il cestino** (`Alt+6`);
- **Apri / chiudi ripiano** (`Alt+7`);
- **Aggiungi gli elementi selezionati al ripiano** (`Ctrl+D`): premi di nuovo per rimuoverli dal ripiano;

### Nuove lingue

- **Ungherese** (`Magyar`): basato sulla traduzione di @berrybeten-hash (`Impostazioni > Generale > Lingua`);

### Prestazioni

- **Avvio**: la finestra appare prima, e le attività in background aspettano che l'app sia pronta;
- **Indicizzazione della ricerca**: l'indice viene aggiornato invece di essere ricostruito, e le scansioni complete sono diverse volte più veloci e hanno una priorità più bassa;
- **Copia e spostamento**: i file piccoli vengono copiati più alla volta;
- **Cestino ed eliminazione**: le selezioni grandi vengono elaborate molto più velocemente;
- **Esplorazione delle cartelle**: selezione, filtri e raggruppamento sono più veloci nelle cartelle grandi. Grazie a @Quantum-Quasar per le idee e le misurazioni;
- **Miniature delle foto**: le miniature delle foto della fotocamera appaiono molto più velocemente;
- **Dimensioni delle cartelle**: le dimensioni calcolate vengono ricordate dopo un riavvio;

### Miglioramenti UX

#### Operazioni sui file

- **Elementi non riusciti**: quando alcuni elementi non riescono, gli altri vengono comunque elaborati e quelli non riusciti sono elencati con il motivo;
- **Riprova come amministratore**: quando Windows nega l'accesso durante una copia o uno spostamento, riprova come amministratore solo per gli elementi negati;
- **Spazio libero**: l'app controlla lo spazio libero prima di copiare;
- **Sospensione**: il computer resta attivo durante i trasferimenti lunghi;
- **Eliminazione definitiva**: mostra l'avanzamento per ogni file e può essere annullata a metà di una cartella grande;
- **Limiti del Cestino**: su Windows, gli elementi che non possono andare nel Cestino vengono individuati prima dell'eliminazione, e l'app spiega il motivo;
- **Conferma**: l'eliminazione di elementi fissati o preferiti ora chiede conferma;
- **Apertura di più file**: i file selezionati vengono aperti insieme, così i lettori multimediali li ricevono tutti;

#### Ricerca globale

- **Risultati migliori**: i file vengono trovati con qualsiasi parte del nome, compresi i nomi cinesi e giapponesi, e i nomi più simili sono elencati per primi;
- **Risultati aggiornati**: le operazioni sui file nell'app aggiornano subito l'indice;
- **Tastiera**: usa i tasti freccia per scegliere un risultato e `Enter` per aprirlo;
- **Unità di rete e WSL**: vengono analizzate solo se le selezioni;

#### Opzioni delle cartelle e vista divisa

- **Opzioni delle cartelle**: il menu ha un nuovo aspetto e si usa interamente da tastiera;
- **Riquadri collegati**: collega o scollega i riquadri con il pulsante sul divisore, separatamente per ogni scheda;
- **Palette dei comandi**: nuovi comandi per layout, elementi nascosti, vista divisa, riquadri collegati e pannelli;

#### Unità e posizioni di rete

- **Posizioni di rete**: la connessione alle condivisioni di rete ora è affidabile e non è più in alfa. SMB è supportato su ogni sistema, SSHFS e NFS su Linux e macOS;
- **Nome del server**: su Windows, inserisci un nome come `\\server` nella barra degli indirizzi per vederne le cartelle condivise;
- **Unità ricollegate**: una scheda che non è riuscita ad aprire una cartella su un'unità scollegata la carica quando l'unità torna disponibile;
- **Espulsione**: una cartella aperta non impedisce più di espellere un'unità su Windows;

#### Integrazione con Windows

- **OneDrive**: esplorare una cartella non scarica più i suoi file, e i file solo online hanno un'icona a forma di nuvola;
- **App Foto**: quando apri un'immagine dall'app, Foto e visualizzatori simili possono passare alla successiva nella cartella;
- **Outlook**: gli allegati possono essere trascinati o incollati da Outlook classico;
- **Menu contestuale**: un'estensione di un'altra app che smette di rispondere non blocca più il menu;

#### macOS

- **Cestino**: i file spostati nel cestino ora si possono ripristinare con l'annullamento;
- **Apri con**: elenca le app installate che possono aprire il file;
- **Volumi**: i volumi non montati possono essere montati dall'app;
- **Scorciatoie**: le etichette mostrano i simboli di Command, Option e Shift;
- **Aggiornamenti**: l'app trova e scarica il dmg adatto;

#### Estensioni

- **Coda di installazione**: installa più estensioni insieme; quelle in attesa si possono annullare;
- **Dimensioni dei download**: la finestra di configurazione mostra la dimensione di ogni strumento richiesto da un'estensione;
- **Disinstallazione**: chiede conferma;

#### Accessibilità e lingue da destra a sinistra

- **Lettori di schermo**: l'elenco e la griglia dei file annunciano nomi, posizione, selezione, ordinamento e stato degli elementi;
- **Focus della tastiera**: `Tab` si ferma su un solo elemento dell'elenco dei file invece che su tutti;
- **Layout da destra a sinistra**: menu, cursori, pannelli e aree di scorrimento ora sono disposti correttamente in persiano, ebraico e urdu;

### Miglioramenti dell'interfaccia

- **Notifiche**: un nuovo aspetto con icone, pulsanti di chiusura e percorsi più brevi;
- **Pagina informativa**: versione dell'app, aggiornamenti, novità e link del progetto sono nella nuova scheda `Informazioni` delle impostazioni; fai clic sulla versione per copiarla nelle segnalazioni di bug;
- **Sfondi**: gli sfondi si alternano con una dissolvenza, e quelli che non si possono scaricare non vengono proposti;
- **Cartelle utente**: il pannello di navigazione mostra le tue cartelle utente in cima all'albero;

### Sicurezza

- **Correzioni di sicurezza**: correzioni per estensioni e archivi (grazie a @EnisAksu e @adityasunny06help-coder per aver segnalato i problemi). L'aggiornamento è consigliato a tutti;

### Correzioni di bug

- **Sostituzione**: corretta la perdita del file originale quando la sostituzione non riesce;
- **Spostamento tra unità**: corretta l'eliminazione dei file aggiunti a una cartella durante il suo spostamento;
- **File modificati**: corretta la sostituzione di file cambiati dopo aver scelto `Sostituisci`;
- **Nomi uguali**: corretto un caso raro in cui due copie o due archivi che ricevevano lo stesso nome nello stesso momento potevano sovrascriversi;
- **Preferiti e tag**: corretta la loro cancellazione all'avvio con un'unità scollegata, e la perdita del legame con gli elementi quando uno spostamento terminava solo in parte;
- **Menu contestuale (Windows)**: corretta l'esecuzione del comando sbagliato con più file selezionati, ad esempio la creazione di un archivio invece di una scansione antivirus;
- **Scorciatoia di eliminazione**: corrette le scorciatoie come `Delete` che agivano sui file selezionati con un menu o un popover aperto;
- **Pulsante Indietro**: corretta l'impossibilità di tornare alla cartella in cui era stata aperta una scheda;
- **Barra degli indirizzi**: corretti i percorsi incollati che si aggiungevano al vecchio percorso e `Enter` ignorato subito dopo aver incollato;
- **Cartelle negate**: corretti percorso, titolo della scheda e pannello informativo che mostravano la cartella precedente quando una cartella non poteva essere aperta;
- **Rinomina**: i nomi riservati da Windows, come `CON`, ora vengono rifiutati, e la rinomina funziona su più unità di rete;
- **Vista divisa**: corretto il divisore che si muoveva nella direzione sbagliata dopo un cambio di scheda, e problemi di selezione nei riquadri;
- **Notifiche**: corretti i pulsanti che non si potevano premere con una finestra di dialogo, un pannello laterale o un menu aperto;
- **Tema delle icone**: corrette le icone colorate dei file che diventavano semplici dopo il primo riavvio di una nuova installazione;
- **Suggerimenti**: corretto un suggerimento della barra laterale che restava sopra l'elenco dei file e bloccava i clic;
- **Estensioni**: corretta la rimozione di un'installazione in corso all'apertura dell'anteprima rapida o della stampa;
- **Aggiornamenti**: corretti i controlli degli aggiornamenti saltati;
- **Avvisi dei software di sicurezza (Windows)**: l'indicizzazione della ricerca e le dimensioni delle cartelle non aprono più le cartelle in cui Windows conserva le password salvate;
- **Tag predefiniti**: corretti i nomi che restavano in inglese nelle altre lingue;
- **Traduzioni**: corrette traduzioni errate e mancanti;

---

## [2.3.0] - November 2026

**Riepilogo:** Pannello di navigazione con albero delle cartelle, opzioni di visualizzazione e raggruppamento per cartella, annullamento delle operazioni sui file, versioni portatile e firmata per Windows, una versione sperimentale con Chromium per Linux, nuovo design di schede, riquadri delle cartelle e dashboard, calcolo più rapido delle dimensioni delle cartelle, operazioni sui file più sicure e maggiore sicurezza delle estensioni.

- [Nuove funzionalità](#nuove-funzionalità)
  - [Pannello di navigazione](#pannello-di-navigazione)
  - [Opzioni delle cartelle e raggruppamento](#opzioni-delle-cartelle-e-raggruppamento)
  - [Annullamento delle operazioni sui file](#annullamento-delle-operazioni-sui-file)
  - [Selezione di più intervalli e da tastiera](#selezione-di-più-intervalli-e-da-tastiera)
  - [Duplica scheda](#duplica-scheda)
  - [Separare le schede della vista divisa](#separare-le-schede-della-vista-divisa)
  - [Versioni portatile e firmata per Windows](#versioni-portatile-e-firmata-per-windows)
  - [Versione con Chromium per Linux](#versione-con-chromium-per-linux)
- [Estensioni](#estensioni)
  - [Sicurezza delle estensioni](#sicurezza-delle-estensioni)
- [Nuove impostazioni](#nuove-impostazioni)
- [Nuove scorciatoie](#nuove-scorciatoie)
- [Nuove lingue](#nuove-lingue)
- [Miglioramenti UX](#miglioramenti-ux)
  - [Dashboard](#dashboard)
  - [Appunti](#appunti)
  - [Dimensioni delle cartelle](#dimensioni-delle-cartelle)
  - [Accesso rapido e tag](#accesso-rapido-e-tag)
  - [Archivi](#archivi)
  - [Percorsi, terminale e impostazioni](#percorsi-terminale-e-impostazioni)
- [Miglioramenti dell'interfaccia](#miglioramenti-dellinterfaccia)
- [Correzioni di bug](#correzioni-di-bug)

### Nuove funzionalità

#### Pannello di navigazione

Un pannello di larghezza regolabile sul lato sinistro del navigatore. Si apre con il pulsante `Pannello di navigazione` nella barra degli strumenti della finestra.

- **Albero**: esplora l'albero delle cartelle di tutte le unità e località, sincronizzato con il riquadro attivo; le cartelle superiori espanse restano fissate in alto durante lo scorrimento;
- **Accesso rapido**: visualizza e gestisci gli elementi preferiti e taggati accanto all'elenco dei file;
- **Operazioni sui file**: le cartelle dell'albero supportano i menu contestuali e il trascinamento;
- **Tastiera**: `Ctrl+Left` / `Ctrl+Right` spostano lo stato attivo tra il pannello di navigazione e i riquadri dei file; nell'albero i tasti freccia scorrono le cartelle espanse, `Space` espande o comprime una cartella e `Enter` la apre anche nel riquadro attivo;

![navigation-panel](./public/changelog/assets/2.3.0/navigation-panel.webp)

#### Opzioni delle cartelle e raggruppamento

Ogni cartella ora ricorda layout, ordinamento, raggruppamento e visualizzazione degli elementi nascosti. Si modificano nel nuovo menu `Opzioni di questa cartella`, accanto alla ricerca rapida. Nella vista divisa ogni riquadro ha il proprio menu.

- **Raggruppa**: raggruppa gli elementi per `Tipo` o `Modificato`, oppure scegli `Nessuno`; le intestazioni dei gruppi sono visibili sia in elenco sia in griglia;
- **Ordinamento unico**: con `Nessuno` le cartelle non restano più sopra i file, quindi l'ordinamento per data o dimensione vale per tutti gli elementi;
- **Valori predefiniti**: usa `Imposta le opzioni attuali come predefinite` per rendere predefinite le opzioni di una cartella, oppure `Reimposta le impostazioni predefinite` per rimuovere le opzioni proprie della cartella;

![folder-options](./public/changelog/assets/2.3.0/folder-options.webp)

![group-by](./public/changelog/assets/2.3.0/group-by.webp)

#### Annullamento delle operazioni sui file

Dopo aver rinominato, spostato o cestinato elementi, la notifica mostra il pulsante `Annulla operazione`. Per il cestino non è disponibile su macOS. La notifica mostra anche i percorsi degli elementi interessati, con il percorso precedente e quello nuovo degli elementi rinominati o spostati.

#### Selezione di più intervalli e da tastiera

Seleziona più gruppi di file senza perdere la selezione corrente.

- **Più intervalli**: tieni premuto `Ctrl+Shift` e fai clic per aggiungere un altro intervallo alla selezione;
- **Selezione da tastiera**: tieni premuto `Shift` e premi i tasti freccia per estendere o ridurre la selezione;

#### Duplica scheda

Duplica una scheda dal suo menu contestuale oppure premi `Ctrl+Alt+T` per duplicare quella attuale.

#### Separare le schede della vista divisa

Fai clic con il tasto destro su una scheda della vista divisa e scegli `Separa schede` per aprire ogni riquadro in una scheda propria.

![duplicate-and-separate-tabs](./public/changelog/assets/2.3.0/duplicate-and-separate-tabs.webp)

#### Versioni portatile e firmata per Windows

- **Versione portatile (sperimentale)**: esegui l'app senza installarla; i dati sono conservati nella cartella `sigma-file-manager-data` accanto all'app. Richiede WebView2, incluso in Windows 11;
- **Aggiornamenti della versione portatile**: la nuova versione viene scaricata nella cartella dell'app e sostituisci tu quella vecchia; la cartella dei dati viene mantenuta;
- **Versioni firmate**: il programma di installazione per Windows e l'app portatile ora sono firmati digitalmente, con firma gratuita fornita da SignPath.io e certificato di SignPath Foundation;

#### Versione con Chromium per Linux

Un AppImage sperimentale che include Chromium invece di usare WebKitGTK, per i sistemi in cui la versione normale è lenta. Le normali versioni per Linux sono ancora disponibili.

- **Requisiti**: serve X11 o XWayland; il download è più grande, circa 175 MB;
- **Aggiornamenti separati**: ogni AppImage si aggiorna alla propria versione;
- **Dati portatili**: crea una cartella `sigma-file-manager-data` accanto a uno degli AppImage per conservarvi i dati;

### Estensioni

#### Sicurezza delle estensioni

Le estensioni sono isolate più rigorosamente dall'app e dalla rete.

- **Accesso alla rete**: il codice delle estensioni non può più connettersi direttamente alla rete; le richieste passano per l'API HTTP e il suo elenco di host consentiti. Le viste incorporate possono ancora caricare immagini, caratteri e stili remoti;
- **Pagine della barra laterale**: le pagine HTML delle estensioni ora vengono eseguite in una sandbox senza accesso all'app né alla rete;
- **Permessi**: i permessi per i comandi della shell ora sono verificati nel backend dell'app in base al manifesto dell'estensione installata;
- **Download**: i download delle estensioni non possono più raggiungere indirizzi di reti private tramite reindirizzamenti o modifiche DNS;

### Nuove impostazioni

- **Pagina di avvio**: scegli la pagina da mostrare all'avvio dell'app oppure riapri l'ultima;
  `Impostazioni > Generale > Pagina di avvio`
- **Terminale predefinito**: scegli il terminale per `Apri nel terminale` e `Alt+T`, oppure inserisci un comando personalizzato;
  `Impostazioni > Generale > Terminale predefinito`
- **Cartella predefinita**: scegli la cartella per le nuove schede: cartella utente, località o una cartella personalizzata;
  `Impostazioni > Schede > Cartella predefinita`
- **Raggruppa**: scegli il raggruppamento predefinito per tutte le cartelle;
  `Impostazioni > Aspetto dell'interfaccia > Raggruppa`
- **Anteprima automatica**: scegli quali tipi di file caricano un'anteprima nel pannello informativo quando vengono selezionati; gli altri mostrano il pulsante `Carica anteprima`;
  `Impostazioni > Aspetto dell'interfaccia > Pannello informativo > Anteprima automatica`
- **Limite per file grandi**: non caricare automaticamente PDF e immagini a dimensione intera oltre questa dimensione;
  `Impostazioni > Aspetto dell'interfaccia > Pannello informativo > Limite per file grandi`
- **Fondi con**: fondi l'effetto di sfondo con l'interfaccia o con un colore di riempimento a scelta; è stata aggiunta la modalità `Scherma lineare (aggiungi)`;
  `Impostazioni > Aspetto dell'interfaccia > Effetti visivi > Fondi con`

![startup-page-setting](./public/changelog/assets/2.3.0/startup-page-setting.webp)

![default-directory-setting](./public/changelog/assets/2.3.0/default-directory-setting.webp)

### Nuove scorciatoie

- **Pannello di navigazione** (`Alt+Q`): mostra o nasconde il pannello di navigazione;
- **Pannello informativo** (`Alt+E`): mostra o nasconde il pannello informativo;
- **Spostarsi tra i riquadri** (`Ctrl+Left` / `Ctrl+Right`): seleziona l'elemento sulla stessa riga dell'altro riquadro e ora sposta lo stato attivo anche sul pannello di navigazione;
- **Passa alla scheda successiva / precedente** (`Ctrl+Tab` / `Ctrl+Shift+Tab`): passa da una scheda aperta all'altra;
- **Duplica la scheda attuale** (`Ctrl+Alt+T`): apri una copia della scheda attuale;
- **Apri una nuova scheda** (`Ctrl+T`): ora apre la cartella predefinita, come il pulsante più nella barra delle schede, invece della cartella attuale;

### Nuove lingue

- **Armeno** (`Հայերեն`): traduzione completa (`Impostazioni > Generale > Lingua`);

### Miglioramenti UX

#### Dashboard

La pagina della dashboard ha un nuovo design con una panoramica degli elementi preferiti, taggati, frequenti e visti di recente.

- **Barra laterale dei tag**: cerca, crea, rinomina, ricolora, elimina e riordina i tag;
- **Elementi taggati**: filtra per tipo, ordina e passa tra elenco e griglia;
- **Riquadri degli elementi**: mostrano anteprima, dimensione e percorso e hanno un pulsante che apre la cartella contenitore;
- **Conferma**: svuotare un elenco o eliminare un tag ora richiede conferma;

![dashboard-tagged](./public/changelog/assets/2.3.0/dashboard-tagged.webp)

![dashboard-tagged-grid](./public/changelog/assets/2.3.0/dashboard-tagged-grid.webp)

#### Appunti

- **Elementi da altre applicazioni**: i file e le immagini copiati in altre applicazioni ora hanno un proprio widget compatto che mostra l'app di origine;
- **Opzioni di trasferimento**: incolla gli elementi uno alla volta, incollali tutti o trascinali ovunque nel navigatore;
- **Elenco degli appunti**: l'elenco degli elementi preparati ha un nuovo design con anteprime, percorsi completi e dimensioni dei file;

![external-clipboard](./public/changelog/assets/2.3.0/external-clipboard.webp)

#### Dimensioni delle cartelle

Le dimensioni delle cartelle vengono calcolate più rapidamente e non rallentano più la navigazione.

- **Prima le cartelle visibili**: le cartelle sullo schermo vengono calcolate per prime;
- **Calcolo parallelo**: le cartelle grandi vengono analizzate da più thread a bassa priorità e le dimensioni delle sottocartelle vengono salvate durante il processo;
- **Dimensioni parziali**: quando un'analisi rapida esaurisce il tempo, la dimensione contata viene mostrata come minimo, ad esempio `14.2 GB+`;
- **Avanzamento in tempo reale**: `Ottieni dimensioni` mostra la dimensione mentre cresce e può essere annullato in qualsiasi momento;
- **Cartelle illeggibili**: le cartelle che non possono essere lette vengono segnalate invece di mostrare `0 B`;

![folder-size](./public/changelog/assets/2.3.0/folder-size.webp)

#### Accesso rapido e tag

- **Riordino**: trascina sezioni ed elementi nel pannello di accesso rapido per riordinarli;
- **Ordine dei tag**: trascina i tag nell'editor per cambiare l'ordine in cui vengono mostrati;
- **Colonna dei tag**: mostra tutti i tag che ci stanno invece del solo primo;

![quick-access-and-tags](./public/changelog/assets/2.3.0/quick-access-and-tags.webp)

#### Archivi

- **Conflitti**: l'estrazione chiede cosa fare con i file già esistenti;
- **Cartella radice**: `Estrai qui` ora mantiene la cartella radice dell'archivio;
- **Pulizia**: i file lasciati da un'estrazione non riuscita vengono rimossi;

#### Percorsi, terminale e impostazioni

- **Percorso utente**: `~` viene espanso nella cartella utente nella barra degli indirizzi, nei percorsi incollati e nell'impostazione della cartella predefinita;
- **Apri nel terminale**: il terminale predefinito è il primo nel menu `Apri nel terminale`, e i suggerimenti spiegano come aprire qualsiasi terminale come amministratore (tieni premuto `Shift`);
- **Ricerca nelle impostazioni**: le scorciatoie corrispondenti ora compaiono nei risultati;
- **Pannello informativo**: il navigatore ricorda se il pannello informativo è visibile;
- **Unità di rete**: su Windows, spostando nel cestino elementi da posizioni senza Cestino viene chiesta conferma prima dell'eliminazione definitiva;
- **Recupero dei dati**: le impostazioni e gli spazi di lavoro danneggiati vengono ripristinati da un backup all'avvio, con una notifica;

![settings-search](./public/changelog/assets/2.3.0/settings-search.webp)

### Miglioramenti dell'interfaccia

- **Barra delle schede**: le schede si trovano in un'unica barra con bordo e mostrano icone di cartella, unità o ricerca; quelle della vista divisa mostrano entrambe le cartelle con un separatore;
- **Riquadri delle cartelle**: nella griglia hanno la forma di una cartella e un indicatore a punti che mostra la dimensione su una scala da KB a TB; funziona con icone integrate, di sistema e delle estensioni;
- **Layout a griglia**: più pulito e con spaziatura uniforme;

![tab-bar-redesign](./public/changelog/assets/2.3.0/tab-bar-redesign.webp)

![folder-cards](./public/changelog/assets/2.3.0/folder-cards.webp)

### Correzioni di bug

- **Estrazione archivi**: corretto il posizionamento dei file fuori dalle loro cartelle quando un archivio ha più elementi al primo livello;
- **Compressione archivi**: corretto l'errore nella compressione di cartelle con collegamenti interrotti o collegamenti a cartelle;
- **Sostituisci**: corretto `Sostituisci`, che eliminava una cartella contenente l'elemento copiato o spostato;
- **Collegamenti**: corretto il fatto che copia e unione seguissero i collegamenti invece di mantenerli e che i collegamenti interrotti non si potessero copiare, spostare, rinominare o eliminare;
- **Annullamento**: corretto il fatto che l'annullamento non fermasse una copia a metà di un file grande o di un'unione;
- **Taglia e incolla**: corretto il fatto che gli elementi tagliati venissero copiati invece che spostati su Linux e macOS;
- **Nomi dei file**: corretto il fatto che le barre rovesciate nei nomi venissero lette come separatori di percorso su Linux e macOS;
- **Rinomina**: corretta l'impossibilità di cambiare solo maiuscole e minuscole di un nome e l'accettazione di nomi con separatori di percorso;
- **Elementi spostati**: corretto il fatto che preferiti, tag, cronologia e schede mantenessero i vecchi percorsi;
- **Condivisioni SMB**: corretto l'errore nello spostamento nel cestino per le cartelle di rete;
- **Ricerca rapida**: corretto il fatto che punti, trattini, spazi e altri segni venissero esclusi dalla ricerca;
- **Aggiornamento delle cartelle**: corretto il mancato aggiornamento dei riquadri con la stessa cartella quando uno di essi cambiava cartella, e lo sfarfallio del numero di elementi e dello stato dei collegamenti;
- **Unità scollegate**: corretto il vecchio elenco di file che restava visibile dopo lo smontaggio o l'espulsione di un'unità;
- **Riquadro attivo**: corretto il clic sull'area vuota che non attivava il riquadro;
- **Icone personalizzate**: corretto lo sfarfallio delle icone al primo caricamento;
- **Unità nella barra laterale**: corretta la mancata apertura in una nuova scheda con il clic centrale;
- **Cursore di trascinamento**: corretto il cursore che restava bloccato dopo il trascinamento rapido di una scheda o colonna;
- **Stato della finestra**: corretta la dimensione errata dopo schermo intero, ingrandimento e ancoraggio, e il doppio clic sulla parte superiore che non ingrandiva la finestra;
- **Condivisione LAN**: corretto il fatto che i caricamenti grandi venissero tenuti in memoria;
- **Temi (Linux)**: corretto un arresto anomalo al cambio di tema con la composizione disattivata;
- **Flatpak (Linux)**: corretto un arresto anomalo all'avvio e aggiornato l'ambiente GNOME obsoleto;
- **Date**: corrette le date vuote quando la lingua di sistema è `C`;
- **Traduzioni**: corrette etichette brevi errate in molte lingue;

---

## [2.2.0] - July 2026

**Riepilogo:** Integrazione degli appunti di sistema con altre applicazioni, selezione a riquadro, vista divisa collegata, gestione dei collegamenti, archivi ZIP protetti da password, proprietà native su Windows, nuove API per le estensioni, supporto per l'ebraico e miglioramenti alla navigazione.

- [Nuove funzionalità](#nuove-funzionalità)
  - [Integrazione degli appunti di sistema](#integrazione-degli-appunti-di-sistema)
  - [Selezione a riquadro](#selezione-a-riquadro)
  - [Vista divisa collegata](#vista-divisa-collegata)
  - [Gestione dei collegamenti](#gestione-dei-collegamenti)
  - [Finestra Proprietà nativa](#finestra-proprietà-nativa)
  - [Ridimensionamento e riordino delle colonne della vista elenco](#ridimensionamento-e-riordino-delle-colonne-della-vista-elenco)
  - [Indirizzo radice Posizioni](#indirizzo-radice-posizioni)
- [Estensioni](#estensioni)
  - [API e viste delle estensioni](#api-e-viste-delle-estensioni)
- [Nuove impostazioni](#nuove-impostazioni)
- [Nuove scorciatoie](#nuove-scorciatoie)
- [Nuove lingue](#nuove-lingue)
- [Miglioramenti UX](#miglioramenti-ux)
  - [Estrazione archivi](#estrazione-archivi)
  - [Ordinamento griglia](#ordinamento-griglia)
  - [Estensioni shell](#estensioni-shell)
  - [Memoria di sessione](#memoria-di-sessione)
  - [Prestazioni del navigatore](#prestazioni-del-navigatore)
  - [Pagina home e menu contestuali](#pagina-home-e-menu-contestuali)
- [Miglioramenti dell'interfaccia](#miglioramenti-dellinterfaccia)
- [Correzioni di bug](#correzioni-di-bug)

### Nuove funzionalità

#### Integrazione degli appunti di sistema

Copia e incolla file, cartelle e immagini tra Sigma File Manager e altre applicazioni tramite gli appunti di sistema.

- **Trasferimento di file tra applicazioni**: copia o taglia elementi in SFM e incollali in applicazioni come Esplora file, oppure incolla nel navigatore percorsi e file copiati da altre applicazioni con `Ctrl+V`;
- **Incolla immagini**: incolla direttamente in una cartella le immagini copiate da browser e altre applicazioni;
- **Risoluzione dei conflitti**: quando gli elementi incollati esistono già, scegli `Rinomina` o `Unisci` e risolvi ogni conflitto con Sostituisci, Salta, Mantieni entrambi o Applica a tutti;
- **Barra degli strumenti degli appunti**: mostra facoltativamente un'anteprima delle immagini e dei percorsi di file copiati da altre applicazioni;

La visibilità della barra degli strumenti può essere controllata in `Impostazioni > Aspetto dell'interfaccia > Appunti`. Incollare con `Ctrl+V` funziona anche quando la barra degli strumenti è nascosta.

![system-clipboard](./public/changelog/assets/2.2.0/system-clipboard.webp)

#### Selezione a riquadro

Trascina sullo spazio vuoto del navigatore per selezionare più elementi con un riquadro di selezione.

- **Modificatori**: tieni premuto `Ctrl` o `Shift` per aggiungere alla selezione corrente; tieni premuto `Alt` per invertire;
- **Selezione più agevole**: aumenta facoltativamente la spaziatura di elenchi e griglie per avere più spazio da cui iniziare il trascinamento;

Abilita in `Impostazioni > Generale > Vista file > Abilita selezione a riquadro`.

![box-selection](./public/changelog/assets/2.2.0/box-selection.webp)

#### Vista divisa collegata

La nuova modalità di vista divisa `Collegata` offre un flusso di lavoro a colonne più semplice: facendo clic su una cartella nel primo riquadro, il suo contenuto viene mostrato nel secondo.

La modalità indipendente `Divisa` rimane invariata. Scegli la modalità dalla voce `Modalità vista divisa` nel menu delle opzioni del navigatore oppure attiva e disattiva la vista divisa con `Ctrl+S`.

Anche l'icona del pannello informazioni è stata aggiornata per distinguerla più facilmente dall'icona della vista divisa.

![linked-split-view](./public/changelog/assets/2.2.0/linked-split-view.webp)

#### Gestione dei collegamenti

Crea e ispeziona collegamenti del file system dal navigatore.

- **Crea collegamento**: crea collegamenti simbolici, collegamenti a file, collegamenti fisici e giunzioni dal menu contestuale (`Crea collegamento`);
- **Colonne dei collegamenti**: colonne facoltative nella vista elenco per Tipo, Collegamenti, Destinazione del collegamento e Stato del collegamento (`Valido`, `Rotto`, `Sconosciuto`, `Non supportato`);
- **Comportamento all'apertura**: i collegamenti alle directory e le cartelle collegate simbolicamente portano alle rispettive destinazioni; le altre destinazioni si aprono con l'applicazione predefinita;

![link-handling](./public/changelog/assets/2.2.0/link-handling.webp)

#### Finestra Proprietà nativa

Su Windows, apri la finestra di dialogo nativa delle proprietà di sistema per gli elementi selezionati dal menu contestuale, dal menu delle azioni, con `Alt+Enter` o con `Alt` + doppio clic.

![native-properties](./public/changelog/assets/2.2.0/native-properties.webp)

#### Ridimensionamento e riordino delle colonne della vista elenco

Le colonne della vista elenco possono essere ridimensionate e riordinate in base al tuo modo di lavorare.

- **Ridimensiona**: trascina i bordi delle colonne per modificarne la larghezza;
- **Ordine e visibilità**: gestisci l'ordine e la visibilità dal menu `Colonne` nell'intestazione dell'elenco;
- **Opzioni di larghezza**: `Riempi la larghezza disponibile` e `Imposta larghezze minime`;

![list-column-resize](./public/changelog/assets/2.2.0/list-column-resize.webp)

#### Indirizzo radice Posizioni

L'indirizzo radice `Posizioni` elenca le unità e le posizioni virtuali, consentendo di passare più rapidamente da una all'altra.

- **Barra degli indirizzi**: risali di un livello dalla radice di un'unità oppure apri `Posizioni` dalla barra o dall'editor degli indirizzi;
- **Preferiti ed etichette**: `Posizioni` può essere aggiunto ai preferiti ed etichettato come qualsiasi altra directory;
- **Vista divisa**: particolarmente utile per cambiare unità tra i riquadri senza lasciare il navigatore;

![root-locations-address](./public/changelog/assets/2.2.0/root-locations-address.webp)

### Estensioni

#### API e viste delle estensioni

Le estensioni dispongono di nuove funzioni di integrazione con l'applicazione e di nuovi componenti per l'interfaccia.

- **Binari locali**: configura le dipendenze delle estensioni tramite l'installazione automatica o selezionando manualmente i binari locali (`Estensioni > Dipendenze`);
- **Richieste HTTP**: le estensioni possono effettuare richieste HTTP agli host consentiti dal proprio manifest;
- **Controllo della vista**: le estensioni possono applicare le preferenze di disposizione e ordinamento del navigatore (con il permesso per la vista);
- **API degli appunti**: le estensioni possono leggere e scrivere gli appunti (con permesso);
- **Vista elenco e dettagli**: nuovo schema di interfaccia per le estensioni con un elenco in cui è possibile effettuare ricerche e un riquadro dei dettagli;

![extension-local-binaries](./public/changelog/assets/2.2.0/extension-local-binaries.webp)

![extension-dependency-config](./public/changelog/assets/2.2.0/extension-dependency-config.webp)

![extension-list-detail](./public/changelog/assets/2.2.0/extension-list-detail.webp)

![extension-http-api](./public/changelog/assets/2.2.0/extension-http-api.webp)

### Nuove impostazioni

- **Abilita selezione a riquadro**: trascina lo spazio vuoto per selezionare più elementi;
  `Impostazioni > Generale > Vista file > Abilita selezione a riquadro`
- **Aumenta gli spazi della vista file**: aggiungi più spazio a elenchi e griglie per facilitare la selezione;
  `Impostazioni > Generale > Vista file > Aumenta gli spazi della vista file`
- **Mantieni la finestra Anteprima rapida in memoria**: mantieni l'Anteprima rapida caricata così si apre all'istante (usa circa 200 MB);
  `Impostazioni > Generale > Prestazioni > Mantieni la finestra Anteprima rapida in memoria`
- **Mantieni la finestra Stampa in memoria**: mantieni la finestra Stampa caricata così si apre all'istante (usa circa 200 MB);
  `Impostazioni > Generale > Prestazioni > Mantieni la finestra Stampa in memoria`
- **Barra degli strumenti degli appunti per immagini esterne**: mostra la barra degli strumenti degli appunti per le immagini copiate in altre applicazioni;
  `Impostazioni > Aspetto dell'interfaccia > Appunti`
- **Barra degli strumenti degli appunti per percorsi esterni**: mostra la barra degli strumenti degli appunti per i percorsi di file copiati in altre applicazioni;
  `Impostazioni > Aspetto dell'interfaccia > Appunti`
- **Dimensione dinamica del pannello informazioni**: adatta automaticamente le dimensioni del pannello informazioni; per disattivare questa opzione, ridimensionalo manualmente;
  `Impostazioni > Aspetto dell'interfaccia > Pannello informazioni > Dimensione dinamica del pannello informazioni`
- **Mostra immagine a dimensione piena nell'anteprima del pannello informazioni**: mostra immagini a piena risoluzione nel pannello informazioni;
  `Impostazioni > Aspetto dell'interfaccia > Pannello informazioni > Mostra immagine a dimensione piena nell'anteprima del pannello informazioni`
- **Disattiva l'audio dell'anteprima video per impostazione predefinita**: disattiva l'audio delle anteprime video del pannello informazioni durante la navigazione;
  `Impostazioni > Aspetto dell'interfaccia > Pannello informazioni > Disattiva l'audio dell'anteprima video per impostazione predefinita`
- **Riproduci automaticamente le anteprime video**: riproduci automaticamente i video nel pannello informazioni quando selezionati;
  `Impostazioni > Aspetto dell'interfaccia > Pannello informazioni > Riproduci automaticamente le anteprime video`

### Nuove scorciatoie

- **Proprietà native** (`Alt+Enter`): apri la finestra Proprietà nativa per gli elementi selezionati su Windows;

### Nuove lingue

- **Ebraico** (`עברית`): traduzione completa con supporto per le interfacce da destra a sinistra (`Impostazioni > Generale > Lingua`);

### Miglioramenti UX

#### Estrazione archivi

L'estrazione dei file ZIP ora supporta archivi crittografati e nomi di file con codifiche diverse da UTF-8.

- **ZIP protetto da password**: inserisci la password dell'archivio quando l'estrazione la richiede;
- **Codifica dei nomi file**: scegli la codifica in `Opzioni di estrazione archivi`; viene privilegiato il rilevamento automatico, con gruppi di codifiche regionali come alternative;

![archive-extraction-options](./public/changelog/assets/2.2.0/archive-extraction-options.webp)

![archive-extraction-encoding](./public/changelog/assets/2.2.0/archive-extraction-encoding.webp)

#### Ordinamento griglia

La vista a griglia dispone ora di controlli di ordinamento dedicati nel menu delle opzioni del navigatore.

- **Ordina per**: Nome, Elementi, Dimensione, Modificato, Creato, Etichette, Tipo, Collegamenti e Stato del collegamento;
- **Direzione**: crescente o decrescente, memorizzata separatamente dall'ordinamento della vista elenco;

![grid-sorting](./public/changelog/assets/2.2.0/grid-sorting.webp)

#### Estensioni shell

Il menu contestuale può caricare in `Estensioni shell` le azioni moderne della shell registrate da altre applicazioni.

![shell-extensions](./public/changelog/assets/2.2.0/shell-extensions.webp)

#### Memoria di sessione

Le posizioni di scorrimento e le schede attive vengono ripristinate quando torni a una pagina o a un riquadro durante la stessa sessione.

#### Prestazioni del navigatore

La navigazione nelle cartelle di grandi dimensioni e tra i contenuti multimediali è ora più veloce e richiede meno memoria.

- **Caricamento iniziale**: le directory vengono visualizzate più rapidamente al primo accesso;
- **Caricamento icone**: le icone personalizzate e di sistema appaiono con meno ritardo;
- **Scorrimento elenco**: scorrimento più fluido nelle directory grandi;
- **Anteprime multimediali**: le anteprime di immagini, GIF e video sono più reattive e usano meno memoria;
- **Indicizzazione**: indicizzazione della ricerca globale più stabile;

#### Pagina home e menu contestuali

- **Disconnetti**: disconnetti le unità di rete o rimovibili dal menu contestuale quando il sistema lo consente;
- **Chiudi tutti i duplicati**: la voce `Chiudi tutti i duplicati` del menu delle schede ora chiude tutti i percorsi duplicati nell'area di lavoro, non solo quelli duplicati rispetto alla scheda corrente;
- **Deselezione con il pulsante destro**: facendo clic con il pulsante destro su un'area vuota del navigatore, la selezione corrente viene annullata prima di aprire il menu contestuale dello sfondo;
- **Azioni della pagina iniziale**: i menu contestuali della pagina iniziale si chiudono dopo la selezione di un'azione, `Apri in una nuova scheda` apre il navigatore e le nuove schede scorrono fino a diventare visibili;
- **Area di trascinamento della finestra**: nelle barre del titolo in stile Linux, l'area di trascinamento si estende sui pulsanti della barra degli strumenti per facilitare lo spostamento della finestra;

![window-drag-region](./public/changelog/assets/2.2.0/window-drag-region.webp)

### Miglioramenti dell'interfaccia

- **Indicatore del riquadro attivo**: indicatore più evidente del riquadro attivo nella barra di stato quando la vista divisa è attiva;
- **Pannello informazioni ridimensionabile**: trascina per ridimensionare la larghezza del pannello informazioni e la suddivisione anteprima/dettagli;
- **Pannello informazioni compatto**: disposizione più compatta delle proprietà nel pannello informazioni;
- **Azioni del menu contestuale**: `Modifica scheda` viene mostrato come pulsante di azione, con pulsanti di azione più piccoli in generale;
- **Stile del navigatore**: miglioramenti alla disposizione adattiva, allo stato attivo delle schede nella vista divisa e alla vista delle estensioni nella tavolozza dei comandi;
- **Disposizione RTL**: allineamento più pulito per le lingue da destra a sinistra;

![resizable-info-panel](./public/changelog/assets/2.2.0/resizable-info-panel.webp)

![compact-info-panel](./public/changelog/assets/2.2.0/compact-info-panel.webp)

### Correzioni di bug

- **Digita per cercare**: risolto un problema che impediva l'attivazione della ricerca rapida con disposizioni di tastiera non latine;
- **Caricamento delle directory**: risolto il riordinamento delle voci al termine del caricamento di una directory;
- **Icone personalizzate**: eliminato il ritardo evidente nel caricamento delle icone personalizzate;
- **Schede della griglia**: risolto il cambiamento di dimensione delle schede durante il caricamento;
- **Barra di scorrimento della griglia**: risolto un problema per cui la barra di scorrimento rimaneva nascosta dietro le intestazioni fisse;
- **Selezione rapida**: risolto un problema per cui la selezione rapida a volte apriva il file;
- **Scorciatoia del terminale**: risolto un problema per cui `Alt+T` apriva il terminale nella directory corrente anziché per la voce selezionata;
- **Apertura dei file**: risolta l'apertura dei file dalla directory di lavoro errata;
- **Condivisioni SMB**: risolto un problema che impediva di aprire i file nelle condivisioni SMB;
- **Percorsi WSL**: corretta la gestione dei percorsi UNC dell'host WSL su Windows, incluso `//wsl.localhost` come elenco virtuale delle distribuzioni;
- **Gestore file predefinito**: l'impostazione resta disponibile per le installazioni dirette di Windows; nella versione Microsoft Store ora viene indicata come non disponibile;
- **AppImage (Linux)**: corretto `Could not create default EGL display: EGL_BAD_PARAMETER`;
- **Installazione delle estensioni (Linux)**: risolti gli errori di installazione delle estensioni distribuite su più file;
- **Dettagli delle estensioni**: corretta l'impaginazione della pagina panoramica;
- **Riattivazione del dispositivo**: risolto un problema per cui l'applicazione rimaneva bloccata nello stato di caricamento dopo la riattivazione del dispositivo;
- **Notifiche di aggiornamento**: corrette le notifiche relative a versioni non ancora pubblicate;
- **RTL**: risolti diversi problemi con la disposizione da destra a sinistra;
- **Traduzioni**: corrette le stringhe di traduzione mancanti o errate;

---

## [2.1.0] - May 2026

**Riepilogo:** Miglioramenti alle prestazioni del navigatore, generazione delle miniature, temi forniti dalle estensioni, stampa, anteprime dei file, nuove scorciatoie, miglioramenti all'editor degli indirizzi, riprogettazione del centro di stato e perfezionamenti delle schede e della navigazione.

- [Nuove funzionalità](#nuove-funzionalità)
  - [Stampa](#stampa)
  - [Trascina file sulle schede](#trascina-file-sulle-schede)
  - [Anteprima file nel pannello informazioni](#anteprima-file-nel-pannello-informazioni)
  - [Colonne elenco del navigatore](#colonne-elenco-del-navigatore)
- [Estensioni](#estensioni)
  - [Temi dell'app dalle estensioni](#temi-dellapp-dalle-estensioni)
  - [Temi di icone dalle estensioni](#temi-di-icone-dalle-estensioni)
- [Nuove impostazioni](#nuove-impostazioni)
- [Nuove scorciatoie](#nuove-scorciatoie)
- [Miglioramenti UX](#miglioramenti-ux)
  - [Prestazioni con directory grandi](#prestazioni-con-directory-grandi)
  - [Ricerca rapida](#ricerca-rapida)
  - [Editor degli indirizzi](#editor-degli-indirizzi)
  - [Centro di stato](#centro-di-stato)
  - [Navigazione e schede](#navigazione-e-schede)
  - [Gestione delle scorciatoie](#gestione-delle-scorciatoie)
- [Miglioramenti dell'interfaccia](#miglioramenti-dellinterfaccia)
- [Correzioni di bug](#correzioni-di-bug)

### Nuove funzionalità

#### Stampa

Stampa i file selezionati direttamente dal navigatore usando il menu contestuale, il menu azioni o `Ctrl+O`.

- **Formati supportati**: immagini, PDF, formati di testo;
- **Uscita rapida**: chiudi la vista di stampa con `Escape`;

![printing](./public/changelog/assets/2.1.0/printing.webp)

#### Trascina file sulle schede

Trascina file o directory sulle schede per spostarli o copiarli nella directory di un'altra scheda.

- **Schede come destinazione**: le schede diventano destinazioni di rilascio mentre trascini file nel navigatore;
- **Attivazione al passaggio**: passa il mouse su una scheda durante il trascinamento per attivarla prima di rilasciare gli elementi;
- **Schede divise**: i gruppi di schede delle directory mantengono il normale comportamento come destinazione senza alterare la struttura della vista divisa;

![file-drop-to-tabs](./public/changelog/assets/2.1.0/file-drop-to-tabs.webp)

#### Anteprima file nel pannello informazioni

Il pannello informazioni può ora mostrare l'anteprima di tutti i tipi di file supportati dall'Anteprima rapida, non solo di immagini e video.

- **Anteprime multimediali**: le immagini usano miniature generate, video e audio includono controlli nativi e i PDF vengono mostrati direttamente nel pannello;
- **Anteprime testo**: i file di testo mostrano un'anteprima compatta del testo decodificato, con un limite di dimensione sicuro;
- **Alternative**: i file e le cartelle non supportati continuano a mostrare semplici icone segnaposto;

![info-panel-file-preview](./public/changelog/assets/2.1.0/info-panel-file-preview.webp)

#### Colonne elenco del navigatore

La vista elenco offre più colonne facoltative e un controllo più preciso dei metadati visualizzati.

- **Colonna Creato**: mostra e ordina per data di creazione;
- **Colonna Etichette**: mostra le etichette direttamente nella vista elenco e aggiungi, rimuovi o modifica le etichette dalla colonna;

![navigator-list-columns](./public/changelog/assets/2.1.0/navigator-list-columns.webp)

### Estensioni

#### Temi dell'app dalle estensioni

Le estensioni possono ora fornire temi colore completi per l'applicazione. I temi installati tramite estensioni compaiono nel selettore dei temi.

#### Temi di icone dalle estensioni

Le estensioni possono ora fornire temi di icone del navigatore per cartelle e file.

- **Scelte separate**: scegli i temi di icone di cartelle e file in modo indipendente in `Impostazioni > Aspetto dell'interfaccia > Tema icone`;
- **Temi integrati e delle estensioni**: usa i temi di icone predefiniti del sistema o qualsiasi tema fornito da un'estensione abilitata;
- **Corrispondenza dei temi**: i temi forniti possono definire le icone in base all'estensione o al nome del file, al nome della cartella e al suo stato espanso;

### Nuove impostazioni

- **Testo in grassetto della scheda attiva**: rende in grassetto il titolo della scheda attiva (`Impostazioni > Schede > Aspetto delle schede > Testo in grassetto della scheda attiva`);

![bold-active-tab-text-setting](./public/changelog/assets/2.1.0/bold-active-tab-text-setting.webp)

### Nuove scorciatoie

- **Attiva/disattiva vista divisa** (`Ctrl+S`): mostra o nascondi la vista divisa nel navigatore;
- **Ripristina scheda chiusa** (`Ctrl+Shift+T`): ripristina il gruppo di schede chiuso più di recente;
- **Crea file / directory** (`Ctrl+Shift+M` / `Ctrl+Shift+N`): crea un nuovo file o una nuova directory nella directory corrente;
- **Stampa file selezionato** (`Ctrl+O`): stampa il file selezionato;
- **Apri percorso copiato** (`Ctrl+Shift+V`): apri un percorso valido dagli appunti;
- **Cambia pagina** (`Alt+1` - `Alt+5`): passa tra Home, Navigatore, Dashboard, Impostazioni ed Estensioni;
- **Naviga nella cronologia delle directory** (`Alt+Left` / `Alt+Right`): vai indietro o avanti nella cronologia del navigatore;
- **Vai alla directory superiore** (`Alt+Up`): vai alla directory superiore;
- **Pulsanti cronologia del mouse** (`Mouse Button 4` / `Mouse Button 5`): naviga indietro e avanti con i pulsanti laterali del mouse;

![create-file-directory-shortcuts](./public/changelog/assets/2.1.0/create-file-directory-shortcuts.webp)

![navigator-shortcuts](./public/changelog/assets/2.1.0/navigator-shortcuts.webp)

### Miglioramenti UX

#### Prestazioni con directory grandi

La navigazione, la ricerca rapida e le cartelle ricche di contenuti multimediali sono più reattive e richiedono meno memoria.

- **Miniature generate**: le miniature di immagini e video vengono generate in dimensioni ridotte anziché caricare l'intero file multimediale in ogni scheda;
- **Immagini progressive**: le schede immagine della griglia possono mostrare una miniatura sfocata a bassa risoluzione prima che sia pronta quella finale;
- **Annullamento miniature**: la generazione delle miniature può essere annullata quando cambiano la cartella o le voci visibili;
- **Prestazioni di rendering**: le voci di directory grandi usano un rendering più efficiente e l'Anteprima rapida usa miniature generate con un elenco virtuale;

![low-res-image-thumbnail-preview](./public/changelog/assets/2.1.0/low-res-image-thumbnail-preview.webp)

#### Ricerca rapida

La ricerca rapida offre ora due modalità: passiva e attiva:

- **Modalità passiva**: si attiva automaticamente quando inizi a digitare, filtra le voci senza spostare il cursore nel campo di ricerca e consente di continuare a navigare;
- **Modalità attiva**: si attiva con `Ctrl+F`, sposta il cursore nel campo di ricerca e impedisce la navigazione, ma consente un controllo più preciso del testo inserito;

Altre modifiche:

- **Digita per filtrare**: digitare tasti alfanumerici avvia sempre la ricerca rapida (modalità passiva) nel riquadro attivo;
- **Navigazione da tastiera**: la prima voce corrispondente viene selezionata automaticamente;
- **Pannello a comparsa**: il pannello della ricerca rapida è più compatto ed evita di coprire gli elementi della directory;

![quick-search](./public/changelog/assets/2.1.0/quick-search.webp)

#### Editor degli indirizzi

L'editor degli indirizzi può ora essere usato come uno strumento più versatile per aprire i percorsi.

- **File e directory**: apri file oltre alle directory dall'editor degli indirizzi;
- **Percorsi frequenti**: passa a una modalità incentrata sull'apertura rapida dei percorsi usati di frequente;
- **Suggerimenti**: sfoglia voci di directory, corrispondenze esatte, percorsi recenti, elementi etichettati, cartelle utente e unità di sistema;
- **Azioni da tastiera**: naviga indietro, avanti o alla directory superiore e mostra una voce nella cartella che la contiene;

![address-editor](./public/changelog/assets/2.1.0/address-editor.webp)

#### Centro di stato

Il centro di stato è ora un controllo compatto nella barra degli strumenti che organizza le operazioni con maggiore chiarezza.

- **Conteggio delle operazioni attive**: il pulsante della barra degli strumenti si espande per mostrare quante operazioni sono in corso;
- **Gruppi di operazioni**: le operazioni attive e completate sono separate, con quelle completate in una sezione comprimibile;
- **Annulla tutto**: annulla le operazioni attive in parallelo dall'intestazione della sezione;
- **Schede delle operazioni**: le schede mostrano più chiaramente il tipo e lo stato, ad esempio `Copia | Successo` o `Archivio | Errore`;
- **Ripristino degli appunti**: quando si incolla, gli appunti vengono svuotati appena l'operazione entra in coda e ripristinati se questa non riesce;

![status-center](./public/changelog/assets/2.1.0/status-center.webp)

#### Navigazione e schede

La navigazione e il comportamento delle schede sono ora più prevedibili.

- **Unità della barra laterale**: fare clic su un'unità nella barra laterale di navigazione la apre nella scheda corrente;
- **Directory corrente**: il segmento dell'indirizzo che corrisponde alla directory corrente è più evidente e consente di aprire il menu contestuale con il pulsante destro;
- **Schede chiuse**: le schede ripristinate tornano alla posizione precedente, conservano i percorsi rinominati e reindirizzano alla pagina iniziale se il percorso è stato eliminato;
- **Disposizione adattiva**: i pulsanti di navigazione della barra degli strumenti si comprimono prima, le barre degli indirizzi della vista divisa passano a una seconda riga nei riquadri molto stretti e le schede compatte mantengono un'altezza coerente;

![nav-sidebar-drive-current-tab](./public/changelog/assets/2.1.0/nav-sidebar-drive-current-tab.webp)

![current-directory-address-bar](./public/changelog/assets/2.1.0/current-directory-address-bar.webp)

#### Gestione delle scorciatoie

L'editor delle scorciatoie permette ora di gestire con maggiore chiarezza i conflitti e la personalizzazione.

- **Assegnazioni multiple**: assegna più scorciatoie a un'azione;
- **Scorciatoie non assegnate**: rimuovi l'assegnazione delle scorciatoie;
- **Sostituzione in caso di conflitto**: sostituisci una scorciatoia in conflitto direttamente dall'avviso;
- **Menu elenco scorciatoie**: gestisci le scorciatoie da un menu contestuale nell'elenco delle scorciatoie;

![shortcut-editor](./public/changelog/assets/2.1.0/shortcut-editor.webp)

#### Trascinamento

Ora puoi iniziare a trascinare file verso un'altra applicazione anche passando da una finestra all'altra con `Alt+Tab`; non è più necessario spostare il cursore fuori dalla finestra.

### Miglioramenti dell'interfaccia

- **Anello di selezione**: migliorati l'opacità e la distanza dell'anello di selezione, lo stile dell'intestazione del riquadro e il comportamento dell'evidenziazione da tastiera;
- **Barra delle schede**: migliorati gli stili della barra delle schede e la leggibilità della scheda attiva;
- **Selezione tema**: migliorato l'aspetto del selettore dei temi;
- **Accesso rapido**: raffinato lo stile del pannello di accesso rapido;
- **Schermata iniziale**: aggiunta una schermata iniziale durante l'avvio dell'applicazione;
- **Visibilità dei pannelli a comparsa**: migliorata la visibilità degli elementi traslucidi;
- **Suggerimenti**: aggiunti suggerimenti a più pulsanti della barra degli strumenti;
- **Traduzioni**: migliorati i testi in giapponese e vietnamita e riorganizzata la struttura delle localizzazioni;

![selection-ring](./public/changelog/assets/2.1.0/selection-ring.webp)

![tab-bar-styles](./public/changelog/assets/2.1.0/tab-bar-styles.webp)

![narrow-window-layout](./public/changelog/assets/2.1.0/narrow-window-layout.webp)

### Correzioni di bug

- **Unità mappate**: risolto il trascinamento dei file dalle unità di rete mappate verso altre applicazioni;
- **Scorrimento da tastiera**: risolto un problema per cui la prima riga rimaneva nascosta dietro l'intestazione fissa;
- **Blocco all'avvio**: risolti rari blocchi di diversi minuti su Windows, causati da chiamate di sistema sincrone lente durante l'avvio e il controllo degli aggiornamenti;
- **Estrazione degli archivi**: conservati i permessi dei file Unix durante l'estrazione;
- **HTTP delle estensioni**: ripristinata la gestione permanente delle risposte diverse da 2xx e rese annullabili le attese tra i tentativi;
- **Tavolozza dei comandi**: corretto il pulsante della barra degli strumenti quando la relativa scorciatoia viene personalizzata;
- **Selezione per intervallo nella griglia**: risolto un problema per cui venivano selezionate voci al di fuori dell'intervallo indicato;
- **Menu contestuali**: corretti i menu dell'elemento selezionato e della directory corrente che rimanevano aperti dopo la scelta di un'azione;
- **Registrazione delle scorciatoie**: corretti gli errori di registrazione dopo il ricaricamento della finestra;
- **Applicazione dei temi**: risolto un problema per cui i temi selezionati non venivano applicati a tutte le finestre;
- **Spostamenti su macOS**: corretta la gestione degli spostamenti tra volumi e abilitati i bundle di applicazioni come destinazioni;
- **Gestore file predefinito**: reso più sicuro il ripristino del registro di Windows quando l'abilitazione del gestore file predefinito non riesce o vengono recuperati i valori di sistema precedenti;

![keyboard-scroll-floating-header](./public/changelog/assets/2.1.0/keyboard-scroll-floating-header.webp)

---
## [2.0.0-beta.3] - April 2026

**Riepilogo:** Sistema di estensioni con marketplace, condivisione file in rete locale, menu di accesso rapido, archivi zip, unità WSL, modifica delle etichette, miglioramenti dell'anteprima rapida e della ricerca, miglioramenti degli effetti visivi e molti miglioramenti UX e di stabilità.

- [Nuove funzionalità](#nuove-funzionalità)
  - [Sistema di estensioni](#sistema-di-estensioni)
  - [Gestore file predefinito](#gestore-file-predefinito)
  - [Condivisione in rete locale](#condivisione-in-rete-locale)
  - [Menu di accesso rapido](#menu-di-accesso-rapido)
  - [Archivi Zip](#archivi-zip)
  - [Rilevamento unità WSL](#rilevamento-unità-wsl)
  - [Modifica delle etichette](#modifica-delle-etichette)
  - [Aggiornamenti integrati](#aggiornamenti-integrati)
  - [Copia percorso](#copia-percorso)
  - [Chiudi schede duplicate](#chiudi-schede-duplicate)
  - [Menu contestuali Home e Dashboard](#menu-contestuali-home-e-dashboard)
  - [Modalità di fusione degli effetti visivi](#modalità-di-fusione-degli-effetti-visivi)
- [Nuove impostazioni](#nuove-impostazioni)
- [Nuove scorciatoie](#nuove-scorciatoie)
- [Nuove lingue](#nuove-lingue)
- [Miglioramenti UX](#miglioramenti-ux)
  - [Miglioramenti dell'anteprima rapida](#miglioramenti-dellanteprima-rapida)
  - [Miglioramenti della ricerca rapida](#miglioramenti-della-ricerca-rapida)
  - [Operazioni sui file](#operazioni-sui-file)
  - [Effetti visivi](#effetti-visivi)
- [Miglioramenti dell'interfaccia](#miglioramenti-dellinterfaccia)
- [Correzioni di bug](#correzioni-di-bug)

### Nuove funzionalità

#### Sistema di estensioni

Sistema di estensioni completo con marketplace aperto.

- **Marketplace**: sfoglia, installa e gestisci le estensioni dal marketplace;
- **Installazione locale**: puoi installare estensioni da una cartella locale;
- **Palette dei comandi**: nuovo modo per attivare i comandi dell'app e delle estensioni;
- **Capacità**: le estensioni possono registrare scorciatoie locali e globali, voci del menu contestuale, impostazioni, pagine intere e comandi;
- **Versionamento**: puoi installare diverse versioni delle estensioni e abilitare l'aggiornamento automatico;
- **Localizzazione**: le estensioni possono fornire traduzioni per diverse lingue;
- **Gestione dei binari**: le estensioni possono utilizzare binari (ffmpeg, deno, node, yt-dlp, 7z e qualsiasi altro binario esistente);
- **Esecuzione isolata**: le estensioni vengono eseguite in sandbox ESM isolate con permessi granulari;

#### Gestore file predefinito

Ora puoi impostare SFM come gestore file predefinito su Windows (`Impostazioni > Sperimentale`). Quando questa impostazione è abilitata, la maggior parte delle azioni di sistema sui file verrà instradata verso SFM:

- Icona dell'app Esplora file;
- Scorciatoia `Ctrl+E`;
- Mostra file nella cartella;
- Mostra download (quando scarichi un file nel browser);
- Comandi del terminale: "start {path}", "code {path}", ecc.
- E altro ancora;

Le viste di sistema native come il "Cestino", il "Pannello di controllo" e altri programmi profondamente integrati vengono delegati all'Esplora file nativo.

#### Condivisione in rete locale

Condividi e trasmetti file e directory sulla tua rete locale direttamente dall'app.

Accedi alla condivisione in rete locale dal pulsante della barra degli strumenti nel navigatore o dal menu contestuale su qualsiasi file o directory. Quando una condivisione è attiva, vengono visualizzati un codice QR e URL condivisibili. Sono disponibili due modalità:

- **Trasmissione**: trasmetti file e directory a qualsiasi dispositivo sulla tua rete tramite un browser web;
- **FTP**: condividi file tramite FTP per l'accesso diretto da altre app. Puoi sia scaricare che caricare file da e verso il computer da un altro dispositivo;

#### Menu di accesso rapido

Il pulsante "Dashboard" nella barra laterale ora funziona come menu di accesso rapido. Passando il mouse sopra di esso si apre un pannello che mostra i tuoi Preferiti e gli elementi Etichettati.

Tutti gli elementi nel pannello sono vere voci di directory — puoi trascinare e rilasciare elementi dentro e fuori, aprire menu contestuali con il clic destro ed eseguire qualsiasi operazione standard sui file.

Può essere disabilitato in `Impostazioni > Aspetto dell'interfaccia > Apri il pannello di accesso rapido al passaggio del mouse`.

#### Archivi Zip

Comprimi ed estrai archivi zip direttamente dal menu delle azioni del browser di file:

- **Estrai**: estrai un file `.zip` nella directory corrente o in una cartella con nome;
- **Comprimi**: comprimi i file e le directory selezionati in un archivio `.zip`;

#### Rilevamento unità WSL

Su Windows, l'app ora rileva automaticamente le distribuzioni WSL installate e visualizza le loro unità nel navigatore, permettendoti di sfogliare i file system WSL nativamente.

#### Modifica delle etichette

Ora puoi modificare i nomi e i colori delle etichette. Apri il selettore di etichette su qualsiasi file o directory per rinominare le etichette, cambiare il loro colore o eliminarle.

#### Aggiornamenti integrati

Ora puoi scaricare e installare gli aggiornamenti direttamente dalla notifica di aggiornamento senza uscire dall'app.

#### Copia percorso

Aggiunta l'opzione "Copia percorso" al menu contestuale di file e directory.

#### Chiudi schede duplicate

Aggiunta la possibilità di chiudere le schede duplicate dalla barra delle schede, rimuovendo tutte le schede che puntano alla stessa directory.

#### Menu contestuali Home e Dashboard

Gli elementi nella pagina home e nel dashboard ora hanno menu contestuali completi, con le stesse funzionalità disponibili nel navigatore.

### Nuove impostazioni

- **Mostra banner multimediale della home**: mostra o nascondi il banner multimediale della pagina home (`Impostazioni > Aspetto dell'interfaccia > Banner multimediale della pagina home`);
- **Ritardo dei suggerimenti**: configura il ritardo prima della comparsa dei suggerimenti (`Impostazioni > Aspetto dell'interfaccia > Suggerimenti`);
- **Tempo relativo**: visualizza i timestamp recenti in formato relativo, ad es. "5 min fa" (`Impostazioni > Generale > Data / ora`);
- **Formato data e ora**: configura il formato del mese, il formato regionale, l'orologio a 12 ore, i secondi e i millisecondi (`Impostazioni > Generale > Data / ora`);
- **Sfocatura dello sfondo dei dialoghi**: imposta l'intensità della sfocatura per lo sfondo dei dialoghi (`Impostazioni > Aspetto dell'interfaccia > Impostazioni di stile`);
- **Filtri di luminosità e contrasto**: regola i filtri di stile di luminosità e contrasto per l'interfaccia dell'app (`Impostazioni > Aspetto dell'interfaccia > Impostazioni di stile`);
- **Luminosità del media in sovrapposizione**: regola la luminosità del media in sovrapposizione degli effetti visivi (`Impostazioni > Aspetto dell'interfaccia > Effetti visivi`);
- **Modalità di fusione degli effetti visivi**: regola la modalità di fusione per gli effetti visivi, permettendoti di scegliere come il media di sfondo si fonde con l'interfaccia dell'app (`Impostazioni > Aspetto dell'interfaccia > Effetti visivi`);
- **Metti in pausa il video di sfondo**: metti in pausa il banner della home e il video di sfondo quando l'app è inattiva o ridotta a icona (`Impostazioni > Aspetto dell'interfaccia > Effetti visivi`);
- **Gestore file predefinito**: imposta Sigma File Manager come esplora file predefinito su Windows (`Impostazioni > Sperimentale`);
- **Avvio all'accesso al sistema**: avvia automaticamente l'app quando accedi al tuo sistema (`Impostazioni > Generale > Comportamento all'avvio`);

### Nuove scorciatoie

- **Copia il percorso della directory corrente** (`Ctrl+Shift+C`): copia il percorso della directory corrente negli appunti;
- **Ricarica la directory corrente** (`F5`): aggiorna l'elenco dei file del navigatore;
- **Zoom avanti / indietro** (`Ctrl+=` / `Ctrl+-`): aumenta o diminuisci lo zoom dell'interfaccia;
- **Schermo intero** (`F11`): attiva/disattiva la modalità schermo intero;

### Nuove lingue

- **Hindi**;
- **Urdu**;

### Miglioramenti UX

#### Miglioramenti dell'anteprima rapida

- **Navigazione multimediale**: naviga tra i file nella directory corrente senza chiudere l'anteprima rapida;
- **Anteprima dei file di testo**: anteprima migliorata dei file di testo con rilevamento corretto della codifica, modifica in linea e rendering del markdown;

#### Miglioramenti della ricerca rapida

- **Tutte le proprietà**: cerca per qualsiasi proprietà del file — nome, dimensione, conteggio elementi, modificato, creato, ultimo accesso, percorso o tipo MIME (ad es. `modified: today`, `mime: image`);
- **Intervalli di dimensione**: filtra per dimensione usando confronti e intervalli (ad es. `size: >=2mb`, `size: 1mb..10mb`);

#### Operazioni sui file

- **Sicurezza nella risoluzione dei conflitti**: migliorata la sicurezza dei file nella finestra di risoluzione dei conflitti per prevenire la perdita accidentale di dati;
- **Incolla monouso**: gli elementi copiati possono essere incollati solo una volta, prevenendo incollature duplicate accidentali;
- **Copia testo**: permette di copiare il testo dell'interfaccia con `Ctrl+C` quando nessun file è selezionato;

#### Effetti visivi

- **Gestore dello sfondo**: aggiunto gestore dello sfondo nella pagina delle impostazioni per una personalizzazione centralizzata dello sfondo;
- **Ripristino degli effetti di sfondo**: aggiunto un pulsante di ripristino per le impostazioni degli effetti di sfondo;

#### Altro

- **Riduzione delle dimensioni dell'app**: ridotte le dimensioni del bundle dell'app escludendo gli sfondi integrati ad alta risoluzione e utilizzando anteprime compresse nell'editor del banner multimediale;
- **Ricerca globale**: visualizzazione di un pulsante "mostra impostazioni" nello stato vuoto e aumentata la profondità di ricerca predefinita;
- **Scorciatoie Windows**: i file `.lnk` ora aprono il loro obiettivo nel navigatore invece di avviarsi esternamente;
- **Dashboard**: migliorato il layout della sezione etichettata;
- **Menu contestuale della barra degli indirizzi**: aggiunto menu contestuale agli elementi della barra degli indirizzi;
- **Menu contestuale del navigatore**: mostra il menu contestuale quando si clicca su un'area vuota del navigatore;
- **Apri in una nuova scheda**: apri le directory in una nuova scheda con il clic del pulsante centrale del mouse;
- **Scorrimento delle schede**: le schede appena aggiunte scorrono automaticamente per essere visibili;
- **Focus dei menu**: i menu non restituiscono più il focus al loro pulsante di attivazione quando vengono chiusi con un clic esterno;
- **Chiudi la ricerca**: chiudi la ricerca globale con `Escape`;
- **Avvio più veloce**: leggermente migliorata la velocità di avvio dell'app precaricando le impostazioni in Rust;
- **Directory utente**: aggiunta la possibilità di aggiungere e rimuovere directory utente nella pagina home;
- **Limiti delle liste**: diminuiti i limiti per le voci frequenti e della cronologia per migliorare le prestazioni;

### Miglioramenti dell'interfaccia

- **Icone della barra degli strumenti**: uniformati i colori delle icone della barra degli strumenti in tutta l'app;
- **Animazioni delle schede**: aggiunti effetti di sfalsamento e dissolvenza in entrata alle schede;
- **Tema chiaro**: migliorati i colori e il contrasto del tema chiaro;
- **Stabilità all'avvio**: migliorata la stabilità visiva durante l'avvio dell'app per ridurre lo sfarfallio;
- **Notifiche**: migliorato il design delle notifiche per una maggiore coerenza;
- **Scorrimento automatico delle schede**: scorrimento automatico della scheda selezionata per renderla visibile all'apertura della pagina del navigatore;
- **Etichette del percorso radice**: normalizzate le etichette del percorso radice nelle schede e nel pannello informazioni;
- **Traduzioni**: migliorate le traduzioni in tutta l'app;

### Correzioni di bug

- Corretto il blocco dell'interfaccia durante la copia o lo spostamento di molti elementi; aggiunto il progresso delle operazioni sui file al centro di stato;
- Corretto il blocco dell'interfaccia durante l'eliminazione di molti elementi; aggiunto il progresso dell'eliminazione al centro di stato;
- Corretto il menu contestuale nella vista a griglia che non si apriva per la directory corrente quando un altro elemento aveva già un menu aperto;
- Corretto il pannello informazioni che non mostrava tutte le informazioni per la directory corrente;
- Corrette le scorciatoie dell'app registrate sulla finestra di anteprima rapida invece che solo sulla finestra principale;
- Corretto il mancato trattamento dei file trascinati dai browser web;
- Corretti i nomi dei file dai rilasci di URL esterni che non mantenevano i segmenti validi;
- Corretto il banner della home che era trascinabile;
- Corretta la cache delle icone di sistema non indicizzata per percorso file, causando icone errate;
- Corrette le voci root di Windows inaccessibili visualizzate nel navigatore;
- Corrette le scorciatoie personalizzate non identificate su alcuni layout di tastiera;
- Corrette le connessioni SSHFS su Linux;
- Corretta la barra degli indirizzi che creava voci di cronologia duplicate al clic sul breadcrumb;
- Corretti i risultati della ricerca globale che non rispondevano alla navigazione da tastiera;
- Corretti i risultati della ricerca globale che non si aprivano al clic;
- Corretto lo stato della ricerca globale che non si sincronizzava dopo l'indicizzazione incrementale;
- Corretto il trascinamento dei file in uscita che non funzionava in alcune applicazioni;
- Corretto il design incoerente dei badge delle scorciatoie in tutta l'app;
- Corretta la visibilità delle colonne del navigatore nei pannelli stretti;

---

## [2.0.0-beta.2] - February 2026

**Riepilogo:** Scorciatoie globali, nuove impostazioni, nuove funzionalità, filtraggio dei file migliorato, barra degli indirizzi migliorata, miglioramenti del banner della home e correzioni di bug.

### Scorciatoie globali

Ora puoi usare le scorciatoie da tastiera per interagire con l'app anche quando non è in primo piano.

Scorciatoie aggiunte:

- `Win+Shift+E` per mostrare e mettere in primo piano la finestra dell'app;

### Nuove impostazioni

Aggiunta un'impostazione per scegliere cosa succede quando l'ultima scheda viene chiusa.

![Impostazione chiudi ultima scheda](./public/changelog/assets/beta-2/setting-close-last-tab.png)

### Nuove funzionalità

Aggiunte nuove funzionalità in anteprima:

- Posizioni di rete: permette di connettere una posizione di rete (SSHFS (SSH) / NFS / SMB / CIFS);
- [Linux] Montaggio unità: permette di smontare posizioni;

### Filtro dei file

Il filtro dei file è stato migliorato:
- Ora quando cambi directory, si svuota e si chiude automaticamente;
- La funzione "filtra durante la digitazione" si attiva nel pannello selezionato, non nel primo;

### Barra degli indirizzi

- Design migliorato e logica di auto-completamento;
- I divisori del percorso sono ora menu a tendina che forniscono una navigazione rapida verso qualsiasi directory padre;

![Menu dei divisori](./public/changelog/assets/beta-2/divider-menus.png)

### Banner della home / Effetti di sfondo

- Design migliorato dell'editor del banner multimediale:
  - Il menu delle opzioni del banner multimediale ora si apre verso il basso per evitare di oscurare la vista;
  - Ora puoi cliccare all'esterno per chiudere l'editor di posizione dello sfondo;
  - Il campo URL spostato sopra gli sfondi personalizzati;
- Le immagini/video personalizzati possono essere utilizzati negli effetti visivi di sfondo;
- Rimosse alcune immagini predefinite del banner multimediale;
- Aggiunta una nuova immagine del banner "Exile by Aleksey Hoffman";

### Miglioramenti UX

- L'app ripristina la posizione precedente della finestra all'avvio;
- La scheda corrente può ora essere chiusa con la scorciatoia `Ctrl+W` o con il clic del pulsante centrale del mouse;
- Aumentata la dimensione delle icone dei file nella vista a griglia;

### Correzioni di bug

- Corretto lo spostamento di file tra schede che a volte li spostava nella posizione sbagliata;
- Corretto il navigatore che a volte mostrava icone di sistema errate per le directory;
- Corretta la creazione di più istanze dell'app e della barra di sistema;
- Corretto il menu delle estensioni shell che recuperava i dati periodicamente, forzando la lista a scorrere sempre in cima;

## [2.0.0-beta.1] - February 2026

**Riepilogo:** Importanti miglioramenti di usabilità e design tra cui la navigazione da tastiera, nuove scorciatoie, apertura nel terminale, aggiornamento automatico delle directory, trascinamento e rilascio, e miglioramenti della ricerca e delle viste a lista.

### Navigazione da tastiera

Naviga tra i file usando la tastiera con supporto completo per layout a griglia e lista e vista divisa.

- Tasti freccia per la navigazione spaziale nella vista a griglia e navigazione sequenziale nella vista a lista;
- Invio per aprire la directory o il file selezionato, Backspace per tornare indietro;
- Ctrl+Sinistra / Ctrl+Destra per spostare il focus tra i pannelli della vista divisa;
- Ctrl+T per aprire la directory corrente in una nuova scheda;
- Tutte le scorciatoie di navigazione sono personalizzabili in Impostazioni > Scorciatoie;

### Aggiornamento automatico delle directory

La vista del navigatore si aggiorna automaticamente quando i file vengono creati, eliminati, rinominati o modificati nella directory corrente.

- Le dimensioni dei file si aggiornano automaticamente quando vengono modificate da applicazioni esterne;
- Monitoraggio efficiente del file system con debouncing per evitare aggiornamenti eccessivi;
- Aggiornamenti intelligenti basati su differenze che modificano solo gli elementi interessati, preservando la posizione di scorrimento e la selezione;

### Trascinamento e rilascio

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/beta-1/drag-and-drop.mp4"></video>

Ora puoi trascinare file e cartelle per copiarli/spostarli facilmente. Trascina tra i pannelli, da o verso le liste dei risultati di ricerca, da o verso app esterne.

### Conflitti di copia

Aggiunta una finestra modale per una facile risoluzione dei conflitti di copia/spostamento.

### Aggiornamento automatico

Aggiunto il controllo automatico degli aggiornamenti (può essere controllato dalle impostazioni).

### Editor multimediale del banner della home

Aggiunto un editor per la personalizzazione del banner della pagina home. Ora puoi caricare immagini e video personalizzati (sono supportati sia file locali che URL remoti)

### Miglioramenti della vista a lista

- Design migliorato e corretti piccoli fastidi;
- Aggiunta la personalizzazione della visibilità delle colonne: scegli quali colonne visualizzare;
- Aggiunto l'ordinamento per colonne: clicca sulle intestazioni delle colonne per ordinare le voci;
- Il layout predefinito del navigatore è stato cambiato in vista a lista;

### Miglioramenti della ricerca globale

- Layout e design aggiornati con supporto per il trascinamento;
- La ricerca è ora disponibile durante l'indicizzazione delle unità;

### Apri nel terminale

Apri le directory nel tuo terminale preferito direttamente dal menu contestuale.

- Rilevamento automatico dei terminali installati su Windows, macOS e Linux;
- Windows Terminal mostra tutti i profili shell configurati con le icone degli eseguibili;
- Il terminale predefinito di Linux viene auto-rilevato e mostrato per primo;
- Include modalità normale e amministratore/elevata;
- Scorciatoia predefinita: Alt+T;

### Localizzazione

- Aggiunta la lingua slovena (grazie a: @anderlli0053);

### Miglioramenti UI / UX

- Aggiunto selettore di font: scegli il font dell'interfaccia tra i font di sistema installati;
- Aggiunto menu "Crea nuovo" per creare rapidamente file o directory;
- Visualizzazione di una vista di stato vuoto quando si naviga verso directory vuote;
- La barra di stato mostra il totale degli elementi con il conteggio nascosto quando la lista è filtrata;
- Gli elementi appena creati, copiati e spostati scorrono automaticamente per essere visibili;
- Barra degli strumenti degli appunti visualizzata una sola volta sotto i pannelli invece che in ogni pannello;
- Design semplificato della finestra di rinomina;
- Icone della barra degli strumenti responsive che si comprimono in un menu a tendina per finestre di piccole dimensioni;
- Rimossa la scheda "Navigazione" vuota dalle impostazioni;
- La rinomina di una directory ora aggiorna il suo percorso in tutte le schede, gli spazi di lavoro, i preferiti, le etichette, la cronologia e gli elementi frequenti;
- L'eliminazione di un file o una directory ora lo rimuove da tutte le liste memorizzate e porta le schede interessate alla home;
- I percorsi inesistenti nei preferiti, nelle etichette, nella cronologia e negli elementi frequenti vengono ora puliti automaticamente all'avvio;

### Correzioni di bug

- Corretto lo stato dell'indicizzazione della ricerca globale che non si aggiornava in tempo reale;
- Corretto il pannello della vista divisa che non si aggiornava quando la sua directory viene eliminata o rinominata dall'altro pannello;
- Corrette le schede che si caricavano con un errore quando il loro percorso memorizzato non esiste più;
- Corrette le icone di sistema che mostravano la stessa icona per tutti i file dello stesso tipo invece di icone uniche per file;
- Corrette le scorciatoie da tastiera che non funzionavano nel secondo pannello della vista divisa;
- Corrette le scorciatoie da tastiera che smettevano di funzionare dopo la navigazione tra le pagine;
- Corretta una perdita di memoria con gli ascoltatori dei tasti del filtro non puliti allo smontaggio;
- Linux: aggiunto supporto per il recupero dell'app predefinita nel menu "apri con";

---

## [2.0.0-alpha.6] - January 2026

**Riepilogo:** Finestra Novità, Anteprima rapida, miglioramenti del menu contestuale e nuove impostazioni.

### Finestra Novità

Una finestra del registro delle modifiche che mostra le nuove funzionalità e i miglioramenti per ogni versione.

- Appare automaticamente dopo gli aggiornamenti (può essere disabilitata);
- Sfoglia tutte le versioni;
- Consulta descrizioni dettagliate e screenshot per ogni funzionalità;

### Anteprima rapida

Anteprima dei file senza aprirli completamente tramite una finestra di anteprima leggera.

- Premi `Spazio` o l'opzione "Anteprima rapida" nel menu contestuale per visualizzare rapidamente i file;
- Chiudi istantaneamente con `Spazio` o `Escape`.
- Supporta immagini, video, audio, file di testo, PDF e altro;

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/alpha-6/quick-view.mp4"></video>

### Calcolo della dimensione delle directory

- La dimensione delle directory viene ora calcolata automaticamente;
- Puoi vedere la dimensione totale di tutte le directory, incluse tutte le sottodirectory e i file, non appena apri una directory;

![Apri con](./public/changelog/assets/alpha-6/size.png)

### Nuove opzioni del menu contestuale

#### Apri con

- Scegli quale applicazione utilizzare per aprire un file;
- Configura preimpostazioni personalizzate per aprire file in applicazioni con parametri;
- Visualizza tutte le applicazioni compatibili per qualsiasi tipo di file;
- Imposta applicazioni predefinite per tipi di file specifici;

![Apri con](./public/changelog/assets/alpha-6/open-with.png)

#### Estensioni shell

- Accedi alle voci del menu contestuale shell di Windows;
- Accedi alle estensioni shell di terze parti (7-Zip, Git, ecc.);

![Estensioni shell](./public/changelog/assets/alpha-6/shell-extensions.png)

### Nuove impostazioni

#### Rilevamento delle unità

- Mette in primo piano l'app quando vengono collegati dispositivi rimovibili (può essere disabilitato);
- Controlla il comportamento di apertura automatica dell'Esplora risorse per le unità rimovibili;

#### Filtra durante la digitazione

Inizia a digitare ovunque nel navigatore per filtrare istantaneamente gli elementi nella directory corrente;

#### Scorciatoia per la ricerca nelle impostazioni

Nuova scorciatoia da tastiera per un accesso rapido alla ricerca nelle impostazioni;

#### Dati statistici utente

- Aggiunta una sezione impostazioni per le statistiche;
- Nella pagina del dashboard puoi vedere, navigare, cancellare la cronologia, i preferiti e gli elementi utilizzati frequentemente;

### Miglioramenti della ricerca

Ricerca globale migliorata con un sistema ibrido indicizzato + diretto per risultati più affidabili e aggiornati.

- Le ricerche ora richiedono costantemente meno di 1 secondo (~1 TB di unità piena), indipendentemente dalla posizione dei file sulle tue unità;
- Quando cerchi nei tuoi "percorsi prioritari" (quelli che apri spesso), ottieni risultati istantaneamente e i file vengono trovati anche se sono appena stati creati e non sono ancora stati indicizzati.

#### I percorsi prioritari includono:
- Directory utente: Download, Documenti, Desktop, Immagini, Video, Musica;
- Preferiti;
- Aperti di recente;
- Utilizzati frequentemente;
- Etichettati;

---

## [2.0.0-alpha.5] - January 2026

**Riepilogo:** Operazioni sui file, ricerca globale e personalizzazione delle scorciatoie.

### Ricerca globale

Potente ricerca su tutto il disco che indicizza e cerca file su tutte le tue unità. Include la corrispondenza approssimativa per trovare file anche con errori di battitura, la re-indicizzazione automatica periodica, l'indicizzazione prioritaria per le directory utilizzate frequentemente e la scansione parallela opzionale per un'indicizzazione più veloce.

![Ricerca globale](./public/changelog/assets/alpha-5/search.png)

### Operazioni sui file

Supporto completo per le operazioni sui file con funzionalità di copia, spostamento ed eliminazione incluso il tracciamento del progresso. Include anche la rinomina di file e cartelle sul posto.

### Editor delle scorciatoie

Personalizza tutte le scorciatoie da tastiera nell'app. Visualizza le associazioni correnti, rileva i conflitti e ripristina le impostazioni predefinite.

### Miglioramenti del navigatore

Aggiunta l'opzione per visualizzare le icone di sistema native per file e directory invece di glifi minimalisti. Le schede di navigazione delle impostazioni ora rimangono fisse in cima alla pagina durante lo scorrimento.

---

## [2.0.0-alpha.4] - January 2026

**Riepilogo:** Pagina home, effetti visivi e opzioni di personalizzazione utente.

### Pagina home

Una bella pagina home con un banner multimediale animato, elenco delle unità e accesso rapido alle directory utente comuni come Documenti, Download, Immagini e altro.

### Effetti visivi

Sezione di effetti visivi personalizzabili nelle impostazioni che aggiunge sfocatura, opacità ed effetti di rumore allo sfondo dell'app. Supporta impostazioni diverse per ogni pagina.

### Editor delle directory utente

Personalizza le tue schede delle directory utente con titoli, icone e percorsi personalizzati. Personalizza l'aspetto delle tue directory di accesso rapido nella pagina home.

### Editor di posizione del banner

Regola con precisione la posizione degli sfondi del banner della pagina home. Regola lo zoom, il posizionamento orizzontale e verticale per un aspetto perfetto.

### Miglioramenti delle impostazioni

- La ricerca nelle impostazioni ora funziona in qualsiasi lingua, non solo in quella corrente;
- L'app ripristina l'ultima scheda delle impostazioni visitata al ricaricamento invece di aprire sempre la prima;

---

## [2.0.0-alpha.3] - December 2025

**Riepilogo:** Vista del navigatore con schede, spazi di lavoro e un nuovo sistema di design.

### Vista del navigatore

L'esperienza principale di navigazione dei file con un moderno sistema di schede che supporta gli spazi di lavoro, un nuovo design della barra degli strumenti della finestra con controlli integrati e la navigazione a doppio pannello per una gestione efficiente dei file.

### Miniature video

Aggiunte miniature di anteprima per i file video nel navigatore.

### Migrazione del sistema di design

Migrazione dell'app da Vuetify a Sigma-UI per un design più spazioso e moderno con una migliore qualità del codice.

---

## [2.0.0-alpha.1] - January 2024

**Riepilogo:** Riscrittura completa utilizzando tecnologie moderne.

### Migrazione Tauri

Sigma File Manager v2 è stato ricostruito da zero utilizzando Vue 3 Composition API, TypeScript e Tauri v2. La dimensione di installazione dell'app è stata ridotta da 153 MB a soli 4 MB su Windows. La dimensione dell'app installata è stata ridotta da 419 MB a 12 MB.

### Pannelli ridimensionabili

Aggiunta la funzionalità dei pannelli ridimensionabili che permette di dividere la vista del navigatore a metà e lavorare con 2 directory fianco a fianco.

### Funzionalità iniziali

Navigazione di base dei file con elenco delle directory, gestione della finestra con controlli di riduzione a icona, ingrandimento e chiusura, e una struttura iniziale della pagina delle impostazioni.
