# Dnevnik sprememb

## [2.4.0] - December 2026

**Povzetek:** Prenosi, ki jih je mogoče začasno ustaviti in po prekinitvi nadaljevati, koš in polica za datoteke v aplikaciji, arhivi 7z, RAR in tar, ki se odprejo kot mape, množično preimenovanje, zgodovina razveljavitev, iskalni filtri, podrobnosti medijskih datotek, fotografije RAW, povečava slik v hitrem pregledu, orodje, ki pokaže, kaj uporablja datoteko, veliko hitrejši zagon in iskalno indeksiranje ter poskusna zamenjava oken za odpiranje in shranjevanje v sistemu Windows.

### Nove funkcije

#### Ustavitev, čakalna vrsta in nadaljevanje prenosov

Upravljajte kopiranje in premikanje med izvajanjem v centru stanja.

- **Ustavitev in nadaljevanje**: začasno ustavite en prenos ali vse in jih nadaljujte, ko želite;
- **Čakalna vrsta**: veliki prenosi na istem pogonu se izvajajo drug za drugim, namesto da bi se upočasnjevali; spremenite njihov vrstni red ali katerega začnite takoj;
- **Omejitev hitrosti**: omejite skupno hitrost vseh prenosov, tudi med izvajanjem;
- **Nadaljevanje po prekinitvi**: če se aplikacija ali računalnik ustavi sredi prenosa ali se pogon odklopi, nadaljujte tam, kjer se je ustavilo, ali zavrzite nedokončane datoteke in obdržite dokončane;
- **Napredek po velikosti**: prenosi prikazujejo količino kopiranih podatkov, hitrost in preostali čas, zato posamezna velika datoteka ni več videti zataknjena;
- **Varen izhod**: ob izhodu iz sistemske vrstice med prenosom aplikacija vpraša, ali naj se zapre takoj ali po koncu prenosa;

![transfers](./public/changelog/assets/2.4.0/transfers.webp)

#### Koš

Odprite koš iz stranske vrstice ali s tipkama `Alt+6` kot običajen zavihek navigatorja.

- **Obnovitev**: vrnite predmete na prvotno mesto ali jih kopirajte in premaknite drugam;
- **Čiščenje**: trajno izbrišite izbrane predmete ali odstranite vse z ukazom `Izprazni koš`;
- **Podrobnosti**: oglejte si, od kod in kdaj je bil posamezen predmet izbrisan;
- **Sprotno posodabljanje**: seznam in ikona v stranski vrstici upoštevata spremembe iz drugih aplikacij;

V sistemu macOS je za ogled koša potreben popoln dostop do diska.

![recycle-bin](./public/changelog/assets/2.4.0/recycle-bin.webp)

#### Polica za datoteke

Na polici v stranski vrstici zberite datoteke in mape z različnih mest, nato pa jih skupaj kopirajte ali premaknite.

- **Dodajanje**: povlecite predmete na polico iz navigatorja ali drugih aplikacij, pritisnite `Ctrl+D` ali uporabite `Dodaj na polico` v kontekstnem meniju;
- **Uporaba**: povlecite predmete s police posamično ali skupaj, kopirajte ali premaknite jih v odprto mapo, delite jih ali izbrišite;
- **Odprta polica**: pripnite ploščo police, da ostane odprta med brskanjem; z `Alt+7` jo odprete ali zaprete;

Predmeti ostanejo na polici tudi po ponovnem zagonu.

![shelf](./public/changelog/assets/2.4.0/shelf.webp)

#### Arhivi

- **Več oblik**: razpakirajte arhive 7z, RAR in tar, vključno z gz, bz2, xz in zst; poleg zip ustvarite tudi arhive 7z in tar.gz. Nekateri arhivi RAR, na primer šifrirani, potrebujejo 7-Zip ali WinRAR v računalniku;
- **Odpiranje kot mape**: dvokliknite arhiv, da pogledate vanj, odprete datoteke in kopirate ali povlečete predmete, ne da bi razpakirali vse. Vsebine arhiva ni mogoče spreminjati;

Če želite arhive odpirati v privzetem programu, izklopite `Nastavitve > Splošno > Pogled datotek > Odpiraj arhive kot mape`.

![open-archive](./public/changelog/assets/2.4.0/open-archive.webp)

#### Množično preimenovanje

Izberite več predmetov in pritisnite `F2`, da jih preimenujete vse hkrati.

- **Pravila**: združite iskanje in zamenjavo (tudi z regularnimi izrazi), vzorce imen s števcem, datumom ali nadrejeno mapo, vstavljanje in odstranjevanje besedila ter velikost črk;
- **Predogled v živo**: vsa nova imena vidite pred spremembo, spori in neveljavna imena pa so označeni;
- **Varno**: obstoječe datoteke se nikoli ne prepišejo, predmeti si lahko zamenjajo imena, celotno preimenovanje pa se razveljavi v enem koraku;

![bulk-rename](./public/changelog/assets/2.4.0/bulk-rename.webp)

#### Zgodovina razveljavitev in uveljavitev

Razveljavitev ni več omejena na gumb v obvestilu.

- **Razveljavitev**: pritisnite `Ctrl+Z` za vrnitev skozi zadnjih 100 operacij z datotekami: kopiranje, ustvarjanje, preimenovanje, premikanje in premik v koš;
- **Ponovna uveljavitev**: pritisnite `Ctrl+Y` ali `Ctrl+Shift+Z`, da jih znova izvedete;
- **Spremenjeni predmeti ostanejo**: razveljavitev ne posega v predmete, ki so se medtem spremenili;

Zgodovina se hrani do zaprtja aplikacije. Zamenjanih predmetov ni mogoče povrniti.

#### Iskalni filtri

Zožite rezultate globalnega in hitrega iskanja z dodajanjem filtrov v poizvedbo.

- **Po vrsti**: `kind:image`, `kind:video`, `kind:audio`, `kind:document`, `kind:archive`, `kind:code`, `kind:app`, `kind:font`, `kind:folder`;
- **Po končnici**: `ext:pdf`;
- **Izključitev**: dodajte minus, da predmete izpustite, na primer `-ext:tmp`;
- **Natančno besedilo**: besedilo v narekovajih se išče natanko tako, kot je vpisano;

Med tipkanjem se prikazujejo predlogi. V globalnem iskanju uporabite filter brez imena, da vidite najnovejše ustrezne predmete.

![search-filters](./public/changelog/assets/2.4.0/search-filters.webp)

#### Podrobnosti medijskih datotek

Oglejte si podrobnosti slik, videov in zvočnih datotek, ne da bi jih odprli.

- **Info panel**: mere, trajanje, datum posnetka, fotoaparat, objektiv, osvetlitev, izvajalec, album, kodeki, bitna hitrost in drugo;
- **Stolpci seznama**: dodajte stolpce `Mere`, `Trajanje`, `Datum posnetka`, `Fotoaparat`, `Izvajalec`, `Album` in `Bitna hitrost` ter razvrščajte po njih;
- **Skupno trajanje**: izberite več skladb ali videov, da vidite, koliko trajajo skupaj;

![media-columns-menu](./public/changelog/assets/2.4.0/media-columns-menu.webp)

![media-columns-music](./public/changelog/assets/2.4.0/media-columns-music.webp)

#### Fotografije RAW in več sličic

- **Fotografije RAW**: DNG, CR2, CR3, NEF, ARW, ORF, RAF, RW2 in druge oblike RAW imajo zdaj sličice in se odprejo v hitrem pregledu; uporabi se predogled, ki ga fotoaparat shrani v datoteko;
- **Sličice sistema Windows**: datoteke, ki jih aplikacija ne more prikazati sama, na primer HEIC, PSD, dokumenti in videi HEVC ali FLV, imajo enake sličice kot v Raziskovalcu. Nekatere oblike potrebujejo kodek ali drugo aplikacijo;
- **Brez obrezovanja**: po želji sličice v mreži in info panel prikažejo celotno sliko ali video brez obrezovanja;

#### Povečava slik v hitrem pregledu

- **Povečava**: uporabite kolesce miške ali `+` in `-`; dvoklik preklopi med prilagojeno velikostjo in 100%, enako tudi `0` in `1`;
- **Premikanje**: povlecite povečano sliko, da jo premaknete;
- **Informacijska vrstica**: nova vrstica prikazuje ime datoteke, mere, velikost in položaj ter gumbe za povečavo in celozaslonski način;
- **Trak datotek**: trak s sličicami je manjši in ga lahko skrijete s tipko `T`;
- **TIFF**: slike TIFF se zdaj odprejo v sistemih Windows in Linux;

![quick-view-zoom](./public/changelog/assets/2.4.0/quick-view-zoom.webp)

#### Odklepanje datotek v uporabi

Ugotovite, kaj preprečuje preimenovanje, premik ali izbris datoteke ali mape.

- **Pregled procesov**: v kontekstnem meniju izberite `Odkleni`, da vidite procese, ki uporabljajo predmet;
- **Sprostitev predmeta**: končajte proces ali v sistemu Windows zaprite samo njegove ročaje;
- **Iz sporočila o napaki**: ko operacija ne uspe, ker je predmet v uporabi, ima obvestilo gumb, ki odpre isto okno;

![unlock](./public/changelog/assets/2.4.0/unlock.webp)

#### Pripeti predmeti

Pomembne datoteke in mape obdržite na vrhu njihove nadrejene mape z ukazom `Pripni na vrh` v kontekstnem meniju. V nastavitvah lahko vklopite samodejno pripenjanje priljubljenih.

#### Okna za odpiranje in shranjevanje

Poskusno. V sistemu Windows lahko uporabite Sigma File Manager, ko druge aplikacije zahtevajo odpiranje ali shranjevanje datoteke ali izbiro mape.

- **Zavihki in mesta**: okno prikazuje mape, odprte v aplikaciji, kot zavihke, nedavne mape aplikacije, ki je okno odprla, hitri dostop in pogone;
- **Predogledi**: pri slikah se okno odpre kot mreža, izbrane datoteke pa prikažejo predogled;
- **Spori imen**: če je ime datoteke že zasedeno, okno to takoj sporoči in ponudi prosto ime;
- **Okno sistema Windows**: kadar koli lahko preklopite na običajno okno sistema Windows;

Vklopite jih v `Nastavitve > Eksperimentalno > Uporabi Sigma File Manager za okna za odpiranje in shranjevanje`. Niso na voljo v različicah za Microsoft Store in ARM ter v prenosni različici. Aplikacije, zagnane kot skrbnik, in 32-bitne aplikacije ohranijo okno sistema Windows.

![save-dialog](./public/changelog/assets/2.4.0/save-dialog.webp)

### Nove nastavitve

- **Ko je okno zaprto**: aplikacija naj ostane v sistemski vrstici ali pa se zapre;
  `Nastavitve > Splošno > Ko je okno zaprto`
- **Ko je okno odprto**: obnovite prejšnje zavihke ali začnite s privzetim zavihkom;
  `Nastavitve > Zavihki > Ko je okno odprto`
- **Kopiranje in premikanje**: izberite, ali se prenosi na istem pogonu izvajajo zaporedno, in nastavite omejitev hitrosti;
  `Nastavitve > Splošno > Kopiranje in premikanje`
- **Animacije**: izberite kratke ali dolge animacije. Animacije so zdaj privzeto izklopljene;
  `Nastavitve > Videz UI > Animacije`
- **Pripni priljubljene na vrh**: prikažite priljubljene v ločenem razdelku na vrhu njihove nadrejene mape;
  `Nastavitve > Splošno > Pogled datotek > Pripni priljubljene na vrh`
- **Odpiraj arhive kot mape**: poglejte v arhive v navigatorju ali jih odprite v privzetem programu;
  `Nastavitve > Splošno > Pogled datotek > Odpiraj arhive kot mape`
- **Prilagoditev sličic v mreži**: obrežite sličice na velikost kartice ali pokažite celotno sliko;
  `Nastavitve > Splošno > Pogled datotek > Prilagoditev sličic v mreži`
- **Prilagoditev slik in videov**: enaka izbira za predogled v info panelu;
  `Nastavitve > Videz UI > Info panel > Prilagoditev slik in videov`
- **Spremljaj uporabniške mape**: posodobite iskalni indeks, ko druge aplikacije spremenijo datoteke v vaših uporabniških mapah;
  `Nastavitve > Iskanje > Globalno iskanje > Spremljaj uporabniške mape`
- **Samodejno prenesi posodobitve**: posodobitve se zdaj privzeto prenašajo v ozadju, aplikacija pa sporoči, ko je namestitveni program pripravljen;
  `Nastavitve > O programu > Posodobitve aplikacije > Samodejno prenesi posodobitve`
- **Preskočene razširitve lupine**: v sistemu Windows si oglejte, katere razširitve kontekstnega menija drugih aplikacij so bile preskočene, ker se niso več odzivale, in jih znova uporabite;
  `Nastavitve > Splošno > Preskočene razširitve lupine`

### Nove bližnjice

- **Razveljavi zadnjo operacijo z datotekami** (`Ctrl+Z`);
- **Znova uveljavi zadnjo razveljavljeno operacijo z datotekami** (`Ctrl+Y` / `Ctrl+Shift+Z`);
- **Odpri koš** (`Alt+6`);
- **Odpri / zapri polico** (`Alt+7`);
- **Dodaj izbrane predmete na polico** (`Ctrl+D`): pritisnite znova, da jih odstranite s police;

### Novi jeziki

- **Madžarščina** (`Magyar`): na podlagi prevoda, ki ga je prispeval @berrybeten-hash (`Nastavitve > Splošno > Jezik`);

### Zmogljivost

- **Zagon**: okno se prikaže prej, delo v ozadju pa počaka, da je aplikacija pripravljena;
- **Iskalno indeksiranje**: indeks se posodablja, namesto da bi se gradil znova, polni pregledi pa so nekajkrat hitrejši in imajo nižjo prednost;
- **Kopiranje in premikanje**: številne majhne datoteke se kopirajo po več hkrati;
- **Premik v koš in brisanje**: veliki izbori se obdelajo veliko hitreje;
- **Brskanje po mapah**: izbiranje, filtriranje in združevanje so v velikih mapah hitrejši. Hvala @Quantum-Quasar za zamisli in meritve;
- **Sličice fotografij**: sličice posnetkov s fotoaparata se prikažejo veliko hitreje;
- **Velikosti map**: izračunane velikosti se ohranijo po ponovnem zagonu;

### Izboljšave uporabniške izkušnje

#### Operacije z datotekami

- **Neuspeli predmeti**: če nekateri predmeti ne uspejo, se drugi vseeno obdelajo, vsi neuspeli pa so navedeni z razlogom;
- **Ponovni poskus kot skrbnik**: ko Windows med kopiranjem ali premikanjem zavrne dostop, lahko kot skrbnik poskusite znova samo zavrnjene predmete;
- **Prosti prostor**: aplikacija pred kopiranjem preveri prosti prostor;
- **Spanje**: računalnik med dolgimi prenosi ostane buden;
- **Trajno brisanje**: prikazuje napredek po datotekah in ga lahko prekličete sredi velike mape;
- **Omejitve koša**: v sistemu Windows se predmeti, ki ne morejo v koš, najdejo pred brisanjem, aplikacija pa pojasni razlog;
- **Potrditev**: pred brisanjem pripetih ali priljubljenih predmetov je zdaj potrebna potrditev;
- **Odpiranje več datotek**: izbrane datoteke se odprejo skupaj, zato predvajalniki dobijo vse;

#### Globalno iskanje

- **Boljši zadetki**: datoteke se najdejo po katerem koli delu imena, tudi pri kitajskih in japonskih imenih, najbližja imena pa so navedena prva;
- **Sveži rezultati**: operacije z datotekami v aplikaciji takoj posodobijo indeks;
- **Tipkovnica**: s puščičnimi tipkami izberite rezultat in ga odprite s tipko `Enter`;
- **Omrežni pogoni in pogoni WSL**: pregledajo se samo, če jih izberete;

#### Možnosti map in razdeljen pogled

- **Možnosti map**: meni ima novo podobo in ga je mogoče v celoti upravljati s tipkovnico;
- **Povezana podokna**: povežite ali ločite podokni z gumbom na ločilu, posebej za vsak zavihek;
- **Ukazna paleta**: novi ukazi za postavitev, skrite predmete, razdeljen pogled, povezana podokna in panele;

#### Pogoni in omrežna mesta

- **Omrežna mesta**: povezovanje z omrežnimi mapami je zdaj zanesljivo in ni več v fazi alfa. SMB je podprt v vseh sistemih, SSHFS in NFS pa v sistemih Linux in macOS;
- **Ime strežnika**: v sistemu Windows v naslovno vrstico vpišite ime, na primer `\\server`, da vidite njegove mape v skupni rabi;
- **Znova priključeni pogoni**: zavihek, ki ni mogel odpreti mape na odklopljenem pogonu, jo naloži, ko je pogon spet na voljo;
- **Izmet**: odprta mapa v sistemu Windows ne preprečuje več izmeta pogona;

#### Integracija s sistemom Windows

- **OneDrive**: brskanje po mapi ne prenaša več njenih datotek, datoteke, ki so samo v spletu, pa so označene z ikono oblaka;
- **Aplikacija Fotografije**: ko sliko odprete iz aplikacije, lahko Fotografije in podobni pregledovalniki preidejo na naslednjo v mapi;
- **Outlook**: priloge lahko povlečete ali prilepite iz klasičnega Outlooka;
- **Kontekstni meni**: razširitev druge aplikacije, ki se neha odzivati, ne zamrzne več menija;

#### macOS

- **Koš**: datoteke, premaknjene v koš, je zdaj mogoče obnoviti z razveljavitvijo;
- **Odpri z**: prikaže nameščene aplikacije, ki lahko odprejo datoteko;
- **Nosilci**: nepriklopljene nosilce lahko priklopite iz aplikacije;
- **Bližnjice**: oznake prikazujejo simbole tipk Command, Option in Shift;
- **Posodobitve**: aplikacija najde in prenese ustrezno datoteko dmg;

#### Razširitve

- **Čakalna vrsta namestitev**: namestite več razširitev hkrati; tiste, ki čakajo, lahko prekličete;
- **Velikosti prenosov**: okno za nastavitev prikazuje velikost vsakega orodja, ki ga razširitev potrebuje;
- **Odstranitev**: zahteva potrditev;

#### Dostopnost in jeziki, ki se pišejo od desne proti levi

- **Bralniki zaslona**: seznam in mreža datotek sporočata imena, položaj, izbor, razvrščanje in stanje predmetov;
- **Fokus tipkovnice**: `Tab` se na seznamu datotek ustavi pri enem predmetu namesto pri vsakem;
- **Postavitev od desne proti levi**: meniji, drsniki, paneli in drsna območja so zdaj pravilno razporejeni v perzijščini, hebrejščini in urdujščini;

### Izboljšave uporabniškega vmesnika

- **Obvestila**: nova podoba z ikonami, gumbi za zapiranje in krajšimi potmi;
- **Stran o programu**: različica aplikacije, posodobitve, dnevnik sprememb in povezave projekta so na novem zavihku `O programu` v nastavitvah; kliknite različico, da jo kopirate za prijavo napake;
- **Ozadja**: ozadja mehko prehajajo drugo v drugo, tista, ki jih ni mogoče prenesti, pa se ne ponudijo;
- **Uporabniške mape**: navigacijski panel prikazuje vaše uporabniške mape na vrhu drevesa;

### Varnost

- **Varnostni popravki**: popravki za razširitve in arhive (hvala @EnisAksu in @adityasunny06help-coder za prijavo težav). Posodobitev priporočamo vsem;

### Popravki napak

- **Zamenjava**: odpravljena izguba izvirne datoteke, kadar zamenjava ne uspe;
- **Premik med pogoni**: odpravljeno, da so se datoteke, dodane v mapo med premikanjem, izbrisale skupaj z njo;
- **Spremenjene datoteke**: odpravljena zamenjava datotek, ki so se spremenile po izbiri `Zamenjaj`;
- **Enaka imena**: odpravljen redek primer, ko sta se dve kopiji ali dva arhiva, ki sta hkrati dobila enako ime, lahko prepisala;
- **Priljubljene in oznake**: odpravljeno, da so se izbrisale ob zagonu z odklopljenim pogonom in da niso sledile predmetom, kadar se je premik končal le delno;
- **Kontekstni meni (Windows)**: odpravljen zagon napačnega ukaza pri več izbranih datotekah, na primer ustvarjanje arhiva namesto protivirusnega pregleda;
- **Bližnjica za brisanje**: odpravljeno, da so bližnjice, kot je `Delete`, vplivale na izbrane datoteke, medtem ko je bil odprt meni ali pojavno okno;
- **Gumb Nazaj**: odpravljeno, da se ni bilo mogoče vrniti v mapo, v kateri je bil zavihek odprt;
- **Naslovna vrstica**: odpravljeno, da so se prilepljene poti dodale stari poti in da je bila tipka `Enter` takoj po lepljenju prezrta;
- **Zavrnjene mape**: odpravljeno, da so pot, naslov zavihka in info panel prikazovali prejšnjo mapo, kadar mape ni bilo mogoče odpreti;
- **Preimenovanje**: imena, ki jih rezervira Windows, na primer `CON`, so zdaj zavrnjena, preimenovanje pa deluje na več omrežnih pogonih;
- **Razdeljen pogled**: odpravljeno premikanje ločila v napačno smer po menjavi zavihka in težave z izbiro v podoknih;
- **Obvestila**: odpravljeno, da gumbov ni bilo mogoče klikniti, medtem ko je bilo odprto pogovorno okno, predal ali meni;
- **Tema ikon**: odpravljeno, da so se barvne ikone datotek po prvem ponovnem zagonu nove namestitve spremenile v navadne;
- **Opisi orodij**: odpravljeno, da je opis v stranski vrstici ostal nad seznamom datotek in preprečeval klike;
- **Razširitve**: odpravljeno, da se je namestitev v teku odstranila ob odprtju hitrega pregleda ali tiskanja;
- **Posodobitve**: odpravljena izpuščena preverjanja posodobitev;
- **Opozorila varnostne programske opreme (Windows)**: iskalno indeksiranje in velikosti map ne odpirajo več map, v katerih Windows hrani shranjena gesla;
- **Privzete oznake**: odpravljeno, da so njihova imena v drugih jezikih ostala v angleščini;
- **Prevodi**: popravljeni napačni in manjkajoči prevodi;

---

## [2.3.0] - November 2026

**Povzetek:** Navigacijski panel z drevesom map, možnosti pogleda in združevanje za vsako mapo posebej, razveljavitev operacij z datotekami, prenosna in podpisana različica za Windows, poskusna različica s Chromiumom za Linux, prenovljeni zavihki, kartice map in nadzorna plošča, hitrejši izračun velikosti map, varnejše operacije z datotekami in strožja varnost razširitev.

### Nove funkcije

#### Navigacijski panel

Panel nastavljive širine na levi strani navigatorja. Odpre se z gumbom `Navigacijski panel` v orodni vrstici okna.

- **Drevo**: brskajte po drevesu map vseh pogonov in lokacij, usklajenem z aktivnim podoknom; razširjene nadrejene mape med drsenjem ostanejo pripete na vrhu;
- **Hitri dostop**: oglejte si in upravljajte priljubljene in označene elemente ob seznamu datotek;
- **Operacije z datotekami**: mape v drevesu podpirajo kontekstne menije ter vlečenje in spuščanje;
- **Tipkovnica**: `Ctrl+Left` / `Ctrl+Right` premikata fokus med navigacijskim panelom in podokni z datotekami; v drevesu se s puščičnimi tipkami premikate po razširjenih mapah, `Space` razširi ali strni mapo, `Enter` pa jo hkrati odpre v aktivnem podoknu;

![navigation-panel](./public/changelog/assets/2.3.0/navigation-panel.webp)

#### Možnosti map in združevanje

Vsaka mapa si zdaj zapomni svojo postavitev, razvrščanje, združevanje in prikaz skritih elementov. Spremenite jih v novem meniju `Možnosti te mape` ob hitrem iskanju. V razdeljenem pogledu ima vsako podokno svoj meni.

- **Združi**: združite elemente po `Vrsta` ali `Spremenjeno` ali izberite `Brez`; glave skupin so prikazane na seznamu in v mreži;
- **Skupno razvrščanje**: pri izbiri `Brez` mape niso več vedno nad datotekami, zato razvrščanje po datumu ali velikosti velja za vse elemente;
- **Privzete možnosti**: z `Nastavi trenutne možnosti kot privzete` uporabite možnosti mape kot privzete, z `Ponastavi na privzete nastavitve` pa odstranite lastne možnosti mape;

![folder-options](./public/changelog/assets/2.3.0/folder-options.webp)

![group-by](./public/changelog/assets/2.3.0/group-by.webp)

#### Razveljavitev operacij z datotekami

Ko elemente preimenujete, premaknete ali pošljete v koš, se v obvestilu prikaže gumb `Razveljavi`. Razveljavitev premika v koš v sistemu macOS ni na voljo. V obvestilu so prikazane tudi poti zadevnih elementov, pri preimenovanih in premaknjenih pa stara in nova pot.

#### Izbira več obsegov in izbira s tipkovnico

Izberite več skupin datotek, ne da bi izgubili trenutni izbor.

- **Več obsegov**: držite `Ctrl+Shift` in kliknite, da izboru dodate še en obseg;
- **Izbira s tipkovnico**: držite `Shift` in pritiskajte puščične tipke, da razširite ali skrčite izbor;

#### Podvajanje zavihka

Podvojite zavihek iz njegovega kontekstnega menija ali pritisnite `Ctrl+Alt+T`, da podvojite trenutnega.

#### Ločevanje zavihkov razdeljenega pogleda

Z desno tipko kliknite zavihek razdeljenega pogleda in izberite `Loči zavihke`, da vsako podokno odprete v svojem zavihku.

![duplicate-and-separate-tabs](./public/changelog/assets/2.3.0/duplicate-and-separate-tabs.webp)

#### Prenosna in podpisana različica za Windows

- **Prenosna različica (poskusna)**: zaženite aplikacijo brez namestitve; podatki so v mapi `sigma-file-manager-data` poleg aplikacije. Potrebno je okolje WebView2, ki je vključeno v Windows 11;
- **Posodobitve prenosne različice**: nova različica se prenese v mapo aplikacije, staro pa zamenjate sami; mapa s podatki se ohrani;
- **Podpisane različice**: namestitveni program za Windows in prenosna aplikacija sta zdaj digitalno podpisana; brezplačno podpisovanje zagotavlja SignPath.io, potrdilo pa SignPath Foundation;

#### Različica s Chromiumom za Linux

Poskusni AppImage, ki namesto WebKitGTK vključuje Chromium, za sisteme, kjer je običajna različica počasna. Običajne različice za Linux so še vedno na voljo.

- **Zahteve**: potreben je X11 ali XWayland; prenos je večji, približno 175 MB;
- **Ločene posodobitve**: vsak AppImage se posodablja na svojo različico;
- **Prenosni podatki**: poleg katerega koli AppImage ustvarite mapo `sigma-file-manager-data`, da bodo podatki shranjeni v njej;

### Razširitve

#### Varnost razširitev

Razširitve so strožje ločene od aplikacije in omrežja.

- **Dostop do omrežja**: koda razširitev se ne more več neposredno povezati z omrežjem; zahteve gredo prek API-ja HTTP in njegovega seznama dovoljenih gostiteljev. Vdelani pogledi lahko še vedno nalagajo oddaljene slike, pisave in sloge;
- **Strani stranske vrstice**: strani HTML razširitev zdaj tečejo v peskovniku brez dostopa do aplikacije in omrežja;
- **Dovoljenja**: dovoljenja za ukaze lupine se zdaj preverjajo v zaledju aplikacije glede na manifest nameščene razširitve;
- **Prenosi**: prenosi razširitev ne morejo več doseči naslovov zasebnih omrežij prek preusmeritev ali sprememb DNS;

### Nove nastavitve

- **Stran ob zagonu**: izberite stran, ki se prikaže ob zagonu aplikacije, ali znova odprite zadnjo;
  `Nastavitve > Splošno > Stran ob zagonu`
- **Privzeti terminal**: izberite terminal za `Odpri v terminalu` in `Alt+T` ali vnesite ukaz po meri;
  `Nastavitve > Splošno > Privzeti terminal`
- **Privzeta mapa**: izberite mapo za nove zavihke: uporabniško mapo, lokacije ali mapo po meri;
  `Nastavitve > Zavihki > Privzeta mapa`
- **Združi**: izberite privzeto združevanje za vse mape;
  `Nastavitve > Videz uporabniškega vmesnika > Združi`
- **Samodejni predogled**: izberite vrste datotek, ki ob izbiri naložijo predogled v informacijskem panelu; druge prikažejo gumb `Naloži predogled`;
  `Nastavitve > Videz uporabniškega vmesnika > Info panel > Samodejni predogled`
- **Omejitev za velike datoteke**: datoteke PDF in slike v polni velikosti nad to velikostjo se ne naložijo samodejno;
  `Nastavitve > Videz uporabniškega vmesnika > Info panel > Omejitev za velike datoteke`
- **Mešaj z**: učinek ozadja mešajte z vmesnikom ali z izbrano barvo polnila; dodan je način `Linearno posvetljevanje (dodaj)`;
  `Nastavitve > Videz uporabniškega vmesnika > Vizualni učinki > Mešaj z`

![startup-page-setting](./public/changelog/assets/2.3.0/startup-page-setting.webp)

![default-directory-setting](./public/changelog/assets/2.3.0/default-directory-setting.webp)

### Nove bližnjice

- **Navigacijski panel** (`Alt+Q`): prikaže ali skrije navigacijski panel;
- **Informacijski panel** (`Alt+E`): prikaže ali skrije informacijski panel;
- **Premikanje med podokni** (`Ctrl+Left` / `Ctrl+Right`): izbere element v isti vrstici drugega podokna in zdaj premakne fokus tudi na navigacijski panel;
- **Preklopi na naslednji / prejšnji zavihek** (`Ctrl+Tab` / `Ctrl+Shift+Tab`): preklapljanje med odprtimi zavihki;
- **Podvoji trenutni zavihek** (`Ctrl+Alt+T`): odpre kopijo trenutnega zavihka;
- **Odpri nov zavihek** (`Ctrl+T`): zdaj odpre privzeto mapo, tako kot gumb plus v vrstici zavihkov, namesto trenutne;

### Novi jeziki

- **Armenščina** (`Հայերեն`): popoln prevod (`Nastavitve > Splošno > Jezik`);

### Izboljšave uporabniške izkušnje

#### Nadzorna plošča

Stran nadzorne plošče ima novo obliko s pregledom priljubljenih, označenih, pogostih in nedavno ogledanih elementov.

- **Stranska vrstica oznak**: iščite, ustvarjajte, preimenujte, prebarvajte, brišite in prerazporejajte oznake;
- **Označeni elementi**: filtrirajte po vrsti, razvrščajte ter preklapljajte med seznamom in mrežo;
- **Kartice elementov**: prikazujejo predogled, velikost in pot ter imajo gumb, ki odpre vsebujočo mapo;
- **Potrditev**: praznjenje seznama in brisanje oznake je zdaj treba potrditi;

![dashboard-tagged](./public/changelog/assets/2.3.0/dashboard-tagged.webp)

![dashboard-tagged-grid](./public/changelog/assets/2.3.0/dashboard-tagged-grid.webp)

#### Odložišče

- **Elementi iz drugih aplikacij**: datoteke in slike, kopirane v drugih aplikacijah, imajo zdaj svoj kompaktni pripomoček, ki prikazuje izvorno aplikacijo;
- **Načini prenosa**: prilepite elemente enega za drugim, prilepite vse ali jih povlecite kamor koli v navigatorju;
- **Seznam odložišča**: seznam pripravljenih elementov ima novo obliko s predogledi, celotnimi potmi in velikostmi datotek;

![external-clipboard](./public/changelog/assets/2.3.0/external-clipboard.webp)

#### Velikosti map

Velikosti map se izračunajo hitreje in ne upočasnjujejo več navigacije.

- **Najprej vidne mape**: najprej se izračunajo mape na zaslonu;
- **Vzporedni izračun**: velike mape pregleda več niti z nizko prioriteto, velikosti podmap pa se sproti shranjujejo;
- **Delne velikosti**: ko hitremu pregledu zmanjka časa, se prešteta velikost prikaže kot najmanjša vrednost, na primer `14.2 GB+`;
- **Sprotni napredek**: `Pridobi velikost` prikazuje naraščajočo velikost in ga je mogoče kadar koli preklicati;
- **Neberljive mape**: mape, ki jih ni mogoče prebrati, so označene, namesto da bi prikazovale `0 B`;

![folder-size](./public/changelog/assets/2.3.0/folder-size.webp)

#### Hitri dostop in oznake

- **Prerazporejanje**: razdelke in elemente v panelu hitrega dostopa prerazporedite z vlečenjem;
- **Vrstni red oznak**: oznake v urejevalniku povlecite, da spremenite vrstni red prikaza;
- **Stolpec oznak**: prikaže toliko oznak, kolikor jih je mogoče, namesto samo prve;

![quick-access-and-tags](./public/changelog/assets/2.3.0/quick-access-and-tags.webp)

#### Arhivi

- **Spori**: razpakiranje vpraša, kaj storiti z datotekami, ki že obstajajo;
- **Korenska mapa**: `Razširi sem` zdaj ohrani korensko mapo arhiva;
- **Čiščenje**: datoteke, ki ostanejo po neuspelem razpakiranju, se odstranijo;

#### Poti, terminal in nastavitve

- **Pot do uporabniške mape**: `~` se razširi v uporabniško mapo v naslovni vrstici, prilepljenih poteh in nastavitvi privzete mape;
- **Odpri v terminalu**: privzeti terminal je prvi v meniju `Odpri v terminalu`, namigi pa pojasnijo, kako odpreti kateri koli terminal kot skrbnik (držite `Shift`);
- **Iskanje po nastavitvah**: ujemajoče se bližnjice so zdaj prikazane med rezultati;
- **Informacijski panel**: navigator si zapomni, ali je informacijski panel prikazan;
- **Omrežni pogoni**: v sistemu Windows premik v koš z lokacij brez koša pred trajnim izbrisom zahteva potrditev;
- **Obnovitev podatkov**: poškodovane nastavitve in delovni prostori se ob zagonu obnovijo iz varnostne kopije, o čemer vas obvesti obvestilo;

![settings-search](./public/changelog/assets/2.3.0/settings-search.webp)

### Izboljšave uporabniškega vmesnika

- **Vrstica zavihkov**: zavihki so v obrobljeni vrstici in prikazujejo ikono mape, pogona ali iskanja; zavihki razdeljenega pogleda prikazujejo obe mapi z ločilom med njima;
- **Kartice map**: kartice v mreži imajo obliko mape in pikčasti merilnik, ki prikazuje velikost na lestvici od KB do TB; deluje z vgrajenimi in sistemskimi ikonami ter ikonami razširitev;
- **Mreža**: bolj pregledna postavitev z enotnimi razmiki;

![tab-bar-redesign](./public/changelog/assets/2.3.0/tab-bar-redesign.webp)

![folder-cards](./public/changelog/assets/2.3.0/folder-cards.webp)

### Popravki napak

- **Razpakiranje arhivov**: odpravljeno postavljanje datotek zunaj njihovih map, kadar ima arhiv več elementov na najvišji ravni;
- **Stiskanje arhivov**: odpravljena napaka pri stiskanju map z okvarjenimi povezavami ali povezavami do map;
- **Zamenjava**: odpravljeno, da je `Zamenjaj` izbrisal mapo, ki vsebuje kopirani ali premaknjeni element;
- **Povezave**: odpravljeno, da sta kopiranje in združevanje sledila povezavam, namesto da bi jih ohranila, ter da okvarjenih povezav ni bilo mogoče kopirati, premakniti, preimenovati ali izbrisati;
- **Preklic**: odpravljeno, da preklic ni ustavil kopiranja sredi velike datoteke ali združevanja;
- **Izrezovanje in lepljenje**: odpravljeno kopiranje izrezanih elementov namesto premikanja v sistemih Linux in macOS;
- **Imena datotek**: odpravljeno branje leve poševnice v imenih kot ločila poti v sistemih Linux in macOS;
- **Preimenovanje**: odpravljena nezmožnost spremembe samo velikih in malih črk v imenu ter sprejemanje imen z ločili poti;
- **Premaknjeni elementi**: odpravljeno, da so priljubljene, oznake, zgodovina in zavihki ohranili stare poti;
- **Skupna raba SMB**: odpravljena napaka pri premikanju v koš v omrežnih mapah;
- **Hitro iskanje**: odpravljeno izpuščanje pik, vezajev, presledkov in drugih ločil iz poizvedbe;
- **Osveževanje map**: odpravljeno, da se podokna z isto mapo niso več osveževala, ko je eno od njih odprlo drugo mapo, ter utripanje števila elementov in stanja povezav;
- **Odklopljeni pogoni**: odpravljeno, da je stari seznam datotek ostal na zaslonu po odklopu ali izmetu pogona;
- **Aktivno podokno**: odpravljeno, da klik na prazno območje ni aktiviral podokna;
- **Ikone po meri**: odpravljeno utripanje ikon ob prvem nalaganju;
- **Pogoni v stranski vrstici**: odpravljeno, da se pogoni s srednjim klikom niso odprli v novem zavihku;
- **Kazalec za vlečenje**: odpravljeno, da se je kazalec zataknil po hitrem vlečenju zavihka ali stolpca;
- **Stanje okna**: odpravljena napačna velikost okna po celozaslonskem načinu, povečavi in pripenjanju ter dvoklik na vrh okna, ki ga ni povečal;
- **Skupna raba LAN**: odpravljeno zadrževanje velikih nalaganj v pomnilniku;
- **Teme (Linux)**: odpravljeno sesutje ob menjavi teme pri izklopljenem sestavljanju slike;
- **Flatpak (Linux)**: odpravljeno sesutje ob zagonu in posodobljeno zastarelo okolje GNOME;
- **Datumi**: odpravljeni prazni datumi, kadar je sistemska lokalizacija `C`;
- **Prevodi**: odpravljene napačne kratke oznake v številnih jezikih;

---

## [2.2.0] - July 2026

**Povzetek:** Integracija s sistemskim odložiščem, izbiranje z okvirjem, povezani razdeljeni pogled, upravljanje povezav, ZIP-arhivi z geslom, sistemsko okno Lastnosti v sistemu Windows, nove zmožnosti API-jev za razširitve, podpora za hebrejščino in izboljšave navigatorja.

### Nove funkcije

#### Integracija sistemskega odložišča

Kopirajte in prilepite datoteke, mape in slike med Sigma File Manager in drugimi aplikacijami prek sistemskega odložišča.

- **Prenos datotek med aplikacijami**: kopirajte ali izrežite elemente v SFM in jih prilepite v aplikacije, kot je Raziskovalec, ali pa s `Ctrl+V` v navigator prilepite poti in datoteke, kopirane v drugih aplikacijah;
- **Lepljenje slik**: prilepite slike, kopirane iz brskalnikov in drugih aplikacij, neposredno v mapo;
- **Razreševanje sporov**: če prilepljeni elementi že obstajajo, izberite `Preimenuj` ali `Združi`; za posamezne datoteke so na voljo možnosti Zamenjaj, Preskoči, Obdrži obe ali Uporabi za vse;
- **Orodna vrstica odložišča**: po želji v orodni vrstici prikažite slike in poti datotek, kopirane v drugih aplikacijah;

Vidnost orodne vrstice lahko nastavite v `Nastavitve > Videz uporabniškega vmesnika > Odložišče`. Lepljenje s `Ctrl+V` deluje tudi, ko je orodna vrstica skrita.

![system-clipboard](./public/changelog/assets/2.2.0/system-clipboard.webp)

#### Izbiranje z okvirjem

Po praznem prostoru v navigatorju povlecite izbirni okvir in z njim izberite več elementov.

- **Modifikacijske tipke**: držite `Ctrl` ali `Shift`, da elemente dodate trenutnemu izboru; držite `Alt`, da izbor obrnete;
- **Lažji začetek izbiranja**: po želji povečajte odmike v seznamu in mreži, da boste okvir lažje začeli vleči na praznem prostoru;

Omogočite v `Nastavitve > Splošno > Pogled datotek > Omogoči izbiranje z okvirjem`.

![box-selection](./public/changelog/assets/2.2.0/box-selection.webp)

#### Povezani razdeljeni pogled

Novi način razdeljenega pogleda `Povezan` poenostavi delo v stolpcih: ko v prvem podoknu izberete mapo, se njena vsebina prikaže v drugem.

Obstoječi neodvisni način `Razdeljen` ostaja nespremenjen. Način izberite v meniju možnosti navigatorja pod `Način razdeljenega pogleda`, razdeljeni pogled pa vklopite ali izklopite s `Ctrl+S`.

Posodobljena je tudi ikona podokna z informacijami, da jo je lažje razlikovati od ikone razdeljenega pogleda.

![linked-split-view](./public/changelog/assets/2.2.0/linked-split-view.webp)

#### Upravljanje povezav

Ustvarjajte datotečne povezave in preverjajte njihove podatke neposredno v navigatorju.

- **Ustvarjanje povezav**: v kontekstnem meniju izberite `Ustvari povezavo`, da ustvarite simbolno ali trdo povezavo, bližnjico oziroma spoj;
- **Stolpci povezav**: seznam lahko prikaže stolpce Vrsta, Povezave, Cilj povezave in Stanje povezave (`Veljavna`, `Prekinjena`, `Neznana`, `Nepodprta`);
- **Odpiranje povezav**: bližnjice imenikov in simbolne povezave do map odprejo ciljni imenik v navigatorju, drugi cilji pa se odprejo s privzeto aplikacijo;

![link-handling](./public/changelog/assets/2.2.0/link-handling.webp)

#### Sistemsko okno Lastnosti

V sistemu Windows lahko sistemsko okno Lastnosti za izbrane elemente odprete iz kontekstnega menija, menija dejanj, z `Alt+Enter` ali dvojnim klikom ob pritisnjeni tipki `Alt`.

![native-properties](./public/changelog/assets/2.2.0/native-properties.webp)

#### Spreminjanje velikosti in prerazporejanje stolpcev v seznamskem pogledu

Širino in vrstni red stolpcev v seznamskem pogledu lahko prilagodite svojemu načinu dela.

- **Spreminjanje širine**: povlecite rob stolpca;
- **Vrstni red in vidnost**: nastavite ju v pojavnem meniju `Stolpci` v glavi seznama;
- **Možnosti širine**: `Zapolni razpoložljivo širino` in `Nastavi najmanjše širine`;

![list-column-resize](./public/changelog/assets/2.2.0/list-column-resize.webp)

#### Naslov korenskih lokacij

Novi korenski naslov `Lokacije` združuje pogone in navidezne lokacije, da lahko med njimi hitreje preklapljate.

- **Naslovna vrstica**: iz korena pogona se pomaknite eno raven višje ali odprite `Lokacije` iz naslovne vrstice oziroma urejevalnika naslova;
- **Priljubljene in oznake**: naslov `Lokacije` lahko tako kot druge imenike dodate med priljubljene in mu dodelite oznake;
- **Razdeljen pogled**: še posebej uporabno za preklapljanje pogonov med podokni, ne da bi zapustili navigator;

![root-locations-address](./public/changelog/assets/2.2.0/root-locations-address.webp)

### Razširitve

#### API-ji in pogledi razširitev

Razširitve imajo na voljo več zmožnosti aplikacije in gradnikov uporabniškega vmesnika.

- **Lokalne izvršljive datoteke**: nastavite samodejno namestitev odvisnosti razširitve ali ročno izberite lokalne izvršljive datoteke (`Razširitve > Odvisnosti`);
- **Zahteve HTTP**: razširitve lahko pošiljajo zahteve HTTP gostiteljem, dovoljenim v njihovem manifestu;
- **Nadzor pogleda**: razširitve z ustreznim dovoljenjem lahko spreminjajo postavitev in razvrščanje navigatorja;
- **API odložišča**: razširitve z ustreznim dovoljenjem lahko berejo in spreminjajo vsebino odložišča;
- **Pogled s seznamom in podrobnostmi**: nov vzorec uporabniškega vmesnika razširitve z iskanjem po seznamu in podoknom s podrobnostmi;

![extension-local-binaries](./public/changelog/assets/2.2.0/extension-local-binaries.webp)

![extension-dependency-config](./public/changelog/assets/2.2.0/extension-dependency-config.webp)

![extension-list-detail](./public/changelog/assets/2.2.0/extension-list-detail.webp)

![extension-http-api](./public/changelog/assets/2.2.0/extension-http-api.webp)

### Nove nastavitve

- **Omogoči izbiranje z okvirjem**: po praznem prostoru povlecite okvir in izberite več elementov;
  `Nastavitve > Splošno > Pogled datotek > Omogoči izbiranje z okvirjem`
- **Povečaj razmike v pogledu datotek**: povečajte odmike v seznamu in mreži, da boste lažje začeli izbirati;
  `Nastavitve > Splošno > Pogled datotek > Povečaj razmike v pogledu datotek`
- **Ohrani okno hitrega predogleda v pomnilniku**: okno ostane naloženo in se odpre takoj (porabi približno 200 MB);
  `Nastavitve > Splošno > Zmogljivost > Ohrani okno hitrega predogleda v pomnilniku`
- **Ohrani okno za tiskanje v pomnilniku**: okno ostane naloženo in se odpre takoj (porabi približno 200 MB);
  `Nastavitve > Splošno > Zmogljivost > Ohrani okno za tiskanje v pomnilniku`
- **Orodna vrstica odložišča za zunanje slike**: prikažite orodno vrstico odložišča za slike, kopirane v drugih aplikacijah;
  `Nastavitve > Videz uporabniškega vmesnika > Odložišče`
- **Orodna vrstica odložišča za zunanje poti**: prikažite orodno vrstico odložišča za poti datotek, kopirane v drugih aplikacijah;
  `Nastavitve > Videz uporabniškega vmesnika > Odložišče`
- **Dinamična velikost podokna z informacijami**: velikost naj se prilagaja samodejno; ročno spreminjanje velikosti to možnost izklopi;
  `Nastavitve > Videz uporabniškega vmesnika > Podokno z informacijami > Dinamična velikost podokna z informacijami`
- **Slika polne velikosti v predogledu**: v podoknu z informacijami prikažite slike v polni ločljivosti;
  `Nastavitve > Videz uporabniškega vmesnika > Podokno z informacijami > Prikaži sliko polne velikosti v predogledu`
- **Privzeto utišaj predogled videoposnetka**: med brskanjem predvajajte videoposnetke v podoknu z informacijami brez zvoka;
  `Nastavitve > Videz uporabniškega vmesnika > Podokno z informacijami > Privzeto utišaj predogled videoposnetka`
- **Samodejno predvajaj predoglede videoposnetkov**: izbrani videoposnetek se samodejno začne predvajati v podoknu z informacijami;
  `Nastavitve > Videz uporabniškega vmesnika > Podokno z informacijami > Samodejno predvajaj predogled videoposnetka`

### Nove bližnjice

- **Sistemsko okno Lastnosti** (`Alt+Enter`): odprite sistemsko okno Lastnosti za izbrane elemente v sistemu Windows;

### Novi jeziki

- **Hebrejščina** (`עברית`): popoln prevod s podporo za vmesnik od desne proti levi (`Nastavitve > Splošno > Jezik`);

### Izboljšave uporabniške izkušnje

#### Razpakiranje arhivov

Zdaj lahko razpakirate šifrirane ZIP-arhive in arhive z imeni datotek v kodiranjih, ki niso UTF-8.

- **ZIP z geslom**: ko ga razpakiranje zahteva, vnesite geslo arhiva;
- **Kodiranje imen datotek**: kodiranje izberite v `Možnosti razpakiranja arhiva`; najprej se uporabi samodejno zaznavanje, regionalna kodiranja pa so združena med nadomestnimi možnostmi;

![archive-extraction-options](./public/changelog/assets/2.2.0/archive-extraction-options.webp)

![archive-extraction-encoding](./public/changelog/assets/2.2.0/archive-extraction-encoding.webp)

#### Razvrščanje mreže

Mrežni pogled ima zdaj v meniju možnosti navigatorja lastne nastavitve razvrščanja.

- **Razvrsti po**: Ime, Elementi, Velikost, Spremenjeno, Ustvarjeno, Oznake, Vrsta, Povezave in Stanje povezave;
- **Smer**: naraščajoči ali padajoči vrstni red se shrani ločeno od razvrščanja v seznamskem pogledu;

![grid-sorting](./public/changelog/assets/2.2.0/grid-sorting.webp)

#### Razširitve lupine

V razdelku `Razširitve lupine` kontekstnega menija so zdaj na voljo sodobna dejanja lupine, ki so jih registrirale druge aplikacije.

![shell-extensions](./public/changelog/assets/2.2.0/shell-extensions.webp)

#### Obnovitev stanja seje

Ko se med isto sejo vrnete na stran ali v podokno, se obnovijo položaji pomikanja in aktivni zavihki.

#### Zmogljivost navigatorja

Brskanje po velikih mapah in predstavnostnih datotekah je hitrejše in porabi manj pomnilnika.

- **Prvo nalaganje**: imeniki se ob prvem odpiranju naložijo hitreje;
- **Nalaganje ikon**: prilagojene in sistemske ikone se prikažejo z manjšo zakasnitvijo;
- **Pomikanje po seznamu**: seznami v velikih imenikih se pomikajo bolj gladko;
- **Predogledi predstavnostnih datotek**: slike, GIF-i in videoposnetki se odzivajo hitreje in porabijo manj pomnilnika;
- **Indeksiranje**: indeksiranje globalnega iskanja je zanesljivejše;

#### Domača stran in kontekstni meniji

- **Prekini povezavo**: kadar je podprto, lahko omrežne ali izmenljive nosilce odklopite iz kontekstnega menija;
- **Zapri vse dvojnike**: ukaz `Zapri vse dvojnike` v meniju zavihka zdaj zapre vse zavihke s podvojenimi potmi v delovnem prostoru, ne le kopij trenutnega zavihka;
- **Desni klik za počistitev**: desni klik na prazno ozadje navigatorja pred odpiranjem menija ozadja počisti trenutno izbiro;
- **Dejanja domače strani**: kontekstni meni se po izbiri dejanja zapre, ukaz `Odpri v novem zavihku` odpre navigator, novi zavihki pa se samodejno pomaknejo v vidno območje;
- **Območje vlečenja okna**: pri naslovnih vrsticah v slogu Linuxa območje vlečenja poteka tudi čez gumbe orodne vrstice, zato je okno lažje premikati;

![window-drag-region](./public/changelog/assets/2.2.0/window-drag-region.webp)

### Izboljšave uporabniškega vmesnika

- **Kazalnik aktivnega podokna**: jasnejša oznaka aktivnega podokna v vrstici stanja, ko je razdeljen pogled vklopljen;
- **Podokno z informacijami s spremenljivo velikostjo**: z vlečenjem spremenite širino podokna in razmerje med predogledom ter podrobnostmi;
- **Kompaktno podokno z informacijami**: gostejša razporeditev lastnosti;
- **Dejanja kontekstnega menija**: ukaz `Uredi kartico` je prikazan kot poseben gumb, vsi gumbi dejanj pa so manjši;
- **Slog navigatorja**: izboljšave vključujejo prilagodljivo postavitev, videz aktivnih zavihkov v razdeljenem pogledu in pogled razširitev v ukazni paleti;
- **Vmesnik od desne proti levi**: izboljšana poravnava za jezike, ki se pišejo od desne proti levi;

![resizable-info-panel](./public/changelog/assets/2.2.0/resizable-info-panel.webp)

![compact-info-panel](./public/changelog/assets/2.2.0/compact-info-panel.webp)

### Popravki napak

- **Iskanje med tipkanjem**: odpravljena je napaka, zaradi katere se hitro iskanje pri nelatiničnih razporeditvah tipkovnice ni vklopilo;
- **Nalaganje imenika**: elementi po končanem nalaganju imenika ne spremenijo več vrstnega reda;
- **Prilagojene ikone**: zmanjšana je bila opazna zakasnitev pri nalaganju prilagojenih ikon;
- **Kartice mreže**: kartice med nalaganjem ne spreminjajo več velikosti;
- **Drsnik mreže**: drsnik se ne skriva več za pritrjenimi glavami;
- **Hitra izbira**: odpravljena je napaka, zaradi katere je hitra izbira včasih odprla datoteko;
- **Bližnjica terminala**: `Alt+T` zdaj odpre terminal za izbrani element namesto za trenutni imenik;
- **Odpiranje datotek**: datoteke se ne zaženejo več iz napačnega delovnega imenika;
- **Skupne rabe SMB**: datoteke v skupnih rabah SMB je znova mogoče odpreti;
- **Poti WSL**: popravljeno je obravnavanje gostiteljskih poti UNC za WSL v sistemu Windows; `//wsl.localhost` se prepozna kot navidezni seznam distribucij;
- **Privzeti upravitelj datotek**: nastavitev ostaja na voljo pri neposrednih namestitvah za Windows; v različici iz trgovine Microsoft Store je zdaj prikazana kot nedostopna;
- **AppImage (Linux)**: popravljeno `Could not create default EGL display: EGL_BAD_PARAMETER`;
- **Namestitev razširitev (Linux)**: odpravljene so napake pri nameščanju paketov razširitev z več datotekami;
- **Podrobnosti razširitve**: popravljena je poravnava strani s pregledom;
- **Prebuditev naprave**: aplikacija po prebuditvi naprave ne obtiči več v stanju nalaganja;
- **Obvestila o posodobitvah**: obvestila se ne prikazujejo več za neizdane različice;
- **Vmesnik od desne proti levi**: odpravljene so težave s postavitvijo;
- **Prevodi**: popravljeni manjkajoči in napačni prevodni nizi;

---

## [2.1.0] - May 2026

**Povzetek:** Hitrejši navigator, ustvarjene sličice, teme iz razširitev, tiskanje, predogledi datotek, nove bližnjice, izboljšan urejevalnik naslova, prenovljeno središče stanja ter boljša uporaba zavihkov in navigacije.

### Nove funkcije

#### Tiskanje

Natisnite izbrane datoteke neposredno iz navigatorja prek kontekstnega menija, menija dejanj ali s `Ctrl+O`.

- **Podprti formati**: slike, PDF, besedilni formati;
- **Hiter izhod**: zaprite pogled tiskanja s `Escape`;

![printing](./public/changelog/assets/2.1.0/printing.webp)

#### Vlečenje datotek na zavihke

Povlecite datoteke ali imenike na zavihke, da jih premaknete ali kopirate v imenik drugega zavihka.

- **Zavihki kot cilji**: med vlečenjem datotek v navigatorju jih lahko spustite na zavihke;
- **Preklop ob zadržanju kazalca**: med vlečenjem zadržite kazalec nad zavihkom, da ga pred spustom odprete;
- **Razdeljeni zavihki**: skupine zavihkov imenikov sprejemajo datoteke kot prej, pri tem pa ohranijo strukturo zavihkov razdeljenega pogleda;

![file-drop-to-tabs](./public/changelog/assets/2.1.0/file-drop-to-tabs.webp)

#### Predogled datotek v podoknu z informacijami

Podokno z informacijami lahko zdaj prikaže vse vrste datotek, ki jih podpira hitri predogled, ne le slik in videoposnetkov.

- **Predogledi predstavnostnih datotek**: slike uporabljajo ustvarjene sličice, videoposnetki in zvok imajo običajne kontrolnike, PDF-ji pa se prikažejo neposredno v podoknu;
- **Predogledi besedila**: besedilne datoteke prikažejo kratek, dekodiran predogled z varno omejitvijo velikosti;
- **Nepodprte datoteke**: pri nepodprtih datotekah in mapah se še naprej prikažejo preproste nadomestne ikone;

![info-panel-file-preview](./public/changelog/assets/2.1.0/info-panel-file-preview.webp)

#### Stolpci seznama navigatorja

Seznamski pogled ima več izbirnih stolpcev in priročnejše upravljanje metapodatkov neposredno v seznamu.

- **Stolpec Ustvarjeno**: prikažite in razvrščajte po datumu ustvarjanja;
- **Stolpec Oznake**: prikažite oznake neposredno v seznamskem pogledu ter dodajajte, odstranjujte ali urejajte oznake iz stolpca;

![navigator-list-columns](./public/changelog/assets/2.1.0/navigator-list-columns.webp)

### Razširitve

#### Teme aplikacije iz razširitev

Razširitve lahko zdaj dodajajo celovite barvne teme aplikacije. Nameščene teme razširitev se prikažejo v izbirniku tem.

#### Teme ikon iz razširitev

Razširitve lahko zdaj dodajajo teme ikon za mape in datoteke v navigatorju.

- **Ločene izbire**: teme ikon map in datotek izberite neodvisno v `Nastavitve > Videz uporabniškega vmesnika > Tema ikon`;
- **Vgrajene teme in teme razširitev**: uporabite vgrajeno privzeto ali sistemsko temo ikon oziroma katero koli temo omogočene razširitve;
- **Pravila ikon**: teme lahko določijo ikone glede na končnico ali ime datoteke, ime mape in stanje razširjene mape;

### Nove nastavitve

- **Krepko besedilo aktivnega zavihka**: naslov aktivnega zavihka izpišite krepko (`Nastavitve > Zavihki > Videz zavihkov > Krepko besedilo aktivnega zavihka`);

![bold-active-tab-text-setting](./public/changelog/assets/2.1.0/bold-active-tab-text-setting.webp)

### Nove bližnjice

- **Preklopi razdeljen pogled** (`Ctrl+S`): prikažite ali skrijte razdeljen pogled v navigatorju;
- **Obnovi zaprti zavihek** (`Ctrl+Shift+T`): obnovite nazadnje zaprto skupino zavihkov;
- **Ustvari datoteko / imenik** (`Ctrl+Shift+M` / `Ctrl+Shift+N`): ustvarite novo datoteko ali imenik v trenutnem imeniku;
- **Natisni izbrano datoteko** (`Ctrl+O`): natisnite izbrano datoteko;
- **Odpri kopirano pot** (`Ctrl+Shift+V`): odprite veljavno pot iz odložišča;
- **Preklopi strani** (`Alt+1` - `Alt+5`): preklapljajte med Domov, Navigator, Nadzorna plošča, Nastavitve in Razširitve;
- **Navigacija po zgodovini imenika** (`Alt+Left` / `Alt+Right`): pojdite nazaj ali naprej po zgodovini navigatorja;
- **Pojdi v nadrejeni imenik** (`Alt+Up`): pojdite v nadrejeni imenik;
- **Gumbi zgodovine miške** (`Mouse Button 4` / `Mouse Button 5`): krmarite nazaj in naprej s stranskimi gumbi miške;

![create-file-directory-shortcuts](./public/changelog/assets/2.1.0/create-file-directory-shortcuts.webp)

![navigator-shortcuts](./public/changelog/assets/2.1.0/navigator-shortcuts.webp)

### Izboljšave uporabniške izkušnje

#### Zmogljivost velikih imenikov

Navigacija, hitro iskanje in mape z veliko predstavnostnimi datotekami delujejo hitreje ter porabijo manj pomnilnika.

- **Ustvarjene sličice**: slike in videoposnetki dobijo manjše sličice, zato posamezni kartici datoteke ni treba naložiti celotne predstavnostne datoteke;
- **Progresivne slike**: kartice slik v mreži lahko prikažejo zamegljeno sličico nizke ločljivosti, preden je končna sličica pripravljena;
- **Preklic ustvarjanja sličic**: ob spremembi mape ali vidnih elementov se lahko ustvarjanje prekine;
- **Zmogljivost upodabljanja**: vsebina velikih imenikov se upodablja učinkoviteje, hitri predogled pa uporablja ustvarjene sličice in navidezni seznam;

![low-res-image-thumbnail-preview](./public/changelog/assets/2.1.0/low-res-image-thumbnail-preview.webp)

#### Hitro iskanje

Hitro iskanje ima zdaj dva načina: pasivni in aktivni:

- **Pasivni način**: vklopi se samodejno ob začetku tipkanja, filtrira elemente brez prehoda v iskalno polje in ne ovira navigacije.
- **Aktivni način**: vklopi se s `Ctrl+F`, premakne fokus v iskalno polje in začasno onemogoči navigacijo, vendar omogoča natančnejše urejanje poizvedbe.

Druge spremembe:

- **Tipkanje za filtriranje**: alfanumerične tipke v aktivnem podoknu vedno zaženejo hitro iskanje v pasivnem načinu;
- **Navigacija s tipkovnico**: prvi rezultat se izbere samodejno;
- **Pojavno okno**: okno hitrega iskanja je kompaktnejše in manj prekriva vsebino imenika;

![quick-search](./public/changelog/assets/2.1.0/quick-search.webp)

#### Urejevalnik naslova

Urejevalnik naslova lahko zdaj uporabite za hitro odpiranje datotek in poti.

- **Datoteke in imeniki**: odprite datoteke in imenike iz urejevalnika naslova;
- **Pogoste poti**: preklopite v poseben način za hitro odpiranje pogosto uporabljenih poti;
- **Predlogi**: izbirajte med elementi imenika, natančnimi ujemanji, nedavnimi potmi, označenimi elementi, uporabniškimi mapami in sistemskimi pogoni;
- **Dejanja s tipkovnico**: iz urejevalnika se premikajte nazaj, naprej ali navzgor in prikažite element v nadrejenem imeniku;

![address-editor](./public/changelog/assets/2.1.0/address-editor.webp)

#### Središče stanja

Središče stanja je zdaj kompakten pripomoček v orodni vrstici z jasnejšo razvrstitvijo operacij.

- **Število aktivnih operacij**: gumb v orodni vrstici se razširi v kompaktno značko s številom dejavnih operacij;
- **Skupine operacij**: dejavne in dokončane operacije so ločene, dokončane pa so zbrane v zložljivem razdelku;
- **Prekliči vse**: iz glave razdelka lahko hkrati prekličete vse dejavne operacije;
- **Kartice operacij**: vrsta in stanje sta označena jasneje, na primer `Kopiranje | Uspeh` ali `Arhiviranje | Napaka`;
- **Obnovitev odložišča**: ko je operacija lepljenja dodana v čakalno vrsto, se odložišče počisti, ob neuspehu pa se njegova vsebina obnovi;

![status-center](./public/changelog/assets/2.1.0/status-center.webp)

#### Navigacija in zavihki

Krmarjenje po navigatorju in delovanje zavihkov sta predvidljivejša.

- **Pogoni v stranski vrstici**: klik na pogon v navigacijski stranski vrstici ga odpre v trenutnem zavihku;
- **Trenutni imenik**: zadnji del naslova je izrazitejši, z desnim klikom nanj pa odprete kontekstni meni trenutnega imenika;
- **Zaprti zavihki**: obnovljeni zavihki se vrnejo na prejšnje mesto, upoštevajo preimenovane poti, pri izbrisani poti pa odprejo domačo stran;
- **Odzivna postavitev**: navigacijski gumbi v orodni vrstici se skrčijo prej, naslovni vrstici razdeljenega pogleda se v zelo ozkih podoknih premakneta v drugo vrstico, kompaktni zavihki pa ohranijo enako višino;

![nav-sidebar-drive-current-tab](./public/changelog/assets/2.1.0/nav-sidebar-drive-current-tab.webp)

![current-directory-address-bar](./public/changelog/assets/2.1.0/current-directory-address-bar.webp)

#### Upravljanje bližnjic

Nastavljanje bližnjic in razreševanje sporov sta zdaj jasnejša.

- **Več vezav**: eni akciji dodelite več bližnjic;
- **Nedodeljene bližnjice**: dejanjem lahko odstranite dodeljene bližnjice;
- **Zamenjava ob sporu**: sporno bližnjico zamenjajte neposredno v opozorilu;
- **Kontekstni meni**: bližnjice upravljajte iz kontekstnega menija seznama;

![shortcut-editor](./public/changelog/assets/2.1.0/shortcut-editor.webp)

#### Povleci in spusti

Datoteke lahko zdaj povlečete v drugo aplikacijo tudi po preklopu z Alt+Tab; kazalca ni več treba najprej premakniti iz okna;

### Izboljšave uporabniškega vmesnika

- **Izbirni obris**: izboljšani so njegova prosojnost in odmik, videz glave podokna ter obnašanje fokusa pri uporabi tipkovnice;
- **Vrstica zavihkov**: izboljšani slogi vrstice zavihkov in berljivost aktivnega zavihka;
- **Izbira teme**: izboljšana zasnova izbire teme;
- **Hitri dostop**: dodelan je videz podokna za hitri dostop;
- **Zagonski zaslon**: med zagonom aplikacije se zdaj prikaže uvodni zaslon;
- **Vidnost pojavnih oken**: izboljšana vidnost prosojnih elementov pojavnih oken;
- **Namigi**: dodani namigi na več gumbov orodne vrstice;
- **Prevodi**: izboljšani japonski in vietnamski jezikovni nizi ter očiščena struktura lokalizacije;

![selection-ring](./public/changelog/assets/2.1.0/selection-ring.webp)

![tab-bar-styles](./public/changelog/assets/2.1.0/tab-bar-styles.webp)

![narrow-window-layout](./public/changelog/assets/2.1.0/narrow-window-layout.webp)

### Popravki napak

- **Preslikani pogoni**: obnovljeno je vlečenje datotek iz preslikanih omrežnih pogonov v druge aplikacije;
- **Pomikanje s tipkovnico**: prva vrstica se ne skrije več za pritrjeno glavo;
- **Zastoj ob zagonu**: odpravljeni so redki večminutni zastoji v sistemu Windows, ki so jih povzročali počasni sinhroni sistemski klici med zagonom in preverjanjem posodobitev;
- **Razpakiranje arhivov**: pri razpakiranju se zdaj ohranijo dovoljenja datotek Unix;
- **HTTP razširitev**: obnovljena je obravnava trajnih odgovorov s kodami, ki niso 2xx, čakanje pred ponovnim poskusom pa je mogoče preklicati;
- **Ukazna paleta**: gumb ukazne palete v orodni vrstici znova deluje po spremembi njene bližnjice;
- **Izbira obsega v mreži**: obseg ne vključuje več elementov zunaj svojih meja;
- **Kontekstni meniji**: menija izbranega elementa in trenutnega imenika se po izbiri dejanja zapreta;
- **Registracija bližnjic**: popravljene napake registracije bližnjic po ponovnem nalaganju okna;
- **Uporaba tem**: izbrana tema se zdaj uporabi v vseh oknih;
- **Premiki v macOS**: popravljeni so premiki med nosilci in dodana podpora za aplikacijske pakete kot cilje;
- **Privzeti upravitelj datotek**: obnovitev registra sistema Windows je varnejša, če nastavitev privzetega upravitelja ne uspe ali če se obnavljajo prejšnje sistemske vrednosti;

![keyboard-scroll-floating-header](./public/changelog/assets/2.1.0/keyboard-scroll-floating-header.webp)

---

## [2.0.0-beta.3] - April 2026

**Povzetek:** Sistem razširitev s tržnico, deljenje datotek v lokalnem omrežju, meni za hitri dostop, zip arhivi, WSL pogoni, urejanje oznak, izboljšan hitri predogled in iskanje, izboljšave vizualnih učinkov ter številne izboljšave uporabniške izkušnje in stabilnosti.

### Nove funkcije

#### Sistem razširitev

Popoln sistem razširitev z odprto tržnico.

- **Tržnica**: brskajte, nameščajte in upravljajte razširitve iz tržnice;
- **Lokalna namestitev**: razširitve lahko namestite iz lokalne mape;
- **Ukazna paleta**: nov način za aktiviranje ukazov aplikacije in razširitev;
- **Zmožnosti**: razširitve lahko registrirajo lokalne in globalne bližnjice, elemente kontekstnega menija, nastavitve, celotne strani in ukaze;
- **Upravljanje različic**: namestite lahko različne različice razširitev in omogočite samodejno posodabljanje;
- **Lokalizacija**: razširitve lahko ponudijo prevode za različne jezike;
- **Upravljanje binarnih datotek**: razširitve lahko uporabljajo binarne datoteke (ffmpeg, deno, node, yt-dlp, 7z in katero koli drugo obstoječo binarno datoteko);
- **Izolirana izvedba**: razširitve se izvajajo v izoliranih ESM peskovnikih z natančnimi dovoljenji;

#### Privzeti upravitelj datotek

SFM lahko zdaj nastavite kot privzeti upravitelj datotek v sistemu Windows (`Nastavitve > Eksperimentalno`). Ko je ta nastavitev omogočena, bo večina sistemskih dejanj z datotekami preusmerjena v SFM:

- Ikona aplikacije Raziskovalec;
- Bližnjica `Ctrl+E`;
- Pokaži datoteko v mapi;
- Pokaži prenose (ko prenesete datoteko v brskalniku);
- Terminalski ukazi: "start {pot}", "code {pot}" itd.
- In več;

Izvorni sistemski pogledi, kot so »Koš«, »Nadzorna plošča« in podobni globoko integrirani programi, so preusmerjeni nazaj v izvorni Raziskovalec.

#### Deljenje v lokalnem omrežju

Delite in pretakajte datoteke ter imenike prek lokalnega omrežja neposredno iz aplikacije.

Do deljenja v lokalnem omrežju dostopate prek gumba v orodni vrstici navigatorja ali prek kontekstnega menija na kateri koli datoteki ali imeniku. Ko je deljenje aktivno, se prikažeta QR koda in URL naslovi za deljenje. Na voljo sta dva načina:

- **Pretakanje**: pretakajte datoteke in imenike na katero koli napravo v omrežju prek spletnega brskalnika;
- **FTP**: delite datoteke prek FTP za neposreden dostop iz drugih aplikacij. Datoteke lahko prenašate in nalagajte z in na računalnik iz druge naprave;

#### Meni za hitri dostop

Gumb »Nadzorna plošča« v stranski vrstici zdaj deluje kot meni za hitri dostop. Ko se z miško pomaknete nanj, se odpre plošča s priljubljenimi in označenimi elementi.

Vsi elementi na plošči so dejanski vnosi imenika – elemente lahko vlečete in spuščate noter in ven, odprete kontekstne menije z desnim klikom in izvajate vse standardne operacije z datotekami.

Lahko se onemogoči v `Nastavitve > Videz uporabniškega vmesnika > Odpri ploščo za hitri dostop ob lebdenju`.

#### Zip arhivi

Stiskajte in razširjajte zip arhive neposredno iz menija dejanj brskalnika datotek:

- **Razširi**: razširite datoteko `.zip` v trenutni imenik ali v poimenovano mapo;
- **Stisni**: stisnite izbrane datoteke in imenike v arhiv `.zip`;

#### Zaznavanje WSL pogonov

V sistemu Windows aplikacija zdaj samodejno zazna nameščene WSL distribucije in prikaže njihove pogone v navigatorju, kar vam omogoča izvorno brskanje po datotečnih sistemih WSL.

#### Urejanje oznak

Zdaj lahko urejate imena in barve oznak. Odprite izbirnik oznak na kateri koli datoteki ali imeniku, da preimenujete oznake, spremenite njihovo barvo ali jih izbrišete.

#### Posodobitve v aplikaciji

Zdaj lahko posodobitve prenesete in namestite neposredno iz obvestila o posodobitvi, ne da bi zapustili aplikacijo.

#### Kopiraj pot

Dodana možnost »Kopiraj pot« v kontekstni meni datotek in imenikov.

#### Zapri podvojene zavihke

Dodana možnost zapiranja podvojenih zavihkov iz vrstice zavihkov, ki odstrani vse zavihke, ki kažejo na isti imenik.

#### Kontekstni meniji domače strani in nadzorne plošče

Elementi na domači strani in nadzorni plošči imajo zdaj polne kontekstne menije, ki se ujemajo s funkcionalnostjo, ki je na voljo v navigatorju.

### Nove nastavitve

- **Prikaži medijsko pasico domače strani**: prikažite ali skrijte medijsko pasico domače strani (`Nastavitve > Videz uporabniškega vmesnika > Medijska pasica domače strani`);
- **Zakasnitev namigov**: nastavite zakasnitev pred prikazom namigov (`Nastavitve > Videz uporabniškega vmesnika > Namigi`);
- **Relativni čas**: prikažite nedavne časovne žige v relativnem formatu, npr. »pred 5 min« (`Nastavitve > Splošno > Datum / čas`);
- **Format datuma in časa**: nastavite format meseca, regionalni format, 12-urno uro, sekunde in milisekunde (`Nastavitve > Splošno > Datum / čas`);
- **Zameglitev ozadja dialoga**: nastavite intenzivnost zameglitve za ozadja dialogov (`Nastavitve > Videz uporabniškega vmesnika > Nastavitve sloga`);
- **Filtri svetlosti in kontrasta**: prilagodite filtre svetlosti in kontrasta za uporabniški vmesnik aplikacije (`Nastavitve > Videz uporabniškega vmesnika > Nastavitve sloga`);
- **Svetlost prekrivnega medija**: prilagodite svetlost prekrivnega medija vizualnih učinkov (`Nastavitve > Videz uporabniškega vmesnika > Vizualni učinki`);
- **Način mešanja vizualnih učinkov**: prilagodite način mešanja za vizualne učinke, ki vam omogoča izbiro, kako se ozadje meša z uporabniškim vmesnikom aplikacije (`Nastavitve > Videz uporabniškega vmesnika > Vizualni učinki`);
- **Zaustavi video v ozadju**: zaustavite pasico domače strani in video v ozadju, ko je aplikacija nedejavna ali pomanjšana (`Nastavitve > Videz uporabniškega vmesnika > Vizualni učinki`);
- **Privzeti upravitelj datotek**: nastavite Sigma File Manager kot privzeti raziskovalec datotek v sistemu Windows (`Nastavitve > Eksperimentalno`);
- **Zagon ob prijavi v sistem**: samodejno zaženite aplikacijo ob prijavi v sistem (`Nastavitve > Splošno > Vedenje ob zagonu`);

### Nove bližnjice

- **Kopiraj pot trenutnega imenika** (`Ctrl+Shift+C`): kopirajte pot trenutnega imenika v odložišče;
- **Osveži trenutni imenik** (`F5`): osvežite seznam datotek navigatorja;
- **Povečaj / pomanjšaj** (`Ctrl+=` / `Ctrl+-`): povečajte ali zmanjšajte povečavo uporabniškega vmesnika;
- **Celozaslonski način** (`F11`): preklopite celozaslonski način;

### Novi jeziki

- **hindijščina**;
- **urdujščina**;

### Izboljšave uporabniške izkušnje

#### Izboljšave hitrega predogleda

- **Navigacija po medijih**: pomikajte se med datotekami v trenutnem imeniku, ne da bi zaprli hitri predogled;
- **Predogled besedilnih datotek**: izboljšan predogled besedilnih datotek z ustreznim zaznavanjem kodiranja, urejanjem v vrstici in upodobitvijo razčlenjenega markdown-a;

#### Izboljšave hitrega iskanja

- **Vse lastnosti**: iščite po kateri koli lastnosti datoteke – ime, velikost, število elementov, spremenjeno, ustvarjeno, dostopano, pot ali vrsta MIME (npr. `modified: today`, `mime: image`);
- **Obsegi velikosti**: filtrirajte po velikosti s primerjavami in obsegi (npr. `size: >=2mb`, `size: 1mb..10mb`);

#### Operacije z datotekami

- **Varnost pri reševanju konfliktov**: izboljšana varnost datotek znotraj modalnega okna za reševanje konfliktov, da se prepreči nenamerna izguba podatkov;
- **Enkratno lepljenje**: kopirane elemente je mogoče prilepiti le enkrat, kar preprečuje nenamerno podvojeno lepljenje;
- **Kopiranje besedila**: omogočeno kopiranje besedila uporabniškega vmesnika s `Ctrl+C`, ko ni izbranih datotek;

#### Vizualni učinki

- **Upravitelj ozadja**: v nastavitve dodan upravitelj ozadja za centralizirano prilagajanje ozadja;
- **Ponastavitev učinkov ozadja**: dodana tipka za ponastavitev nastavitev učinkov ozadja;

#### Ostalo

- **Zmanjšanje velikosti aplikacije**: zmanjšana velikost paketa aplikacije z izključitvijo vgrajenih ozadij visoke ločljivosti in uporabo stisnjenih predogledov v urejevalniku medijske pasice;
- **Globalno iskanje**: v praznem stanju prikazan gumb »prikaži nastavitve« in povečana privzeta globina iskanja;
- **Bližnjice Windows**: datoteke `.lnk` zdaj odprejo svoj cilj v navigatorju namesto zunanjega zagona;
- **Nadzorna plošča**: izboljšana postavitev razdelka z oznakami;
- **Kontekstni meni naslovne vrstice**: dodan kontekstni meni elementom naslovne vrstice;
- **Kontekstni meni navigatorja**: prikaz kontekstnega menija ob kliku na prazno območje v navigatorju;
- **Odpri v novem zavihku**: odprite imenike v novem zavihku s srednjim klikom miške;
- **Pomikanje zavihkov**: novo dodani zavihki se samodejno pomaknejo v pogled;
- **Fokus menija**: meniji ne vračajo več fokusa na sprožilni gumb, ko so zaprti s klikom zunaj;
- **Zapri iskanje**: zaprite globalno iskanje s tipko `Escape`;
- **Hitrejši zagon**: rahlo izboljšana hitrost zagona aplikacije s prednalaganjem nastavitev v Rust;
- **Uporabniški imeniki**: dodana možnost dodajanja in odstranjevanja uporabniških imenikov na domači strani;
- **Omejitve seznamov**: zmanjšane omejitve za vnose pogostih in zgodovinskih seznamov za izboljšanje zmogljivosti;

### Izboljšave uporabniškega vmesnika

- **Ikone orodne vrstice**: poenotene barve ikon orodne vrstice po celotni aplikaciji;
- **Animacije kartic**: dodani učinki postopnega pojavljanja kartic;
- **Svetla tema**: izboljšane barve in kontrast svetle teme;
- **Stabilnost ob zagonu**: izboljšana vizualna stabilnost ob zagonu aplikacije za zmanjšanje utripanja;
- **Obvestila**: izboljšana zasnova obvestil za boljšo doslednost;
- **Samodejno pomikanje zavihkov**: samodejno pomikanje izbranega zavihka v pogled ob odpiranju strani navigatorja;
- **Oznake korenskih poti**: normalizirane oznake korenskih poti po zavihkih in informacijski plošči;
- **Prevodi**: izboljšani prevodi po celotni aplikaciji;

### Popravki napak

- Popravljeno zamrznitev uporabniškega vmesnika pri kopiranju ali premikanju številnih elementov; dodan napredek operacij z datotekami v statusni center;
- Popravljeno zamrznitev uporabniškega vmesnika pri brisanju številnih elementov; dodan napredek brisanja v statusni center;
- Popravljen kontekstni meni v mrežni postavitvi, ki se ni odprl za trenutni imenik, ko je imel drug element že odprt meni;
- Popravljena informacijska plošča, ki ni prikazovala vseh informacij za trenutni imenik;
- Popravljene bližnjice aplikacije, ki so se registrirale na oknu hitrega predogleda namesto le na glavnem oknu;
- Popravljeno, da datoteke, povlečene iz spletnih brskalnikov, niso bile obdelane;
- Popravljeno, da imena datotek iz zunanjih URL spustov niso ohranila veljavnih segmentov;
- Popravljeno, da je bila domača pasica vlečljiva;
- Popravljen predpomnilnik sistemskih ikon, ki ni bil vezan na pot datoteke, kar je povzročalo nepravilne ikone;
- Popravljeni nedostopni korenski vnosi Windows, ki so se prikazovali v navigatorju;
- Popravljene bližnjice po meri, ki niso bile prepoznane na nekaterih razporeditvah tipkovnic;
- Popravljene SSHFS povezave v sistemu Linux;
- Popravljena naslovna vrstica, ki je ustvarjala podvojene vnose zgodovine ob kliku na drobtine;
- Popravljeni rezultati globalnega iskanja, ki se niso odzivali na navigacijo s tipkovnico;
- Popravljeni rezultati globalnega iskanja, ki se niso odpirali ob kliku;
- Popravljen status globalnega iskanja, ki se ni sinhroniziral po inkrementalnem indeksiranju;
- Popravljen izhodilni povleci-in-spusti, ki ni deloval v nekaterih aplikacijah;
- Popravljena nedosledna zasnova značk bližnjic po celotni aplikaciji;
- Popravljena vidnost stolpcev navigatorja v ozkih podoknih;

---

## [2.0.0-beta.2] - February 2026

**Povzetek:** Globalne bližnjice, nove nastavitve, nove funkcije, izboljšano filtriranje datotek, izboljšana naslovna vrstica, izboljšave domače pasice in popravki napak.

### Globalne bližnjice

Zdaj lahko uporabljate bližnjice na tipkovnici za interakcijo z aplikacijo, tudi ko ta ni v fokusu.

Dodane bližnjice:

- `Win+Shift+E` za prikaz in fokusiranje okna aplikacije;

### Nove nastavitve

Dodana nastavitev za izbiro, kaj se zgodi, ko zaprete zadnji zavihek.

![Nastavitev zapri zadnji zavihek](./public/changelog/assets/beta-2/setting-close-last-tab.png)

### Nove funkcije

Dodane nove funkcije v zgodnjem predogledu:

- Omrežne lokacije: omogoča povezavo omrežne lokacije (SSHFS (SSH) / NFS / SMB / CIFS);
- [Linux] Pripenjanje pogonov: omogoča odpenjanje lokacij;

### Filter datotek

Filter datotek je bil izboljšan:
- Ko spremenite imenik, se zdaj samodejno počisti in zapre;
- Funkcija »filtriraj med tipkanjem« se aktivira v izbranem podoknu, ne v prvem;

### Naslovna vrstica

- Izboljšana zasnova in logika samodokončanja;
- Ločila poti so zdaj spustni meniji, ki omogočajo hitro navigacijo do katerega koli nadrejenega imenika;

![Meniji ločil](./public/changelog/assets/beta-2/divider-menus.png)

### Domača pasica / Učinki ozadja

- Izboljšana zasnova urejevalnika medijske pasice:
  - Meni možnosti medijske pasice se zdaj odpre navzdol, da ne zakriva pogleda;
  - Zdaj lahko kliknete zunaj, da zaprete urejevalnik položaja ozadja;
  - Vnos URL premaknjen nad ozadja po meri;
- Slike/videi po meri se lahko uporabljajo v vizualnih učinkih ozadja;
- Odstranjene nekatere privzete slike medijske pasice;
- Dodana nova slika pasice »Exile by Aleksey Hoffman«;

### Izboljšave uporabniške izkušnje

- Aplikacija ob zagonu obnovi prejšnji položaj okna;
- Trenutni zavihek je zdaj mogoče zapreti z bližnjico `Ctrl+W` ali srednjim klikom miške;
- Povečana velikost ikon datotek v pogledu mrežne postavitve;

### Popravki napak

- Popravljeno premikanje datotek med zavihki, ki jih je včasih premaknilo na napačno lokacijo;
- Popravljen navigator, ki je včasih prikazoval napačne sistemske ikone za imenike;
- Popravljeno ustvarjanje večkratnih primerkov aplikacije in sistemske vrstice;
- Popravljen meni razširitev lupine, ki je občasno ponovno pridobival podatke, kar je prisililo seznam, da se je ves čas pomaknil na vrh;

## [2.0.0-beta.1] - February 2026

**Povzetek:** Večje izboljšave uporabnosti in zasnove, vključno z navigacijo s tipkovnico, novimi bližnjicami, odpiranjem v terminalu, samodejnim osveževanjem imenika, povleci in spusti ter izboljšanim iskanjem in pogledi seznamov.

### Navigacija s tipkovnico

Navigirajte po datotekah s tipkovnico s polno podporo za mrežno in seznamsko postavitev ter razdeljeni pogled.

- Puščične tipke za prostorsko navigacijo v mrežnem pogledu in zaporedno navigacijo v seznamskem pogledu;
- Enter za odpiranje izbranega imenika ali datoteke, Backspace za navigacijo nazaj;
- Ctrl+Levo / Ctrl+Desno za preklop fokusa med podokni razdeljenega pogleda;
- Ctrl+T za odpiranje trenutnega imenika v novem zavihku;
- Vse navigacijske bližnjice so prilagodljive v Nastavitve > Bližnjice;

### Samodejno osveževanje imenika

Pogled navigatorja se samodejno osveži, ko so datoteke ustvarjene, izbrisane, preimenovane ali spremenjene v trenutnem imeniku.

- Velikosti datotek se samodejno posodobijo, ko jih spremenijo zunanji programi;
- Učinkovito opazovanje datotečnega sistema z odlogom za preprečevanje prekomernih osvežitev;
- Pametne posodobitve na podlagi razlik spremenijo le prizadete elemente, pri čemer ohranijo položaj pomika in izbiro;

### Povleci in spusti

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/beta-1/drag-and-drop.mp4"></video>

Zdaj lahko vlečete datoteke in mape za enostavno kopiranje/premikanje. Vlecite med podokni, iz ali v sezname rezultatov iskanja, iz ali v zunanje aplikacije.

### Konflikti pri kopiranju

Dodano modalno okno za enostavno reševanje konfliktov pri kopiranju/premikanju.

### Samodejna posodobitev

Dodano samodejno preverjanje posodobitev (mogoče upravljati v nastavitvah).

### Urejevalnik medijske pasice domače strani

Dodan urejevalnik za prilagajanje pasice domače strani. Zdaj lahko naložite slike in videe po meri (podprti so tako lokalni kot oddaljeni URL-ji).

### Izboljšave seznamskega pogleda

- Izboljšana zasnova in odpravljene manjše nevšečnosti;
- Dodana prilagoditev vidnosti stolpcev: izberite, katere stolpce prikazati;
- Dodano razvrščanje po stolpcih: kliknite glave stolpcev za razvrščanje vnosov;
- Privzeta postavitev navigatorja spremenjena na seznamski pogled;

### Izboljšave globalnega iskanja

- Posodobljena postavitev in zasnova s podporo za povleci in spusti;
- Iskanje je zdaj na voljo, medtem ko se pogoni še indeksirajo;

### Odpri v terminalu

Odprite imenike v želenem terminalu neposredno iz kontekstnega menija.

- Samodejna zaznava nameščenih terminalov v sistemih Windows, macOS in Linux;
- Windows Terminal prikaže vse konfigurirane profile lupin z ikonami izvršljivih datotek;
- Privzeti terminal v sistemu Linux samodejno zaznan in prikazan prvi;
- Vključuje navadne in skrbniške/dvignjene načine;
- Privzeta bližnjica: Alt+T;

### Lokalizacija

- Dodan slovenski jezik (zahvala: @anderlli0053);

### Izboljšave uporabniškega vmesnika in uporabniške izkušnje

- Dodan izbirnik pisav: izberite pisavo uporabniškega vmesnika iz nameščenih sistemskih pisav;
- Dodan meni »Ustvari novo« za hitro ustvarjanje datotek ali imenikov;
- Prikaz pogleda praznega stanja pri navigaciji v prazne imenike;
- Vrstica stanja prikazuje skupno število elementov s številom skritih, ko je seznam filtriran;
- Novo ustvarjeni, kopirani in premaknjeni elementi se samodejno pomaknejo v pogled;
- Orodna vrstica odložišča prikazana enkrat pod podokni namesto v vsakem podoknu;
- Poenostavljena zasnova modalnega okna za preimenovanje;
- Odzivne ikone orodne vrstice, ki se strnejo v spustni meni pri majhnih velikostih okna;
- Odstranjen prazen zavihek »Navigacija« iz nastavitev;
- Preimenovanje imenika zdaj posodobi njegovo pot po vseh zavihkih, delovnih prostorih, priljubljenih, oznakah, zgodovini in pogostih elementih;
- Brisanje datoteke ali imenika jo zdaj odstrani iz vseh shranjenih seznamov in prizadete zavihke preusmeri na domačo stran;
- Neobstoječe poti v priljubljenih, oznakah, zgodovini in pogostih elementih se zdaj samodejno počistijo ob zagonu;

### Popravki napak

- Popravljen status indeksiranja globalnega iskanja, ki se ni posodabljal v realnem času;
- Popravljeno podokno razdeljenega pogleda, ki se ni posodobilo, ko je bil njegov imenik izbrisan ali preimenovan iz drugega podokna;
- Popravljeni zavihki, ki so se nalagali z napako, ko njihova shranjena pot ni več obstajala;
- Popravljene sistemske ikone, ki so prikazovale enako ikono za vse datoteke iste vrste namesto edinstvenih ikon za posamezno datoteko;
- Popravljene bližnjice na tipkovnici, ki niso delovale v drugem podoknu razdeljenega pogleda;
- Popravljene bližnjice na tipkovnici, ki so prenehale delovati po navigaciji strani;
- Popravljen uhajanje pomnilnika s poslušalci tipk filtra, ki niso bili počiščeni ob odstranitvi;
- Linux: dodana podpora za pridobivanje privzete aplikacije v meniju »odpri z«;

---

## [2.0.0-alpha.6] - January 2026

**Povzetek:** Okno »Kaj je novega«, hitri predogled, izboljšave kontekstnega menija in nove nastavitve.

### Okno »Kaj je novega«

Okno z dnevnikom sprememb, ki prikazuje nove funkcije in izboljšave za vsako izdajo.

- Samodejno se prikaže po posodobitvah (mogoče onemogočiti);
- Brskajte po vseh izdajah;
- Oglejte si podrobne opise in posnetke zaslona za vsako funkcijo;

### Hitri predogled

Predoglejte datoteke brez polnega odpiranja z lahkim oknom za predogled.

- Pritisnite `Space` ali možnost »Hitri predogled« v kontekstnem meniju za hiter ogled datotek;
- Takoj zaprite s `Space` ali `Escape`.
- Podpira slike, videe, zvok, besedilne datoteke, PDF-je in več;

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/alpha-6/quick-view.mp4"></video>

### Izračun velikosti imenika

- Velikost imenikov se zdaj samodejno izračuna;
- Skupno velikost vseh imenikov, vključno z vsemi podimeniki in datotekami, lahko vidite takoj, ko odprete kateri koli imenik;

![Odpri z](./public/changelog/assets/alpha-6/size.png)

### Nove možnosti kontekstnega menija

#### Odpri z

- Izberite, s katero aplikacijo odpreti datoteko;
- Nastavite prednastavitve po meri za odpiranje datotek v aplikacijah z zastavicami;
- Oglejte si vse združljive aplikacije za katero koli vrsto datoteke;
- Nastavite privzete aplikacije za določene vrste datotek;

![Odpri z](./public/changelog/assets/alpha-6/open-with.png)

#### Razširitve lupine

- Dostopajte do elementov kontekstnega menija lupine Windows;
- Dostopajte do razširitev lupine tretjih oseb (7-Zip, Git itd.);

![Razširitve lupine](./public/changelog/assets/alpha-6/shell-extensions.png)

### Nove nastavitve

#### Zaznavanje pogonov

- Fokusira aplikacijo, ko so priključeni odstranljivi pogoni (mogoče onemogočiti);
- Nadzorujte vedenje samodejnega odpiranja Windows Explorerja za odstranljive pogone;

#### Filtriranje med tipkanjem

Začnite tipkati kjer koli v navigatorju za takojšnje filtriranje elementov v trenutnem imeniku;

#### Bližnjica za iskanje nastavitev

Nova bližnjica na tipkovnici za hiter dostop do iskanja nastavitev;

#### Podatki uporabniške statistike

- Dodan razdelek statistike v nastavitvah;
- Na strani nadzorne plošče si lahko ogledate, navigirate in počistite zgodovino, priljubljene in pogosto uporabljene elemente;

### Izboljšave iskanja

Izboljšano globalno iskanje s hibridnim indeksiranim + neposrednim iskalnim sistemom za bolj zanesljive in ažurne rezultate.

- Iskanja zdaj dosledno trajajo manj kot 1 sekundo (~1 TB polno napolnjen pogon), ne glede na to, kje so datoteke na vaših pogonih;
- Ko iščete po »prednostnih poteh« (tistih, ki jih pogosto odpirate), dobite rezultate takoj in najde datoteke, tudi če so bile pravkar ustvarjene in še niso bile indeksirane.

#### Prednostne poti vključujejo:
- Uporabniški imeniki: Prenosi, Dokumenti, Namizje, Slike, Videi, Glasba;
- Priljubljene;
- Nedavno odprte;
- Pogosto uporabljene;
- Označene;

---

## [2.0.0-alpha.5] - January 2026

**Povzetek:** Operacije z datotekami, globalno iskanje in prilagajanje bližnjic.

### Globalno iskanje

Zmogljivo iskanje po celotnem disku, ki indeksira in išče datoteke po vseh vaših pogonih. Vključuje mehko ujemanje za iskanje datotek tudi s tipkarskimi napakami, samodejno občasno ponovno indeksiranje, prednostno indeksiranje pogosto uporabljenih imenikov in opcijsko vzporedno skeniranje za hitrejše indeksiranje.

![Globalno iskanje](./public/changelog/assets/alpha-5/search.png)

### Operacije z datotekami

Polna podpora za operacije z datotekami s funkcijami kopiranja, premikanja in brisanja, vključno s sledenjem napredka. Vključuje tudi preimenovanje datotek in map na mestu.

### Urejevalnik bližnjic

Prilagodite vse bližnjice na tipkovnici v aplikaciji. Oglejte si trenutne vezave, zaznajte konflikte in ponastavite na privzete vrednosti.

### Izboljšave navigatorja

Dodana možnost prikaza izvornih sistemskih ikon za datoteke in imenike namesto minimalističnih glifov. Navigacijski zavihki nastavitev se zdaj držijo strani med pomikanjem.

---

## [2.0.0-alpha.4] - January 2026

**Povzetek:** Domača stran, vizualni učinki in možnosti prilagajanja uporabnika.

### Domača stran

Lepa domača stran z animirano medijsko pasico, seznamom pogonov in hitrim dostopom do pogostih uporabniških imenikov, kot so Dokumenti, Prenosi, Slike in več.

### Vizualni učinki

Prilagodljiv razdelek vizualnih učinkov v nastavitvah, ki doda zameglitev, prosojnost in šumne učinke ozadju aplikacije. Podpira različne nastavitve za vsako stran.

### Urejevalnik uporabniških imenikov

Prilagodite kartice uporabniških imenikov z naslovi, ikonami in potmi po meri. Personalizirajte videz imenikov za hitri dostop na domači strani.

### Urejevalnik položaja pasice

Natančno nastavite položaj ozadij pasice domače strani. Prilagodite povečavo, vodoravno in navpično pozicioniranje za popoln videz.

### Izboljšave nastavitev

- Iskanje nastavitev zdaj deluje v katerem koli jeziku, ne le v trenutnem;
- Aplikacija bo ob ponovnem nalaganju obnovila nazadnje obiskan zavihek nastavitev namesto odpiranja prvega vsakič;

---

## [2.0.0-alpha.3] - December 2025

**Povzetek:** Pogled navigatorja z zavihki, delovnimi prostori in novim sistemom zasnove.

### Pogled navigatorja

Osnovna izkušnja brskanja po datotekah s sodobnim sistemom zavihkov, ki podpira delovne prostore, novo zasnovo orodne vrstice okna z integriranimi kontrolami in navigacijo z dvojnim podoknom za učinkovito upravljanje datotek.

### Video sličice

Dodane predogledne sličice za video datoteke v navigatorju.

### Migracija sistema zasnove

Aplikacija preseljena iz Vuetify na Sigma-UI za bolj prostorno, sodobno zasnovo z izboljšano kakovostjo kode.

---

## [2.0.0-alpha.1] - January 2024

**Povzetek:** Popolna ponovna pisava z uporabo sodobnih tehnologij.

### Migracija na Tauri

Sigma File Manager v2 je bil na novo zgrajen od temeljev z uporabo Vue 3 Composition API, TypeScript in Tauri v2. Velikost namestitve aplikacije zmanjšana s 153 MB na le 4 MB v sistemu Windows. Velikost nameščene aplikacije zmanjšana s 419 MB na 12 MB.

### Spremenljiva podokna

Dodana funkcija spremenljivih podoken, ki vam omogoča razdelitev pogleda navigatorja na pol in delo z dvema imenikoma drug ob drugem.

### Začetne funkcije

Osnovna navigacija po datotekah s seznamom imenikov, upravljanje oken z gumbi za pomanjšanje, povečanje in zapiranje ter začetna struktura strani z nastavitvami.
