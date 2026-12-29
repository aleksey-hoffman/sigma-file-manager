# Änderungsprotokoll

## [2.4.0] - December 2026

**Zusammenfassung:** Übertragungen, die sich pausieren und nach einer Unterbrechung fortsetzen lassen, Papierkorb und Dateiablage in der App, 7z-, RAR- und tar-Archive, die sich wie Ordner öffnen, Umbenennen vieler Elemente, Verlauf zum Rückgängigmachen, Suchfilter, Mediendetails, RAW-Fotos, Bildzoom in der Schnellansicht, eine Anzeige, was eine Datei blockiert, deutlich schnellerer Start und schnellere Suchindizierung sowie ein experimenteller Ersatz für die Öffnen- und Speichern-Dialoge unter Windows.

- [Neue Funktionen](#neue-funktionen)
  - [Übertragungen pausieren, einreihen und fortsetzen](#übertragungen-pausieren-einreihen-und-fortsetzen)
  - [Papierkorb](#papierkorb)
  - [Dateiablage](#dateiablage)
  - [Archive](#archive)
  - [Viele Elemente umbenennen](#viele-elemente-umbenennen)
  - [Verlauf zum Rückgängigmachen und Wiederholen](#verlauf-zum-rückgängigmachen-und-wiederholen)
  - [Suchfilter](#suchfilter)
  - [Mediendetails](#mediendetails)
  - [RAW-Fotos und mehr Miniaturen](#raw-fotos-und-mehr-miniaturen)
  - [Bildzoom in der Schnellansicht](#bildzoom-in-der-schnellansicht)
  - [Blockierte Dateien entsperren](#blockierte-dateien-entsperren)
  - [Angeheftete Elemente](#angeheftete-elemente)
  - [Öffnen- und Speichern-Dialoge](#öffnen--und-speichern-dialoge)
- [Neue Einstellungen](#neue-einstellungen)
- [Neue Tastenkürzel](#neue-tastenkürzel)
- [Neue Sprachen](#neue-sprachen)
- [Leistung](#leistung)
- [UX-Verbesserungen](#ux-verbesserungen)
  - [Dateivorgänge](#dateivorgänge)
  - [Globale Suche](#globale-suche)
  - [Ordneroptionen und geteilte Ansicht](#ordneroptionen-und-geteilte-ansicht)
  - [Laufwerke und Netzwerkorte](#laufwerke-und-netzwerkorte)
  - [Windows-Integration](#windows-integration)
  - [macOS](#macos)
  - [Erweiterungen](#erweiterungen)
  - [Barrierefreiheit und Sprachen von rechts nach links](#barrierefreiheit-und-sprachen-von-rechts-nach-links)
- [UI-Verbesserungen](#ui-verbesserungen)
- [Sicherheit](#sicherheit)
- [Fehlerbehebungen](#fehlerbehebungen)

### Neue Funktionen

#### Übertragungen pausieren, einreihen und fortsetzen

Steuern Sie laufende Kopier- und Verschiebevorgänge im Statuscenter.

- **Pausieren und fortsetzen**: einzelne oder alle Übertragungen anhalten und bei Bedarf fortsetzen;
- **Warteschlange**: große Übertragungen auf demselben Laufwerk laufen nacheinander, statt sich gegenseitig auszubremsen; ändern Sie die Reihenfolge oder starten Sie eine sofort;
- **Tempolimit**: begrenzt die Geschwindigkeit aller Übertragungen zusammen, auch während sie laufen;
- **Nach einer Unterbrechung fortsetzen**: wenn die App oder der Computer mitten in einer Übertragung stoppt oder ein Laufwerk getrennt wird, machen Sie an derselben Stelle weiter oder verwerfen die unfertigen Dateien und behalten die fertigen;
- **Fortschritt nach Größe**: Übertragungen zeigen die kopierte Datenmenge, die Geschwindigkeit und die Restzeit, sodass eine einzelne große Datei nicht mehr wie eingefroren wirkt;
- **Sicher beenden**: beim Beenden über den Infobereich der Taskleiste während einer Übertragung fragt die App, ob sie sofort oder erst danach beendet werden soll;

![transfers](./public/changelog/assets/2.4.0/transfers.webp)

#### Papierkorb

Öffnen Sie den Papierkorb über die Seitenleiste oder mit `Alt+6` als normalen Tab im Navigator.

- **Wiederherstellen**: Elemente an ihren ursprünglichen Ort zurücklegen oder an einen anderen kopieren und verschieben;
- **Aufräumen**: ausgewählte Elemente endgültig löschen oder mit `Papierkorb leeren` alles entfernen;
- **Details**: sehen, wo und wann jedes Element gelöscht wurde;
- **Immer aktuell**: die Liste und das Symbol in der Seitenleiste berücksichtigen Änderungen aus anderen Apps;

Unter macOS ist für die Anzeige des Papierkorbs der Festplattenvollzugriff erforderlich.

![recycle-bin](./public/changelog/assets/2.4.0/recycle-bin.webp)

#### Dateiablage

Sammeln Sie Dateien und Ordner von verschiedenen Orten auf der Ablage in der Seitenleiste und kopieren oder verschieben Sie sie dann gemeinsam.

- **Hinzufügen**: Elemente aus dem Navigator oder aus anderen Apps auf die Ablage ziehen, `Ctrl+D` drücken oder im Kontextmenü `Zur Ablage hinzufügen` wählen;
- **Verwenden**: Elemente einzeln oder zusammen herausziehen, in den geöffneten Ordner kopieren oder verschieben, teilen oder löschen;
- **Geöffnet lassen**: heften Sie die Ablage an, damit sie beim Arbeiten offen bleibt; `Alt+7` öffnet und schließt sie;

Die Elemente bleiben auch nach einem Neustart auf der Ablage.

![shelf](./public/changelog/assets/2.4.0/shelf.webp)

#### Archive

- **Mehr Formate**: 7z-, RAR- und tar-Archive entpacken, auch mit gz, bz2, xz und zst; neben zip auch 7z und tar.gz erstellen. Manche RAR-Archive, etwa verschlüsselte, benötigen 7-Zip oder WinRAR auf dem Computer;
- **Wie Ordner öffnen**: per Doppelklick in ein Archiv hineinsehen, Dateien öffnen und Elemente herauskopieren oder herausziehen, ohne alles zu entpacken. Der Inhalt eines Archivs lässt sich nicht ändern;

Damit Archive stattdessen im Standardprogramm geöffnet werden, schalten Sie `Einstellungen > Allgemein > Dateiansicht > Archive wie Ordner öffnen` aus.

![open-archive](./public/changelog/assets/2.4.0/open-archive.webp)

#### Viele Elemente umbenennen

Wählen Sie mehrere Elemente aus und drücken Sie `F2`, um sie alle auf einmal umzubenennen.

- **Regeln**: kombinieren Sie Suchen und Ersetzen (auch mit regulären Ausdrücken), Namensmuster mit Zähler, Datum oder übergeordnetem Ordner, Einfügen und Entfernen von Text sowie Groß- und Kleinschreibung;
- **Live-Vorschau**: alle neuen Namen sind vorab zu sehen, Konflikte und ungültige Namen werden markiert;
- **Sicher**: vorhandene Dateien werden nie überschrieben, Elemente können ihre Namen tauschen, und das gesamte Umbenennen ist ein einziger Schritt beim Rückgängigmachen;

![bulk-rename](./public/changelog/assets/2.4.0/bulk-rename.webp)

#### Verlauf zum Rückgängigmachen und Wiederholen

Das Rückgängigmachen ist nicht mehr auf die Schaltfläche in der Benachrichtigung beschränkt.

- **Rückgängig**: mit `Ctrl+Z` gehen Sie durch die letzten 100 Dateivorgänge zurück: Kopieren, Erstellen, Umbenennen, Verschieben und Verschieben in den Papierkorb;
- **Wiederholen**: mit `Ctrl+Y` oder `Ctrl+Shift+Z` führen Sie sie erneut aus;
- **Geänderte Elemente bleiben erhalten**: Elemente, die sich inzwischen geändert haben, bleiben unberührt;

Der Verlauf bleibt bis zum Beenden der App erhalten. Ersetzte Elemente lassen sich nicht zurückholen.

#### Suchfilter

Grenzen Sie die Ergebnisse der globalen Suche und der Schnellsuche mit Filtern in der Suchanfrage ein.

- **Nach Art**: `kind:image`, `kind:video`, `kind:audio`, `kind:document`, `kind:archive`, `kind:code`, `kind:app`, `kind:font`, `kind:folder`;
- **Nach Erweiterung**: `ext:pdf`;
- **Ausschließen**: ein Minus davor lässt Elemente weg, zum Beispiel `-ext:tmp`;
- **Genauer Text**: Text in Anführungszeichen wird genau so gesucht, wie er eingegeben wurde;

Beim Tippen erscheinen Vorschläge. In der globalen Suche zeigt ein Filter ohne Namen die neuesten passenden Elemente.

![search-filters](./public/changelog/assets/2.4.0/search-filters.webp)

#### Mediendetails

Sehen Sie Details zu Bildern, Videos und Audiodateien, ohne sie zu öffnen.

- **Infobereich**: Abmessungen, Dauer, Aufnahmedatum, Kamera, Objektiv, Belichtung, Interpret, Album, Codecs, Bitrate und mehr;
- **Listenspalten**: fügen Sie die Spalten `Abmessungen`, `Dauer`, `Aufnahmedatum`, `Kamera`, `Interpret`, `Album` und `Bitrate` hinzu und sortieren Sie danach;
- **Gesamtdauer**: wählen Sie mehrere Lieder oder Videos aus, um ihre gesamte Dauer zu sehen;

![media-columns-menu](./public/changelog/assets/2.4.0/media-columns-menu.webp)

![media-columns-music](./public/changelog/assets/2.4.0/media-columns-music.webp)

#### RAW-Fotos und mehr Miniaturen

- **RAW-Fotos**: DNG, CR2, CR3, NEF, ARW, ORF, RAF, RW2 und weitere RAW-Formate haben jetzt Miniaturen und öffnen sich in der Schnellansicht; dafür wird die Vorschau verwendet, die die Kamera in der Datei speichert;
- **Windows-Miniaturen**: Dateien, die die App nicht selbst anzeigen kann, etwa HEIC, PSD, Dokumente und HEVC- oder FLV-Videos, zeigen dieselben Miniaturen wie der Datei-Explorer. Manche Formate benötigen einen Codec oder eine andere App;
- **Ohne Zuschnitt**: auf Wunsch zeigen Raster-Miniaturen und Infobereich das ganze Bild oder Video, statt es zuzuschneiden;

#### Bildzoom in der Schnellansicht

- **Zoom**: mit dem Mausrad oder mit `+` und `-`; ein Doppelklick wechselt zwischen eingepasster Größe und 100%, ebenso `0` und `1`;
- **Verschieben**: ziehen Sie ein vergrößertes Bild, um es zu bewegen;
- **Infoleiste**: eine neue Leiste zeigt Dateiname, Abmessungen, Größe und Position sowie Schaltflächen für Zoom und Vollbild;
- **Dateistreifen**: der Miniaturenstreifen ist kleiner und lässt sich mit `T` ausblenden;
- **TIFF**: TIFF-Bilder öffnen sich jetzt unter Windows und Linux;

![quick-view-zoom](./public/changelog/assets/2.4.0/quick-view-zoom.webp)

#### Blockierte Dateien entsperren

Finden Sie heraus, was das Umbenennen, Verschieben oder Löschen einer Datei oder eines Ordners verhindert.

- **Prozesse anzeigen**: `Entsperren` im Kontextmenü listet die Prozesse auf, die das Element verwenden;
- **Element freigeben**: beenden Sie einen Prozess oder schließen Sie unter Windows nur seine Handles;
- **Direkt aus der Fehlermeldung**: schlägt ein Vorgang fehl, weil ein Element verwendet wird, öffnet eine Schaltfläche in der Benachrichtigung dasselbe Fenster;

![unlock](./public/changelog/assets/2.4.0/unlock.webp)

#### Angeheftete Elemente

Halten Sie wichtige Dateien und Ordner mit `Oben anheften` im Kontextmenü oben in ihrem übergeordneten Ordner. Favoriten lassen sich in den Einstellungen automatisch anheften.

#### Öffnen- und Speichern-Dialoge

Experimentell. Unter Windows können Sie Sigma File Manager verwenden, wenn andere Apps eine Datei öffnen, eine Datei speichern oder einen Ordner auswählen lassen.

- **Tabs und Orte**: der Dialog zeigt die in der App geöffneten Ordner als Tabs, die zuletzt verwendeten Ordner der aufrufenden App, den Schnellzugriff und die Laufwerke;
- **Vorschau**: bei Bildern öffnet sich der Dialog als Raster, und ausgewählte Dateien zeigen eine Vorschau;
- **Namenskonflikte**: ist der Dateiname schon vergeben, weist der Dialog sofort darauf hin und bietet einen freien an;
- **Windows-Dialog**: Sie können jederzeit zum normalen Windows-Dialog wechseln;

Aktivieren Sie die Funktion unter `Einstellungen > Experimentell > Sigma File Manager für Öffnen- und Speichern-Dialoge verwenden`. Sie ist in den Versionen für Microsoft Store und ARM sowie in der portablen Version nicht verfügbar. Als Administrator ausgeführte Apps und 32-Bit-Apps behalten den Windows-Dialog.

![save-dialog](./public/changelog/assets/2.4.0/save-dialog.webp)

### Neue Einstellungen

- **Wenn das Fenster geschlossen wird**: die App im Infobereich der Taskleiste weiterlaufen lassen oder beenden;
  `Einstellungen > Allgemein > Wenn das Fenster geschlossen wird`
- **Wenn das Fenster geöffnet wird**: vorherige Tabs wiederherstellen oder mit einem Standard-Tab beginnen;
  `Einstellungen > Registerkarten > Wenn das Fenster geöffnet wird`
- **Kopieren und Verschieben**: festlegen, ob Übertragungen auf demselben Laufwerk nacheinander laufen, und ein Tempolimit setzen;
  `Einstellungen > Allgemein > Kopieren und Verschieben`
- **Animationen**: kurze oder lange Animationen wählen. Animationen sind jetzt standardmäßig ausgeschaltet;
  `Einstellungen > Darstellung > Animationen`
- **Favoriten oben anheften**: Favoriten in einem eigenen Abschnitt oben in ihrem übergeordneten Ordner anzeigen;
  `Einstellungen > Allgemein > Dateiansicht > Favoriten oben anheften`
- **Archive wie Ordner öffnen**: Archive im Navigator ansehen oder im Standardprogramm öffnen;
  `Einstellungen > Allgemein > Dateiansicht > Archive wie Ordner öffnen`
- **Einpassung der Raster-Miniaturen**: Miniaturen passend zur Karte zuschneiden oder das ganze Bild zeigen;
  `Einstellungen > Allgemein > Dateiansicht > Einpassung der Raster-Miniaturen`
- **Einpassung von Bildern und Videos**: dieselbe Auswahl für die Vorschau im Infobereich;
  `Einstellungen > Darstellung > Infobereich > Einpassung von Bildern und Videos`
- **Benutzerordner überwachen**: den Suchindex aktualisieren, wenn andere Apps Dateien in Ihren Benutzerordnern ändern;
  `Einstellungen > Suche > Globale Suche > Benutzerordner überwachen`
- **Updates automatisch herunterladen**: Updates werden jetzt standardmäßig im Hintergrund heruntergeladen, und die App meldet, wenn das Installationsprogramm bereit ist;
  `Einstellungen > Über > App-Updates > Updates automatisch herunterladen`
- **Übersprungene Shell-Erweiterungen**: unter Windows sehen, welche Kontextmenü-Erweiterungen anderer Apps übersprungen wurden, weil sie nicht mehr reagierten, und sie wieder verwenden;
  `Einstellungen > Allgemein > Übersprungene Shell-Erweiterungen`

### Neue Tastenkürzel

- **Letzten Dateivorgang rückgängig machen** (`Ctrl+Z`);
- **Zuletzt rückgängig gemachten Dateivorgang wiederholen** (`Ctrl+Y` / `Ctrl+Shift+Z`);
- **Papierkorb öffnen** (`Alt+6`);
- **Ablage öffnen / schließen** (`Alt+7`);
- **Ausgewählte Elemente zur Ablage hinzufügen** (`Ctrl+D`): erneut drücken, um sie von der Ablage zu nehmen;

### Neue Sprachen

- **Ungarisch** (`Magyar`): auf Grundlage der Übersetzung von @berrybeten-hash (`Einstellungen > Allgemein > Sprache`);

### Leistung

- **Start**: das Fenster erscheint früher, und Hintergrundaufgaben warten, bis die App bereit ist;
- **Suchindizierung**: der Index wird aktualisiert statt neu aufgebaut; vollständige Scans sind um ein Mehrfaches schneller und laufen mit niedrigerer Priorität;
- **Kopieren und Verschieben**: viele kleine Dateien werden zu mehreren gleichzeitig kopiert;
- **Papierkorb und Löschen**: große Auswahlen werden deutlich schneller verarbeitet;
- **Ordner durchsuchen**: Auswählen, Filtern und Gruppieren sind in großen Ordnern schneller. Danke an @Quantum-Quasar für die Ideen und Messungen;
- **Foto-Miniaturen**: Miniaturen von Kamerafotos erscheinen deutlich schneller;
- **Ordnergrößen**: berechnete Größen bleiben nach einem Neustart erhalten;

### UX-Verbesserungen

#### Dateivorgänge

- **Fehlgeschlagene Elemente**: wenn einzelne Elemente fehlschlagen, werden die übrigen trotzdem verarbeitet und alle fehlgeschlagenen mit dem Grund aufgelistet;
- **Als Administrator wiederholen**: verweigert Windows beim Kopieren oder Verschieben den Zugriff, lassen sich nur die betroffenen Elemente als Administrator wiederholen;
- **Freier Speicherplatz**: die App prüft vor dem Kopieren den freien Speicherplatz;
- **Energiesparmodus**: der Computer bleibt bei langen Übertragungen wach;
- **Endgültiges Löschen**: zeigt den Fortschritt pro Datei und lässt sich auch mitten in einem großen Ordner abbrechen;
- **Grenzen des Papierkorbs**: unter Windows werden Elemente, die nicht in den Papierkorb verschoben werden können, vor dem Löschen erkannt, und die App nennt den Grund;
- **Bestätigung**: vor dem Löschen angehefteter Elemente oder Favoriten wird jetzt nachgefragt;
- **Mehrere Dateien öffnen**: ausgewählte Dateien werden zusammen geöffnet, sodass Mediaplayer alle erhalten;

#### Globale Suche

- **Bessere Treffer**: Dateien werden über jeden Teil des Namens gefunden, auch bei chinesischen und japanischen Namen, und die ähnlichsten Namen stehen oben;
- **Aktuelle Ergebnisse**: Dateivorgänge in der App aktualisieren den Index sofort;
- **Tastatur**: wählen Sie ein Ergebnis mit den Pfeiltasten und öffnen Sie es mit `Enter`;
- **Netz- und WSL-Laufwerke**: sie werden nur durchsucht, wenn Sie sie auswählen;

#### Ordneroptionen und geteilte Ansicht

- **Ordneroptionen**: das Menü ist neu gestaltet und vollständig mit der Tastatur bedienbar;
- **Verknüpfte Bereiche**: verknüpfen oder trennen Sie die Bereiche mit der Schaltfläche auf der Trennlinie, für jeden Tab einzeln;
- **Befehlspalette**: neue Befehle für Layout, ausgeblendete Elemente, geteilte Ansicht, verknüpfte Bereiche und Seitenbereiche;

#### Laufwerke und Netzwerkorte

- **Netzwerkorte**: das Verbinden mit Netzwerkfreigaben ist jetzt zuverlässig und kein Alpha-Test mehr. SMB wird auf allen Systemen unterstützt, SSHFS und NFS unter Linux und macOS;
- **Servername**: geben Sie unter Windows einen Namen wie `\\server` in die Adressleiste ein, um die freigegebenen Ordner zu sehen;
- **Wieder verbundene Laufwerke**: ein Tab, der einen Ordner auf einem getrennten Laufwerk nicht öffnen konnte, lädt ihn, sobald das Laufwerk wieder da ist;
- **Auswerfen**: ein geöffneter Ordner verhindert unter Windows nicht mehr das Auswerfen eines Laufwerks;

#### Windows-Integration

- **OneDrive**: beim Öffnen eines Ordners werden seine Dateien nicht mehr heruntergeladen, und nur online verfügbare Dateien tragen ein Wolkensymbol;
- **Fotos-App**: wenn Sie ein Bild aus der App öffnen, können Fotos und ähnliche Betrachter zum nächsten Bild im Ordner wechseln;
- **Outlook**: Anhänge lassen sich aus dem klassischen Outlook ziehen oder einfügen;
- **Kontextmenü**: eine nicht mehr reagierende Erweiterung einer anderen App friert das Menü nicht mehr ein;

#### macOS

- **Papierkorb**: in den Papierkorb verschobene Dateien lassen sich jetzt durch Rückgängigmachen wiederherstellen;
- **Öffnen mit**: listet die installierten Apps auf, die die Datei öffnen können;
- **Volumes**: nicht eingebundene Volumes lassen sich aus der App einbinden;
- **Tastenkürzel**: die Beschriftungen zeigen die Symbole für Command, Option und Umschalttaste;
- **Updates**: die App findet und lädt die passende dmg-Datei;

#### Erweiterungen

- **Installationswarteschlange**: installieren Sie mehrere Erweiterungen auf einmal; wartende lassen sich abbrechen;
- **Downloadgrößen**: das Einrichtungsfenster zeigt die Größe jedes Programms, das eine Erweiterung benötigt;
- **Deinstallieren**: fragt nach einer Bestätigung;

#### Barrierefreiheit und Sprachen von rechts nach links

- **Screenreader**: in Dateiliste und Raster werden Namen, Position, Auswahl, Sortierung und Zustand der Elemente angesagt;
- **Tastaturfokus**: `Tab` hält in der Dateiliste nur noch bei einem Element statt bei jedem;
- **Layout von rechts nach links**: Menüs, Schieberegler, Bereiche und Bildlaufbereiche sind in Persisch, Hebräisch und Urdu jetzt richtig angeordnet;

### UI-Verbesserungen

- **Benachrichtigungen**: neue Gestaltung mit Symbolen, Schließen-Schaltflächen und kürzeren Pfaden;
- **Info-Seite**: App-Version, Updates, Änderungsprotokoll und Projektlinks stehen auf der neuen Seite `Über` in den Einstellungen; ein Klick auf die Version kopiert sie für Fehlerberichte;
- **Hintergründe**: Hintergründe blenden sanft ineinander über, und nicht herunterladbare werden nicht angeboten;
- **Benutzerverzeichnisse**: der Navigationsbereich zeigt Ihre Benutzerverzeichnisse oben im Baum;

### Sicherheit

- **Sicherheitskorrekturen**: Korrekturen für Erweiterungen und Archive (danke an @EnisAksu und @adityasunny06help-coder für das Melden der Probleme). Das Update wird allen empfohlen;

### Fehlerbehebungen

- **Ersetzen**: behoben, dass die ursprüngliche Datei verloren ging, wenn das Ersetzen fehlschlug;
- **Verschieben zwischen Laufwerken**: behoben, dass während des Verschiebens zu einem Ordner hinzugefügte Dateien mit ihm gelöscht wurden;
- **Geänderte Dateien**: behoben, dass Dateien ersetzt wurden, die sich nach der Wahl von `Ersetzen` geändert hatten;
- **Gleiche Namen**: ein seltener Fall ist behoben, in dem zwei Kopien oder zwei Archive, die im selben Moment denselben Namen erhielten, einander überschreiben konnten;
- **Favoriten und Tags**: behoben, dass sie beim Start mit getrenntem Laufwerk gelöscht wurden und Elementen nicht folgten, wenn das Verschieben nur teilweise gelang;
- **Kontextmenü (Windows)**: behoben, dass bei mehreren ausgewählten Dateien der falsche Befehl ausgeführt wurde, zum Beispiel ein Archiv statt eines Virenscans;
- **Löschtaste**: behoben, dass Tasten wie `Delete` auf ausgewählte Dateien wirkten, während ein Menü oder Popover geöffnet war;
- **Zurück-Schaltfläche**: behoben, dass man nicht zu dem Ordner zurückkehren konnte, in dem ein Tab geöffnet wurde;
- **Adressleiste**: behoben, dass eingefügte Pfade an den alten Pfad angehängt wurden und `Enter` direkt nach dem Einfügen ignoriert wurde;
- **Gesperrte Ordner**: behoben, dass Pfad, Tab-Titel und Infobereich den vorherigen Ordner zeigten, wenn sich ein Ordner nicht öffnen ließ;
- **Umbenennen**: von Windows reservierte Namen wie `CON` werden jetzt abgelehnt, und das Umbenennen funktioniert auf mehr Netzlaufwerken;
- **Geteilte Ansicht**: behoben, dass sich die Trennlinie nach einem Tabwechsel in die falsche Richtung bewegte, sowie Probleme mit der Auswahl in den Bereichen;
- **Benachrichtigungen**: behoben, dass sich Schaltflächen nicht anklicken ließen, während ein Dialog, eine Seitenleiste oder ein Menü geöffnet war;
- **Symboldesign**: behoben, dass farbige Dateisymbole nach dem ersten Neustart einer neuen Installation durch einfache ersetzt wurden;
- **Tooltips**: behoben, dass ein Tooltip der Seitenleiste über der Dateiliste stehen blieb und Klicks blockierte;
- **Erweiterungen**: behoben, dass eine laufende Installation beim Öffnen von Schnellansicht oder Druckansicht entfernt wurde;
- **Updates**: ausgelassene Update-Prüfungen behoben;
- **Warnungen von Sicherheitssoftware (Windows)**: Suchindizierung und Ordnergrößen öffnen die Ordner nicht mehr, in denen Windows gespeicherte Passwörter aufbewahrt;
- **Standard-Tags**: behoben, dass ihre Namen in anderen Sprachen englisch blieben;
- **Übersetzungen**: falsche und fehlende Übersetzungen behoben;

---

## [2.3.0] - November 2026

**Zusammenfassung:** Navigationsbereich mit Ordnerbaum, eigene Ansichtsoptionen und Gruppierung pro Ordner, Rückgängigmachen von Dateivorgängen, portable und signierte Windows-Builds, ein experimenteller Chromium-Build für Linux, neu gestaltete Tabs, Ordnerkarten und Dashboard-Seite, schnellere Ordnergrößen, sicherere Dateivorgänge und strengere Sicherheit für Erweiterungen.

- [Neue Funktionen](#neue-funktionen)
  - [Navigationsbereich](#navigationsbereich)
  - [Ordneroptionen und Gruppierung](#ordneroptionen-und-gruppierung)
  - [Dateivorgänge rückgängig machen](#dateivorgänge-rückgängig-machen)
  - [Mehrfachbereiche und Auswahl per Tastatur](#mehrfachbereiche-und-auswahl-per-tastatur)
  - [Tab duplizieren](#tab-duplizieren)
  - [Tabs der geteilten Ansicht trennen](#tabs-der-geteilten-ansicht-trennen)
  - [Portable und signierte Windows-Builds](#portable-und-signierte-windows-builds)
  - [Chromium-Build für Linux](#chromium-build-für-linux)
- [Erweiterungen](#erweiterungen)
  - [Sicherheit von Erweiterungen](#sicherheit-von-erweiterungen)
- [Neue Einstellungen](#neue-einstellungen)
- [Neue Tastenkürzel](#neue-tastenkürzel)
- [Neue Sprachen](#neue-sprachen)
- [UX-Verbesserungen](#ux-verbesserungen)
  - [Dashboard](#dashboard)
  - [Zwischenablage](#zwischenablage)
  - [Ordnergrößen](#ordnergrößen)
  - [Schnellzugriff und Tags](#schnellzugriff-und-tags)
  - [Archive](#archive)
  - [Pfade, Terminal und Einstellungen](#pfade-terminal-und-einstellungen)
- [UI-Verbesserungen](#ui-verbesserungen)
- [Fehlerbehebungen](#fehlerbehebungen)

### Neue Funktionen

#### Navigationsbereich

Ein in der Breite anpassbarer Bereich auf der linken Seite des Navigators. Er wird mit der Schaltfläche `Navigationsbereich` in der Fenster-Symbolleiste geöffnet.

- **Baum**: den Ordnerbaum aller Laufwerke und Standorte durchsuchen, synchron mit dem aktiven Bereich; aufgeklappte übergeordnete Ordner bleiben beim Scrollen oben angeheftet;
- **Schnellzugriff**: Favoriten und markierte Elemente neben der Dateiliste sehen und verwalten;
- **Dateivorgänge**: Ordner im Baum unterstützen Kontextmenüs sowie Ziehen und Ablegen;
- **Tastatur**: `Ctrl+Left` / `Ctrl+Right` bewegen den Fokus zwischen dem Navigationsbereich und den Dateibereichen; im Baum bewegen die Pfeiltasten durch aufgeklappte Ordner, `Space` klappt einen Ordner auf oder zu, und `Enter` öffnet ihn zusätzlich im aktiven Bereich;

![navigation-panel](./public/changelog/assets/2.3.0/navigation-panel.webp)

#### Ordneroptionen und Gruppierung

Jeder Ordner merkt sich nun Layout, Sortierung, Gruppierung und die Anzeige versteckter Elemente. Diese Optionen befinden sich im neuen Menü `Optionen für diesen Ordner` neben der Schnellsuche. In der geteilten Ansicht hat jeder Bereich ein eigenes Menü.

- **Gruppieren**: Elemente nach `Art` oder `Geändert` gruppieren oder `Keiner` wählen; Gruppenüberschriften erscheinen im Listen- und im Rasterlayout;
- **Gemischte Sortierung**: mit `Keiner` stehen Ordner nicht mehr über den Dateien, sodass die Sortierung nach Datum oder Größe für alle Elemente gilt;
- **Standardwerte**: mit `Aktuelle Optionen als Standard festlegen` die Optionen eines Ordners zum Standard machen oder mit `Auf Standardeinstellungen zurücksetzen` die eigenen Optionen des Ordners entfernen;

![folder-options](./public/changelog/assets/2.3.0/folder-options.webp)

![group-by](./public/changelog/assets/2.3.0/group-by.webp)

#### Dateivorgänge rückgängig machen

Nach dem Umbenennen, Verschieben oder Löschen in den Papierkorb zeigt die Benachrichtigung die Schaltfläche `Rückgängig`. Für den Papierkorb ist dies unter macOS nicht verfügbar. Die Benachrichtigung zeigt außerdem die Pfade der betroffenen Elemente, bei umbenannten und verschobenen den alten und den neuen Pfad.

#### Mehrfachbereiche und Auswahl per Tastatur

Mehrere Dateigruppen auswählen, ohne die aktuelle Auswahl zu verlieren.

- **Mehrere Bereiche**: `Ctrl+Shift` gedrückt halten und klicken, um der Auswahl einen weiteren Bereich hinzuzufügen;
- **Auswahl per Tastatur**: `Shift` gedrückt halten und die Pfeiltasten drücken, um die Auswahl zu erweitern oder zu verkleinern;

#### Tab duplizieren

Einen Tab über sein Kontextmenü duplizieren oder mit `Ctrl+Alt+T` den aktuellen Tab duplizieren.

#### Tabs der geteilten Ansicht trennen

Mit einem Rechtsklick auf einen Tab der geteilten Ansicht und `Tabs trennen` wird jeder Bereich in einem eigenen Tab geöffnet.

![duplicate-and-separate-tabs](./public/changelog/assets/2.3.0/duplicate-and-separate-tabs.webp)

#### Portable und signierte Windows-Builds

- **Portabler Build (experimentell)**: die App ohne Installation ausführen; die Daten liegen im Ordner `sigma-file-manager-data` neben der App. Benötigt die WebView2-Laufzeit, die in Windows 11 enthalten ist;
- **Portable Updates**: die neue Version wird in den App-Ordner heruntergeladen und die alte selbst ersetzt; der Datenordner bleibt erhalten;
- **Signierte Builds**: das Windows-Installationsprogramm und die portable App sind jetzt digital signiert; die kostenlose Signierung stellt SignPath.io bereit, das Zertifikat die SignPath Foundation;

#### Chromium-Build für Linux

Ein experimentelles AppImage mit Chromium statt WebKitGTK für Systeme, auf denen der normale Build langsam ist. Die normalen Linux-Builds sind weiterhin verfügbar.

- **Voraussetzungen**: X11 oder XWayland; der Download ist mit etwa 175 MB größer;
- **Getrennte Updates**: jedes AppImage wird auf seine eigene Version aktualisiert;
- **Portable Daten**: einen Ordner `sigma-file-manager-data` neben einem der AppImages anlegen, um die Daten dort zu speichern;

### Erweiterungen

#### Sicherheit von Erweiterungen

Erweiterungen sind strenger von der App und vom Netzwerk isoliert.

- **Netzwerkzugriff**: Erweiterungscode kann keine direkten Netzwerkverbindungen mehr aufbauen; Anfragen laufen über die HTTP-API und ihre Liste erlaubter Hosts. Eingebettete Seiten können weiterhin externe Bilder, Schriften und Stile laden;
- **Seiten der Seitenleiste**: HTML-Seiten von Erweiterungen laufen jetzt in einer Sandbox ohne Zugriff auf App und Netzwerk;
- **Berechtigungen**: Berechtigungen für Shell-Befehle werden jetzt im App-Backend anhand des Manifests der installierten Erweiterung geprüft;
- **Downloads**: Downloads von Erweiterungen können private Netzwerkadressen nicht mehr über Weiterleitungen oder DNS-Änderungen erreichen;

### Neue Einstellungen

- **Seite beim Start**: die Seite wählen, die beim Start der App angezeigt wird, oder die letzte Seite öffnen;
  `Einstellungen > Allgemein > Seite beim Start`
- **Standardterminal**: das Terminal für `Im Terminal öffnen` und `Alt+T` wählen oder einen eigenen Befehl eingeben;
  `Einstellungen > Allgemein > Standardterminal`
- **Standardverzeichnis**: den Ordner für neue Tabs wählen: Benutzerordner, Standorte oder einen eigenen Ordner;
  `Einstellungen > Tabs > Standardverzeichnis`
- **Gruppieren**: die Standardgruppierung für alle Ordner wählen;
  `Einstellungen > Erscheinungsbild > Gruppieren`
- **Automatische Vorschau**: wählen, welche Dateitypen beim Auswählen eine Vorschau in der Infotafel laden; andere Typen zeigen die Schaltfläche `Vorschau laden`;
  `Einstellungen > Erscheinungsbild > Infotafel > Automatische Vorschau`
- **Grenze für große Dateien**: PDFs und Bilder in voller Größe oberhalb dieser Größe nicht automatisch laden;
  `Einstellungen > Erscheinungsbild > Infotafel > Grenze für große Dateien`
- **Mischen mit**: den Hintergrundeffekt mit der Oberfläche oder einer Füllfarbe mischen; neu ist der Modus `Linear abwedeln (Hinzufügen)`;
  `Einstellungen > Erscheinungsbild > Visuelle Effekte > Mischen mit`

![startup-page-setting](./public/changelog/assets/2.3.0/startup-page-setting.webp)

![default-directory-setting](./public/changelog/assets/2.3.0/default-directory-setting.webp)

### Neue Tastenkürzel

- **Navigationsbereich** (`Alt+Q`): Navigationsbereich ein- oder ausblenden;
- **Infotafel** (`Alt+E`): Infotafel ein- oder ausblenden;
- **Zwischen Bereichen wechseln** (`Ctrl+Left` / `Ctrl+Right`): wählt das Element in derselben Zeile des anderen Bereichs aus und bewegt den Fokus jetzt auch zum Navigationsbereich;
- **Zum nächsten / vorherigen Tab wechseln** (`Ctrl+Tab` / `Ctrl+Shift+Tab`): zwischen geöffneten Tabs wechseln;
- **Aktuellen Tab duplizieren** (`Ctrl+Alt+T`): eine Kopie des aktuellen Tabs öffnen;
- **Neuen Tab öffnen** (`Ctrl+T`): öffnet jetzt wie die Plus-Schaltfläche in der Tab-Leiste das Standardverzeichnis statt des aktuellen Verzeichnisses;

### Neue Sprachen

- **Armenisch** (`Հայերեն`): vollständige Übersetzung (`Einstellungen > Allgemein > Sprache`);

### UX-Verbesserungen

#### Dashboard

Die Dashboard-Seite hat ein neues Design mit einer Übersicht über Favoriten sowie markierte, häufig verwendete und zuletzt angesehene Elemente.

- **Tag-Seitenleiste**: Tags suchen, erstellen, umbenennen, umfärben, löschen und neu anordnen;
- **Markierte Elemente**: nach Typ filtern, sortieren und zwischen Listen- und Rasterlayout wechseln;
- **Elementkarten**: Karten zeigen Vorschau, Größe und Pfad und haben eine Schaltfläche zum Öffnen des übergeordneten Ordners;
- **Bestätigung**: das Leeren einer Liste und das Löschen eines Tags müssen jetzt bestätigt werden;

![dashboard-tagged](./public/changelog/assets/2.3.0/dashboard-tagged.webp)

![dashboard-tagged-grid](./public/changelog/assets/2.3.0/dashboard-tagged-grid.webp)

#### Zwischenablage

- **Elemente aus anderen Apps**: in anderen Apps kopierte Dateien und Bilder haben jetzt ein eigenes kompaktes Widget, das die Quell-App anzeigt;
- **Übertragung**: Elemente einzeln oder alle zusammen einfügen oder an eine beliebige Stelle im Navigator ziehen;
- **Liste der Zwischenablage**: die Liste der vorbereiteten Elemente hat ein neues Design mit Vorschauen, vollständigen Pfaden und Dateigrößen;

![external-clipboard](./public/changelog/assets/2.3.0/external-clipboard.webp)

#### Ordnergrößen

Ordnergrößen werden schneller berechnet und bremsen die Navigation nicht mehr aus.

- **Sichtbare Ordner zuerst**: zuerst wird die Größe der Ordner auf dem Bildschirm berechnet;
- **Parallele Berechnung**: große Ordner werden von mehreren Threads mit niedriger Priorität durchsucht, und die Größen der Unterordner werden dabei gespeichert;
- **Teilgrößen**: reicht die Zeit für eine schnelle Berechnung nicht aus, wird die gezählte Größe als Mindestwert angezeigt, zum Beispiel `14.2 GB+`;
- **Live-Fortschritt**: `Größe ermitteln` zeigt die wachsende Größe an und kann jederzeit abgebrochen werden;
- **Nicht lesbare Ordner**: Ordner, die nicht gelesen werden können, werden gekennzeichnet, statt `0 B` anzuzeigen;

![folder-size](./public/changelog/assets/2.3.0/folder-size.webp)

#### Schnellzugriff und Tags

- **Neu anordnen**: Abschnitte und Elemente im Schnellzugriff durch Ziehen neu anordnen;
- **Tag-Reihenfolge**: Tags im Tag-Editor ziehen, um ihre Anzeigereihenfolge zu ändern;
- **Tag-Spalte**: zeigt so viele Tags an, wie Platz haben, statt nur des ersten;

![quick-access-and-tags](./public/changelog/assets/2.3.0/quick-access-and-tags.webp)

#### Archive

- **Konflikte**: beim Entpacken wird gefragt, was mit bereits vorhandenen Dateien geschehen soll;
- **Stammordner**: `Hier entpacken` behält jetzt den Stammordner des Archivs bei;
- **Aufräumen**: Dateien eines fehlgeschlagenen Entpackvorgangs werden entfernt;

#### Pfade, Terminal und Einstellungen

- **Pfad zum Benutzerordner**: `~` wird in der Adressleiste, in eingefügten Pfaden und in der Einstellung für das Standardverzeichnis zum Benutzerordner erweitert;
- **Im Terminal öffnen**: das Standardterminal steht im Menü `Im Terminal öffnen` an erster Stelle, und Hinweise erklären, wie sich jedes Terminal als Administrator öffnen lässt (`Shift` gedrückt halten);
- **Einstellungssuche**: passende Tastenkürzel erscheinen jetzt in den Suchergebnissen;
- **Infotafel**: der Navigator merkt sich, ob die Infotafel sichtbar ist;
- **Netzlaufwerke**: unter Windows wird beim Löschen an Orten ohne Papierkorb vor dem endgültigen Löschen nachgefragt;
- **Datenwiederherstellung**: beschädigte Einstellungen und Arbeitsbereiche werden beim Start aus einer Sicherung wiederhergestellt, und eine Benachrichtigung weist darauf hin;

![settings-search](./public/changelog/assets/2.3.0/settings-search.webp)

### UI-Verbesserungen

- **Tab-Leiste**: Tabs liegen in einer umrandeten Leiste und zeigen Ordner-, Laufwerks- oder Suchsymbole; Tabs der geteilten Ansicht zeigen beide Ordner mit einem Trenner dazwischen;
- **Ordnerkarten**: Ordnerkarten im Raster haben eine Ordnerform und eine Punktanzeige, die die Ordnergröße auf einer Skala von KB bis TB darstellt; funktioniert mit integrierten Symbolen, Systemsymbolen und Symbolen aus Erweiterungen;
- **Rasterlayout**: aufgeräumteres Layout mit einheitlichen Abständen;

![tab-bar-redesign](./public/changelog/assets/2.3.0/tab-bar-redesign.webp)

![folder-cards](./public/changelog/assets/2.3.0/folder-cards.webp)

### Fehlerbehebungen

- **Archive entpacken**: behoben, dass Dateien außerhalb ihrer Ordner abgelegt wurden, wenn ein Archiv mehrere Elemente auf oberster Ebene enthält;
- **Archive erstellen**: behoben, dass das Komprimieren von Ordnern mit defekten Links oder Links auf Ordner fehlschlug;
- **Ersetzen**: behoben, dass `Ersetzen` einen Ordner löschte, der das kopierte oder verschobene Element enthält;
- **Links**: behoben, dass beim Kopieren und Zusammenführen Links verfolgt statt beibehalten wurden und dass sich defekte Links nicht kopieren, verschieben, umbenennen oder löschen ließen;
- **Abbrechen**: behoben, dass das Abbrechen einen Kopiervorgang mitten in einer großen Datei oder beim Zusammenführen nicht stoppte;
- **Ausschneiden und Einfügen**: behoben, dass ausgeschnittene Elemente unter Linux und macOS kopiert statt verschoben wurden;
- **Dateinamen**: behoben, dass umgekehrte Schrägstriche in Dateinamen unter Linux und macOS als Pfadtrenner gelesen wurden;
- **Umbenennen**: behoben, dass sich Namen nicht allein in der Groß- und Kleinschreibung ändern ließen und dass Namen mit Pfadtrennern akzeptiert wurden;
- **Verschobene Elemente**: behoben, dass Favoriten, Tags, Verlauf und Tabs die alten Pfade verschobener Elemente behielten;
- **SMB-Freigaben**: behoben, dass das Löschen in den Papierkorb bei Netzwerkordnern fehlschlug;
- **Schnellsuche**: behoben, dass Punkte, Bindestriche, Leerzeichen und andere Satzzeichen aus der Suchanfrage entfernt wurden;
- **Verzeichnisaktualisierung**: behoben, dass Bereiche mit demselben Ordner nicht mehr aktualisiert wurden, sobald einer davon wegnavigierte, und dass Elementanzahl und Linkstatus blinkten;
- **Getrennte Laufwerke**: behoben, dass die alte Dateiliste nach dem Aushängen oder Auswerfen eines Laufwerks sichtbar blieb;
- **Aktiver Bereich**: behoben, dass ein Klick auf die leere Fläche den Bereich nicht aktivierte;
- **Benutzerdefinierte Symbole**: behoben, dass Symbole beim ersten Laden aufblitzten;
- **Laufwerke in der Seitenleiste**: behoben, dass Laufwerke sich nicht per Mittelklick in einem neuen Tab öffneten;
- **Greifcursor**: behoben, dass der Cursor nach schnellem Ziehen eines Tabs oder einer Spalte hängen blieb;
- **Fensterzustand**: behoben, dass die Fenstergröße nach Vollbild, Maximieren und Andocken fehlerhaft war und ein Doppelklick auf den oberen Fensterbereich das Fenster nicht maximierte;
- **LAN-Freigabe**: behoben, dass große Uploads im Arbeitsspeicher gehalten wurden;
- **Themes (Linux)**: Absturz beim Wechsel des Themes mit deaktiviertem Compositing behoben;
- **Flatpak (Linux)**: Absturz beim Start behoben und die veraltete GNOME-Laufzeit aktualisiert;
- **Datumsangaben**: leere Datumsangaben bei der Systemsprache `C` behoben;
- **Übersetzungen**: falsche kurze Beschriftungen in vielen Sprachen behoben;

---

## [2.2.0] - July 2026

**Zusammenfassung:** Integration der System-Zwischenablage in andere Apps, Rahmenauswahl, verknüpfte geteilte Ansicht, Link-Verwaltung, passwortgeschützte ZIP-Archive, native Eigenschaften unter Windows, Erweiterungen der Extension-API, Unterstützung für Hebräisch und Verbesserungen am Navigator.

- [Neue Funktionen](#neue-funktionen)
  - [System-Zwischenablage](#system-zwischenablage)
  - [Rahmenauswahl](#rahmenauswahl)
  - [Verknüpfte geteilte Ansicht](#verknüpfte-geteilte-ansicht)
  - [Link-Verwaltung](#link-verwaltung)
  - [Native Eigenschaften](#native-eigenschaften)
  - [Spalten in der Listenansicht anpassen](#spalten-in-der-listenansicht-anpassen)
  - [Adresse „Standorte“](#adresse-standorte)
- [Erweiterungen](#erweiterungen)
  - [Extension-APIs und Ansichten](#extension-apis-und-ansichten)
- [Neue Einstellungen](#neue-einstellungen)
- [Neue Tastenkürzel](#neue-tastenkürzel)
- [Neue Sprachen](#neue-sprachen)
- [UX-Verbesserungen](#ux-verbesserungen)
  - [Archivextraktion](#archivextraktion)
  - [Raster-Sortierung](#raster-sortierung)
  - [Shell-Erweiterungen](#shell-erweiterungen)
  - [Sitzungsspeicher](#sitzungsspeicher)
  - [Navigator-Leistung](#navigator-leistung)
  - [Startseite und Kontextmenüs](#startseite-und-kontextmenüs)
- [UI-Verbesserungen](#ui-verbesserungen)
- [Fehlerbehebungen](#fehlerbehebungen)

### Neue Funktionen

#### System-Zwischenablage

Dateien, Ordner und Bilder lassen sich über die System-Zwischenablage zwischen Sigma File Manager und anderen Apps kopieren und einfügen.

- **Dateiübertragung zwischen Apps**: Elemente in SFM kopieren oder ausschneiden und in Apps wie den Datei-Explorer einfügen oder mit `Ctrl+V` Pfade und Dateien aus anderen Apps in den Navigator einfügen;
- **Bilder einfügen**: aus Browsern und anderen Apps kopierte Bilder direkt in einen Ordner einfügen;
- **Konfliktdialoge**: wenn eingefügte Elemente bereits vorhanden sind, `Umbenennen` oder `Zusammenführen` wählen und einzelne Dateikonflikte mit Ersetzen, Überspringen, Beide behalten oder Auf alle anwenden lösen;
- **Zwischenablage-Symbolleiste**: optionale Symbolleistenvorschau für Bilder und Dateipfade, die in anderen Apps kopiert wurden;

Die Symbolleiste lässt sich unter `Einstellungen > Erscheinungsbild > Zwischenablage` ein- und ausblenden. Das Einfügen mit `Ctrl+V` funktioniert auch bei ausgeblendeter Symbolleiste.

![system-clipboard](./public/changelog/assets/2.2.0/system-clipboard.webp)

#### Rahmenauswahl

Ziehen Sie im leeren Bereich des Navigators einen Auswahlrahmen auf, um mehrere Elemente auszuwählen.

- **Zusatztasten**: `Ctrl` oder `Shift` gedrückt halten, um Elemente zur aktuellen Auswahl hinzuzufügen; mit `Alt` wird die Auswahl umgekehrt;
- **Einfachere Auswahl**: optional die Abstände in Listen und Rastern vergrößern, damit sich der Auswahlrahmen leichter aufziehen lässt;

Aktivieren Sie diese Funktion unter `Einstellungen > Allgemein > Dateiansicht > Rahmenauswahl aktivieren`.

![box-selection](./public/changelog/assets/2.2.0/box-selection.webp)

#### Verknüpfte geteilte Ansicht

Der neue Modus `Verknüpft` vereinfacht Arbeitsabläufe in Spalten: Ein Klick auf einen Ordner im ersten Bereich zeigt dessen Inhalt im zweiten Bereich.

Der bestehende unabhängige Modus `Geteilt` bleibt unverändert. Der Modus lässt sich im Optionsmenü des Navigators unter `Modus der geteilten Ansicht` auswählen; mit `Ctrl+S` wird die geteilte Ansicht ein- oder ausgeschaltet.

Das Symbol des Infobereichs wurde ebenfalls aktualisiert, damit es sich leichter vom Symbol der geteilten Ansicht unterscheiden lässt.

![linked-split-view](./public/changelog/assets/2.2.0/linked-split-view.webp)

#### Link-Verwaltung

Im Navigator lassen sich Dateisystem-Links erstellen und prüfen.

- **Link erstellen**: symbolische Links, Verknüpfungen, Hardlinks und Junctions über das Kontextmenü erstellen (`Link erstellen`);
- **Link-Spalten**: optionale Listenspalten für Art, Links, Linkziel und Linkstatus (`Gültig`, `Defekt`, `Unbekannt`, `Nicht unterstützt`);
- **Öffnen**: Verzeichnisverknüpfungen und Symlink-Ordner führen zu ihren Zielen; andere Linkziele werden mit der Standard-App geöffnet;

![link-handling](./public/changelog/assets/2.2.0/link-handling.webp)

#### Native Eigenschaften

Unter Windows lässt sich der native Dialog `Eigenschaften` für ausgewählte Elemente über das Kontextmenü, das Aktionsmenü, `Alt+Enter` oder `Alt` + Doppelklick öffnen.

![native-properties](./public/changelog/assets/2.2.0/native-properties.webp)

#### Spalten in der Listenansicht anpassen

Spalten der Listenansicht können in der Breite geändert und neu angeordnet werden.

- **Größe ändern**: Spaltenränder ziehen, um die Breite zu ändern;
- **Reihenfolge und Sichtbarkeit**: Reihenfolge und Sichtbarkeit über das Menü `Spalten` in der Kopfzeile der Liste verwalten;
- **Breitenoptionen**: `Verfügbare Breite füllen` und `Mindestbreiten festlegen`;

![list-column-resize](./public/changelog/assets/2.2.0/list-column-resize.webp)

#### Adresse „Standorte“

Über die Stammadresse `Standorte` lassen sich Laufwerke und virtuelle Orte schneller aufrufen.

- **Adressleiste**: von der Stammebene eines Laufwerks eine Ebene nach oben wechseln oder `Standorte` über die Adressleiste oder den Adresseditor öffnen;
- **Favoriten und Tags**: Standorte können wie andere Verzeichnisse zu den Favoriten hinzugefügt und mit Tags versehen werden;
- **Geteilte Ansicht**: besonders nützlich, um Laufwerke zwischen Bereichen zu wechseln, ohne den Navigator zu verlassen;

![root-locations-address](./public/changelog/assets/2.2.0/root-locations-address.webp)

### Erweiterungen

#### Extension-APIs und Ansichten

Erweiterungen erhalten zusätzliche Hostfunktionen und UI-Bausteine.

- **Lokale Binärdateien**: Erweiterungsabhängigkeiten mit automatischer Einrichtung oder manuell gewählten lokalen Binärdateien konfigurieren (`Erweiterungen > Abhängigkeiten`);
- **HTTP-Anfragen**: Erweiterungen können HTTP-Anfragen an Hosts senden, die in ihrem Manifest erlaubt sind;
- **Ansichtssteuerung**: Erweiterungen können Layout- und Sortiereinstellungen des Navigators anwenden (mit der Berechtigung für Ansichten);
- **Zwischenablage-API**: Erweiterungen können die Zwischenablage lesen und schreiben (mit Berechtigung);
- **Listen-Detail-Ansicht**: neues UI-Muster für Erweiterungen mit einer Liste mit Suchfunktion und einem Detailbereich;

![extension-local-binaries](./public/changelog/assets/2.2.0/extension-local-binaries.webp)

![extension-dependency-config](./public/changelog/assets/2.2.0/extension-dependency-config.webp)

![extension-list-detail](./public/changelog/assets/2.2.0/extension-list-detail.webp)

![extension-http-api](./public/changelog/assets/2.2.0/extension-http-api.webp)

### Neue Einstellungen

- **Rahmenauswahl aktivieren**: in einem leeren Bereich ziehen, um mehrere Elemente auszuwählen;
  `Einstellungen > Allgemein > Dateiansicht > Rahmenauswahl aktivieren`
- **Abstände in der Dateiansicht vergrößern**: größere Abstände in Listen und Rastern erleichtern das Aufziehen eines Auswahlrahmens;
  `Einstellungen > Allgemein > Dateiansicht > Abstände in der Dateiansicht vergrößern`
- **Schnellansicht-Fenster im Speicher behalten**: Schnellansicht geladen halten, damit sie sich sofort öffnet (etwa 200 MB);
  `Einstellungen > Allgemein > Leistung > Schnellansicht-Fenster im Speicher behalten`
- **Druckfenster im Speicher behalten**: Druckfenster geladen halten, damit es sich sofort öffnet (etwa 200 MB);
  `Einstellungen > Allgemein > Leistung > Druckfenster im Speicher behalten`
- **Zwischenablage-Symbolleiste für externe Bilder**: Zwischenablage-Symbolleiste für in anderen Apps kopierte Bilder anzeigen;
  `Einstellungen > Erscheinungsbild > Zwischenablage`
- **Zwischenablage-Symbolleiste für externe Pfade**: Zwischenablage-Symbolleiste für in anderen Apps kopierte Dateipfade anzeigen;
  `Einstellungen > Erscheinungsbild > Zwischenablage`
- **Dynamische Größe des Infobereichs**: Größe des Infobereichs automatisch anpassen lassen oder die Funktion durch manuelles Ändern der Größe deaktivieren;
  `Einstellungen > Erscheinungsbild > Infobereich > Dynamische Größe des Infobereichs`
- **Bild in voller Größe in der Vorschau des Infobereichs anzeigen**: Bilder in voller Auflösung im Infobereich anzeigen;
  `Einstellungen > Erscheinungsbild > Infobereich > Bild in voller Größe in der Vorschau des Infobereichs anzeigen`
- **Videovorschau standardmäßig stummschalten**: Videovorschauen im Infobereich beim Durchsuchen stummschalten;
  `Einstellungen > Erscheinungsbild > Infobereich > Videovorschau standardmäßig stummschalten`
- **Videovorschauen automatisch abspielen**: Videos im Infobereich bei Auswahl automatisch abspielen;
  `Einstellungen > Erscheinungsbild > Infobereich > Videovorschauen automatisch abspielen`

### Neue Tastenkürzel

- **Native Eigenschaften** (`Alt+Enter`): unter Windows den nativen Eigenschaften-Dialog für ausgewählte Elemente öffnen;

### Neue Sprachen

- **Hebräisch** (`עברית`): vollständige Übersetzung mit Rechts-nach-links-Layout (`Einstellungen > Allgemein > Sprache`);

### UX-Verbesserungen

#### Archivextraktion

Die ZIP-Extraktion unterstützt jetzt verschlüsselte Archive und Dateinamen mit einer anderen Kodierung als UTF-8.

- **Passwortgeschützte ZIP-Archive**: Archivpasswort eingeben, wenn die Extraktion es erfordert;
- **Dateinamenskodierung**: Kodierung unter `Optionen zur Archivextraktion` auswählen; die automatische Erkennung wird bevorzugt, regional gruppierte Kodierungen stehen als Alternativen zur Verfügung;

![archive-extraction-options](./public/changelog/assets/2.2.0/archive-extraction-options.webp)

![archive-extraction-encoding](./public/changelog/assets/2.2.0/archive-extraction-encoding.webp)

#### Raster-Sortierung

Das Rasterlayout verfügt jetzt über eigene Steuerelemente zum Sortieren im Optionsmenü des Navigators.

- **Sortieren nach**: Name, Elemente, Größe, Geändert, Erstellt, Tags, Art, Links und Linkstatus;
- **Richtung**: aufsteigend oder absteigend, getrennt von der Sortierung der Listenansicht gespeichert;

![grid-sorting](./public/changelog/assets/2.2.0/grid-sorting.webp)

#### Shell-Erweiterungen

Das Kontextmenü kann moderne Aktionen von Shell-Erweiterungen laden, die andere Apps unter `Shell-Erweiterungen` registriert haben.

![shell-extensions](./public/changelog/assets/2.2.0/shell-extensions.webp)

#### Sitzungsspeicher

Scrollpositionen und aktive Tabs werden wiederhergestellt, wenn Sie während derselben Sitzung eine Seite oder einen Bereich verlassen und zurückkehren.

#### Navigator-Leistung

Das Durchsuchen großer Ordner und Medien ist schneller und speicherschonender.

- **Erstmaliges Laden**: Verzeichnisse werden beim ersten Öffnen schneller geladen;
- **Symbole laden**: benutzerdefinierte Symbole und Systemsymbole erscheinen schneller;
- **Scrollen in Listen**: flüssigeres Scrollen in großen Verzeichnissen;
- **Medienvorschauen**: Bild-, GIF- und Videovorschauen reagieren schneller und nutzen weniger Speicher;
- **Indexierung**: stabilere globale Suchindexierung;

#### Startseite und Kontextmenüs

- **Trennen**: Netzwerkverbindungen oder Wechseldatenträger über das Kontextmenü trennen, sofern dies unterstützt wird;
- **Alle Duplikate schließen**: der Tab-Menüpunkt `Alle Duplikate schließen` schließt jetzt alle mehrfach geöffneten Pfade im Arbeitsbereich, nicht nur Duplikate des aktuellen Tabs;
- **Auswahl per Rechtsklick aufheben**: ein Rechtsklick auf den leeren Hintergrund des Navigators hebt die aktuelle Auswahl auf, bevor das Hintergrundmenü geöffnet wird;
- **Startseiten-Aktionen**: Kontextmenüs der Startseite schließen sich nach dem Ausführen einer Aktion, `In neuem Tab öffnen` öffnet den Navigator und die Tab-Leiste scrollt automatisch zu neuen Tabs;
- **Ziehbereich des Fensters**: bei Titelleisten im Linux-Stil erstreckt sich der Ziehbereich über die Schaltflächen der Symbolleiste, damit sich das Fenster leichter verschieben lässt;

![window-drag-region](./public/changelog/assets/2.2.0/window-drag-region.webp)

### UI-Verbesserungen

- **Anzeige des aktiven Bereichs**: klarere Markierung des aktiven Bereichs in der Statusleiste bei aktivierter geteilter Ansicht;
- **Größe des Infobereichs änderbar**: Breite des Infobereichs und Aufteilung zwischen Vorschau und Details durch Ziehen anpassen;
- **Kompakter Infobereich**: dichteres Eigenschaftslayout im Infobereich;
- **Kontextmenü-Aktionen**: `Karte bearbeiten` wird als Aktionsschaltfläche angezeigt; außerdem sind alle Aktionsschaltflächen kleiner;
- **Darstellung des Navigators**: verbessertes adaptives Layout, deutlichere Hervorhebung aktiver Tabs in der geteilten Ansicht und überarbeitete Erweiterungsansicht in der Befehlspalette;
- **RTL-Layout**: sauberere Ausrichtung für Rechts-nach-links-Sprachen;

![resizable-info-panel](./public/changelog/assets/2.2.0/resizable-info-panel.webp)

![compact-info-panel](./public/changelog/assets/2.2.0/compact-info-panel.webp)

### Fehlerbehebungen

- **Suche beim Tippen**: die Schnellsuche wird jetzt auch bei nicht-lateinischen Tastaturlayouts aktiviert;
- **Verzeichnis laden**: Einträge werden nach dem Laden eines Verzeichnisses nicht mehr neu angeordnet;
- **Benutzerdefinierte Symbole**: benutzerdefinierte Symbole laden ohne spürbare Verzögerung;
- **Rasterkarten**: Rasterlayout-Karten ändern ihre Größe beim Laden nicht mehr;
- **Raster-Scrollleiste**: Raster-Scrollleiste versteckt sich nicht mehr hinter fixierten Kopfzeilen;
- **Schnellauswahl**: bei der Schnellauswahl von Dateien wird nicht mehr versehentlich eine Datei geöffnet;
- **Terminal-Kürzel**: `Alt+T` öffnet das Terminal jetzt für den ausgewählten Eintrag und nicht mehr für das aktuelle Verzeichnis;
- **Dateien öffnen**: Dateien werden jetzt mit dem richtigen Arbeitsverzeichnis geöffnet;
- **SMB-Freigaben**: Dateien auf SMB-Freigaben können wieder geöffnet werden;
- **WSL-Pfade**: Verarbeitung von UNC-Pfaden des WSL-Hosts unter Windows korrigiert, einschließlich `//wsl.localhost` als virtuelle Liste der Distributionen;
- **Standard-Dateimanager**: Die Einstellung bleibt für direkte Windows-Installationen verfügbar; in der Microsoft Store-Version wird sie als nicht verfügbar angezeigt;
- **AppImage (Linux)**: `Could not create default EGL display: EGL_BAD_PARAMETER` behoben;
- **Erweiterungsinstallation (Linux)**: Installationsfehler bei Erweiterungen mit mehreren Dateien im Verzeichnis `dist` behoben;
- **Erweiterungsdetails**: Ausrichtung der Übersichtsseite korrigiert;
- **Geräte-Aufwachen**: App bleibt nach dem Aufwachen des Geräts nicht mehr im Ladezustand stecken;
- **Update-Benachrichtigungen**: Update-Benachrichtigungen erscheinen nicht mehr für unveröffentlichte Versionen;
- **RTL**: Probleme mit dem Rechts-nach-links-Layout behoben;
- **Übersetzungen**: fehlende und fehlerhafte Übersetzungstexte korrigiert;

---

## [2.1.0] - May 2026

**Zusammenfassung:** Leistungsverbesserungen im Navigator, generierte Miniaturansichten, Erweiterungsthemen, Drucken, Dateivorschauen, neue Tastenkürzel, Verbesserungen am Adresseditor, Neugestaltung des Statuscenters sowie Verfeinerungen von Tabs und Navigation.

- [Neue Funktionen](#neue-funktionen)
  - [Drucken](#drucken)
  - [Dateien auf Tabs ziehen](#dateien-auf-tabs-ziehen)
  - [Dateivorschau im Infobereich](#dateivorschau-im-infobereich)
  - [Navigator-Listenspalten](#navigator-listenspalten)
- [Erweiterungen](#erweiterungen)
  - [App-Themes aus Erweiterungen](#app-themes-aus-erweiterungen)
  - [Symbol-Themes aus Erweiterungen](#symbol-themes-aus-erweiterungen)
- [Neue Einstellungen](#neue-einstellungen)
- [Neue Tastenkürzel](#neue-tastenkürzel)
- [UX-Verbesserungen](#ux-verbesserungen)
  - [Leistung bei großen Verzeichnissen](#leistung-bei-großen-verzeichnissen)
  - [Schnellsuche](#schnellsuche)
  - [Adresseditor](#adresseditor)
  - [Statuscenter](#statuscenter)
  - [Navigation und Tabs](#navigation-und-tabs)
  - [Tastenkürzel-Verwaltung](#tastenkürzel-verwaltung)
- [UI-Verbesserungen](#ui-verbesserungen)
- [Fehlerbehebungen](#fehlerbehebungen)

### Neue Funktionen

#### Drucken

Ausgewählte Dateien lassen sich direkt aus dem Navigator über das Kontextmenü, das Aktionsmenü oder `Ctrl+O` drucken.

- **Unterstützte Formate**: Bilder, PDF-Dateien und Textdateien;
- **Schnelles Beenden**: Druckansicht mit `Escape` schließen;

![printing](./public/changelog/assets/2.1.0/printing.webp)

#### Dateien auf Tabs ziehen

Dateien oder Verzeichnisse lassen sich auf Tabs ziehen, um sie in das Verzeichnis eines anderen Tabs zu verschieben oder zu kopieren.

- **Tabs als Ablageziel**: Tabs werden beim Ziehen von Dateien im Navigator zu Zielen für Drag-and-drop;
- **Aktivierung beim Überfahren**: verweilt der Mauszeiger während des Ziehens über einem Tab, kann vor dem Ablegen zu diesem Tab gewechselt werden;
- **Geteilte Tabs**: Tabgruppen für Verzeichnisse behalten ihr normales Ablegeverhalten und die Tab-Struktur der geteilten Ansicht bei;

![file-drop-to-tabs](./public/changelog/assets/2.1.0/file-drop-to-tabs.webp)

#### Dateivorschau im Infobereich

Der Infobereich kann jetzt Vorschauen für alle von der Schnellansicht unterstützten Dateitypen anzeigen, nicht nur für Bilder und Videos.

- **Medienvorschauen**: Bilder nutzen generierte Miniaturansichten, Videos und Audiodateien bieten native Bedienelemente und PDF-Dateien werden direkt im Infobereich dargestellt;
- **Textvorschauen**: Textdateien zeigen eine kompakte dekodierte Vorschau mit einer sinnvollen Größenbegrenzung;
- **Ersatzdarstellung**: nicht unterstützte Dateien und Ordner werden weiterhin durch einfache Symbole dargestellt;

![info-panel-file-preview](./public/changelog/assets/2.1.0/info-panel-file-preview.webp)

#### Navigator-Listenspalten

Die Listenansicht bietet mehr optionale Spalten und eine bessere direkte Verwaltung von Metadaten.

- **Spalte `Erstellt`**: Erstellungsdatum anzeigen und danach sortieren;
- **Spalte `Tags`**: Tags direkt in der Listenansicht anzeigen und über die Spalte hinzufügen, entfernen oder bearbeiten;

![navigator-list-columns](./public/changelog/assets/2.1.0/navigator-list-columns.webp)

### Erweiterungen

#### App-Themes aus Erweiterungen

Erweiterungen können jetzt vollständige Farbschemas für die App bereitstellen. Installierte Theme-Erweiterungen erscheinen in der Theme-Auswahl.

#### Symbol-Themes aus Erweiterungen

Erweiterungen können jetzt Symbol-Themes für Ordner und Dateien im Navigator bereitstellen.

- **Getrennte Auswahl**: Ordner- und Datei-Symbolthemes separat unter `Einstellungen > Erscheinungsbild > Symbol-Theme` auswählen;
- **Integrierte und Erweiterungs-Themes**: das mitgelieferte Standard- oder System-Symboltheme sowie jedes aktivierte Erweiterungs-Theme verwenden;
- **Theme-Zuordnung**: bereitgestellte Themes können Symbole anhand von Dateierweiterung, Dateiname, Ordnername und geöffnetem Ordnerzustand definieren;

### Neue Einstellungen

- **Fetter Text des aktiven Tabs**: Titel des aktiven Tabs fett darstellen (`Einstellungen > Tabs > Tab-Erscheinungsbild > Fetter Text des aktiven Tabs`);

![bold-active-tab-text-setting](./public/changelog/assets/2.1.0/bold-active-tab-text-setting.webp)

### Neue Tastenkürzel

- **Geteilte Ansicht umschalten** (`Ctrl+S`): geteilte Ansicht im Navigator ein- oder ausblenden;
- **Geschlossenen Tab wiederherstellen** (`Ctrl+Shift+T`): die zuletzt geschlossene Tabgruppe wiederherstellen;
- **Datei / Verzeichnis erstellen** (`Ctrl+Shift+M` / `Ctrl+Shift+N`): eine neue Datei oder ein neues Verzeichnis im aktuellen Verzeichnis erstellen;
- **Ausgewählte Datei drucken** (`Ctrl+O`): die ausgewählte Datei drucken;
- **Kopierten Pfad öffnen** (`Ctrl+Shift+V`): einen gültigen Pfad aus der Zwischenablage öffnen;
- **Seiten wechseln** (`Alt+1` - `Alt+5`): zwischen Startseite, Navigator, Dashboard, Einstellungen und Erweiterungen wechseln;
- **Im Verzeichnisverlauf navigieren** (`Alt+Left` / `Alt+Right`): im Navigator-Verlauf zurück oder vorwärts gehen;
- **Zum übergeordneten Verzeichnis** (`Alt+Up`): zum übergeordneten Verzeichnis gehen;
- **Maustasten für den Verlauf** (`Mouse Button 4` / `Mouse Button 5`): mit den Seitentasten der Maus zurück und vorwärts navigieren;

![create-file-directory-shortcuts](./public/changelog/assets/2.1.0/create-file-directory-shortcuts.webp)

![navigator-shortcuts](./public/changelog/assets/2.1.0/navigator-shortcuts.webp)

### UX-Verbesserungen

#### Leistung bei großen Verzeichnissen

Navigation, Schnellsuche und medienreiche Ordner reagieren schneller und nutzen weniger Speicher.

- **Generierte Miniaturansichten**: Miniaturansichten für Bilder und Videos werden in kleineren Abmessungen erzeugt, sodass nicht mehr die vollständigen Mediendateien für jede Dateikarte geladen werden;
- **Progressive Bilder**: Bildkarten im Raster können eine unscharfe, niedrig aufgelöste Miniaturansicht zeigen, bevor die endgültige Miniaturansicht bereit ist;
- **Erzeugung abbrechen**: die Erzeugung von Miniaturansichten kann abgebrochen werden, wenn sich der Ordner oder die sichtbaren Einträge ändern;
- **Darstellungsleistung**: Einträge in großen Verzeichnissen werden effizienter dargestellt und die Schnellansicht nutzt generierte Miniaturansichten in einer virtuellen Liste;

![low-res-image-thumbnail-preview](./public/changelog/assets/2.1.0/low-res-image-thumbnail-preview.webp)

#### Schnellsuche

Die Schnellsuche bietet jetzt zwei Modi: passiv und aktiv:

- **Passiver Modus**: wird beim Tippen automatisch aktiviert, filtert Einträge, ohne den Eingabefokus in das Suchfeld zu setzen, und behindert die Navigation nicht;
- **Aktiver Modus**: wird mit `Ctrl+F` aktiviert, setzt den Eingabefokus in das Suchfeld und verhindert die Navigation, ermöglicht dafür aber eine genauere Steuerung der Suchanfrage;

Weitere Änderungen:

- **Tippen zum Filtern**: alphanumerische Tasten starten jetzt immer die Schnellsuche (passiver Modus) im aktiven Bereich;
- **Tastaturnavigation**: der erste passende Eintrag wird automatisch ausgewählt;
- **Suchfenster**: das Schnellsuche-Fenster ist kompakter und verdeckt weniger Verzeichniseinträge;

![quick-search](./public/changelog/assets/2.1.0/quick-search.webp)

#### Adresseditor

Mit dem Adresseditor lassen sich jetzt nicht nur Verzeichnisse, sondern generell Pfade öffnen.

- **Dateien und Verzeichnisse**: Dateien sowie Verzeichnisse aus dem Adresseditor öffnen;
- **Häufige Pfade**: in einen Modus zum schnellen Öffnen häufig genutzter Pfade wechseln;
- **Vorschläge**: Verzeichniseinträge, exakte Treffer, zuletzt verwendete Pfade, mit Tags versehene Elemente, Benutzerordner und Systemlaufwerke durchsuchen;
- **Tastaturaktionen**: im Editor zurück, vorwärts und nach oben navigieren sowie einen Eintrag im übergeordneten Verzeichnis anzeigen;

![address-editor](./public/changelog/assets/2.1.0/address-editor.webp)

#### Statuscenter

Das Statuscenter ist jetzt eine kompakte Komponente in der Symbolleiste mit übersichtlicheren Vorgangsgruppen.

- **Anzahl aktiver Vorgänge**: die Schaltfläche in der Symbolleiste erweitert sich zu einer pillenförmigen Anzeige mit der Anzahl aktiver Vorgänge;
- **Vorgangsgruppen**: aktive und abgeschlossene Vorgänge sind getrennt; abgeschlossene Vorgänge befinden sich in einem einklappbaren Bereich;
- **Alle abbrechen**: aktive Vorgänge gleichzeitig über die Kopfzeile des Bereichs abbrechen;
- **Vorgangskarten**: Vorgangskarten zeigen deutlichere Typ- und Statusbezeichnungen wie `Kopieren | Erfolg` oder `Archiv | Fehler`;
- **Wiederherstellung der Zwischenablage**: beim Einfügen wird die Zwischenablage geleert, sobald ein Vorgang in die Warteschlange gestellt wird, und bei einem Fehlschlag wiederhergestellt;

![status-center](./public/changelog/assets/2.1.0/status-center.webp)

#### Navigation und Tabs

Die Navigation und das Verhalten der Tabs sind jetzt vorhersehbarer.

- **Laufwerke in der Seitenleiste**: ein Klick auf ein Laufwerk in der Navigationsseitenleiste öffnet es im aktuellen Tab;
- **Aktuelles Verzeichnis**: der aktuelle Abschnitt der Adresse wird deutlicher hervorgehoben; sein Kontextmenü öffnet sich per Rechtsklick auf den letzten Abschnitt;
- **Geschlossene Tabs**: wiederhergestellte Tabs kehren an ihre vorherige Position zurück, behalten umbenannte Pfade und leiten gelöschte Pfade zur Startseite um;
- **Adaptives Layout**: Navigationsschaltflächen der Symbolleiste werden früher eingeklappt, Adressleisten der geteilten Ansicht wechseln in sehr schmalen Bereichen in eine zweite Zeile und kompakte Tabs behalten eine einheitliche Höhe;

![nav-sidebar-drive-current-tab](./public/changelog/assets/2.1.0/nav-sidebar-drive-current-tab.webp)

![current-directory-address-bar](./public/changelog/assets/2.1.0/current-directory-address-bar.webp)

#### Tastenkürzel-Verwaltung

Bei der Bearbeitung von Tastenkürzeln werden Konflikte und Anpassungen jetzt übersichtlicher behandelt.

- **Mehrere Tastenbelegungen**: einer Aktion mehrere Tastenkürzel zuweisen;
- **Belegungen aufheben**: die Zuweisung von Tastenkürzeln aufheben;
- **Konflikt ersetzen**: ein kollidierendes Tastenkürzel direkt über die Konfliktmeldung ersetzen;
- **Menü der Tastenkürzelliste**: Tastenkürzel über ein Kontextmenü in der Tastenkürzelliste verwalten;

![shortcut-editor](./public/changelog/assets/2.1.0/shortcut-editor.webp)

#### Drag-and-drop

Beim Ziehen kann jetzt mit `Alt+Tab` zu einer anderen App gewechselt werden. Dateien lassen sich dadurch aus Sigma File Manager herausziehen, ohne dass der Mauszeiger das Fenster verlassen muss;

### UI-Verbesserungen

- **Auswahlring**: Deckkraft und Versatz des Auswahlrings sowie die Darstellung der Bereichskopfzeile und das Verhalten des Tastaturfokus verbessert;
- **Tab-Leiste**: Darstellung der Tab-Leiste und Lesbarkeit des aktiven Tabs verbessert;
- **Theme-Auswahl**: verbessertes Design der Theme-Auswahl;
- **Schnellzugriff**: Darstellung des Schnellzugriffspanels verfeinert;
- **Startbildschirm**: beim App-Start wird jetzt ein Startbildschirm angezeigt;
- **Sichtbarkeit von Einblendmenüs**: Sichtbarkeit durchscheinender Elemente in Einblendmenüs verbessert;
- **Tooltips**: Tooltips zu weiteren Symbolleistenschaltflächen hinzugefügt;
- **Übersetzungen**: japanische und vietnamesische Texte verbessert und Lokalisierungsstruktur bereinigt;

![selection-ring](./public/changelog/assets/2.1.0/selection-ring.webp)

![tab-bar-styles](./public/changelog/assets/2.1.0/tab-bar-styles.webp)

![narrow-window-layout](./public/changelog/assets/2.1.0/narrow-window-layout.webp)

### Fehlerbehebungen

- **Zugeordnete Laufwerke**: Drag-and-drop aus zugeordneten Netzwerklaufwerken funktioniert wieder;
- **Scrollen mit der Tastatur**: die erste Zeile wird nicht mehr von der fixierten Kopfzeile verdeckt;
- **Einfrieren beim Start**: seltenes, mehrere Minuten langes Einfrieren unter Windows behoben, das durch langsame synchrone Systemaufrufe beim Start und bei Update-Prüfungen verursacht wurde;
- **Archivextraktion**: Unix-Dateimodi beim Extrahieren von Archiven beibehalten;
- **HTTP für Erweiterungen**: Verarbeitung dauerhaft fehlschlagender Nicht-2xx-Antworten wiederhergestellt und Wartezeiten vor erneuten Versuchen abbrechbar gemacht;
- **Befehlspalette**: Schaltfläche der Befehlspalette in der Symbolleiste bei geändertem Tastenkürzel korrigiert;
- **Raster-Bereichsauswahl**: die Bereichsauswahl in der Rasteransicht wählt keine Einträge über den ausgewählten Bereich hinaus mehr aus;
- **Kontextmenüs**: Kontextmenüs für ausgewähltes Element und aktuelles Verzeichnis bleiben nach Aktionsklicks nicht mehr offen;
- **Tastenkürzel-Registrierung**: Fehler bei der Registrierung von Tastenkürzeln nach dem Neuladen eines Fensters behoben;
- **Theme-Anwendung**: ausgewählte Themes werden in allen Fenstern angewendet;
- **Verschieben unter macOS**: Verarbeitung von Verschiebungen zwischen Volumes unter macOS korrigiert und Bundle-Ziele aktiviert;
- **Standard-Dateimanager**: vorherige Windows-Registry-Werte des Standard-Dateimanagers werden jetzt sicherer wiederhergestellt, wenn die Aktivierung fehlschlägt;

![keyboard-scroll-floating-header](./public/changelog/assets/2.1.0/keyboard-scroll-floating-header.webp)

---
## [2.0.0-beta.3] - April 2026

**Zusammenfassung:** Erweiterungssystem mit Marketplace, Dateifreigabe im lokalen Netzwerk, Schnellzugriffsmenü, Zip-Archive, WSL-Laufwerke, Tag-Bearbeitung, verbesserter Schnellansicht und Suche, Verbesserungen der visuellen Effekte sowie zahlreiche UX- und Stabilitätsverbesserungen.

- [Neue Funktionen](#neue-funktionen)
  - [Erweiterungssystem](#erweiterungssystem)
  - [Standard-Dateimanager](#standard-dateimanager)
  - [Freigabe im lokalen Netzwerk](#freigabe-im-lokalen-netzwerk)
  - [Schnellzugriffsmenü](#schnellzugriffsmenü)
  - [Zip-Archive](#zip-archive)
  - [WSL-Laufwerkserkennung](#wsl-laufwerkserkennung)
  - [Tag-Bearbeitung](#tag-bearbeitung)
  - [In-App-Updates](#in-app-updates)
  - [Pfad kopieren](#pfad-kopieren)
  - [Doppelte Tabs schließen](#doppelte-tabs-schließen)
  - [Kontextmenüs für Startseite und Dashboard](#kontextmenüs-für-startseite-und-dashboard)
  - [Mischmodus für visuelle Effekte](#mischmodus-für-visuelle-effekte)
- [Neue Einstellungen](#neue-einstellungen)
- [Neue Tastenkürzel](#neue-tastenkürzel)
- [Neue Sprachen](#neue-sprachen)
- [UX-Verbesserungen](#ux-verbesserungen)
  - [Verbesserungen der Schnellansicht](#verbesserungen-der-schnellansicht)
  - [Verbesserungen der Schnellsuche](#verbesserungen-der-schnellsuche)
  - [Dateioperationen](#dateioperationen)
  - [Visuelle Effekte](#visuelle-effekte)
- [UI-Verbesserungen](#ui-verbesserungen)
- [Fehlerbehebungen](#fehlerbehebungen)

### Neue Funktionen

#### Erweiterungssystem

Vollständiges Erweiterungssystem mit offenem Marketplace.

- **Marketplace**: Erweiterungen aus dem Marketplace durchsuchen, installieren und verwalten;
- **Lokale Installation**: Sie können Erweiterungen aus einem lokalen Ordner installieren;
- **Befehlspalette**: neue Möglichkeit, App- und Erweiterungsbefehle zu aktivieren;
- **Funktionen**: Erweiterungen können lokale und globale Tastenkürzel, Kontextmenüelemente, Einstellungen, ganze Seiten und Befehle registrieren;
- **Versionierung**: Sie können verschiedene Versionen von Erweiterungen installieren und automatische Updates aktivieren;
- **Lokalisierung**: Erweiterungen können Übersetzungen für verschiedene Sprachen bereitstellen;
- **Binärverwaltung**: Erweiterungen können Binärdateien verwenden (ffmpeg, deno, node, yt-dlp, 7z und jede andere existierende Binärdatei);
- **Isolierte Ausführung**: Erweiterungen laufen in isolierten ESM-Sandboxen mit granularen Berechtigungen;

#### Standard-Dateimanager

Sie können SFM jetzt unter Windows als Standard-Dateimanager festlegen (`Einstellungen > Experimentell`). Wenn diese Einstellung aktiviert ist, werden die meisten Systemdateiaktionen an SFM weitergeleitet:

- Datei-Explorer App-Symbol;
- Tastenkürzel `Ctrl+E`;
- Datei im Ordner anzeigen;
- Downloads anzeigen (wenn Sie eine Datei im Browser herunterladen);
- Terminal-Befehle: "start {Pfad}", "code {Pfad}", etc.
- Und mehr;

Native Systemansichten wie „Papierkorb", „Systemsteuerung" und andere tief integrierte Programme werden an den nativen Datei-Explorer delegiert.

#### Freigabe im lokalen Netzwerk

Teilen und streamen Sie Dateien und Verzeichnisse über Ihr lokales Netzwerk direkt aus der App.

Greifen Sie auf die LAN-Freigabe über die Schaltfläche in der Symbolleiste des Navigators oder über das Kontextmenü einer beliebigen Datei oder eines Verzeichnisses zu. Wenn eine Freigabe aktiv ist, werden ein QR-Code und teilbare URLs angezeigt. Zwei Modi sind verfügbar:

- **Streaming**: Dateien und Verzeichnisse auf jedes Gerät in Ihrem Netzwerk über einen Webbrowser streamen;
- **FTP**: Dateien über FTP für den direkten Zugriff aus anderen Apps freigeben. Sie können sowohl Dateien vom und zum Computer von einem anderen Gerät herunterladen als auch hochladen;

#### Schnellzugriffsmenü

Die Schaltfläche „Dashboard" in der Seitenleiste fungiert jetzt als Schnellzugriffsmenü. Wenn Sie darüber fahren, öffnet sich ein Panel mit Ihren Favoriten und markierten Elementen.

Alle Elemente im Panel sind echte Verzeichniseinträge – Sie können Elemente per Drag & Drop verschieben, Kontextmenüs per Rechtsklick öffnen und alle Standard-Dateioperationen durchführen.

Kann deaktiviert werden unter `Einstellungen > Erscheinungsbild > Schnellzugriffspanel beim Überfahren öffnen`.

#### Zip-Archive

Komprimieren und extrahieren Sie Zip-Archive direkt aus dem Aktionsmenü des Dateibrowsers:

- **Extrahieren**: eine `.zip`-Datei in das aktuelle Verzeichnis oder in einen benannten Ordner extrahieren;
- **Komprimieren**: ausgewählte Dateien und Verzeichnisse in ein `.zip`-Archiv komprimieren;

#### WSL-Laufwerkserkennung

Unter Windows erkennt die App jetzt automatisch installierte WSL-Distributionen und zeigt deren Laufwerke im Navigator an, sodass Sie WSL-Dateisysteme nativ durchsuchen können.

#### Tag-Bearbeitung

Sie können jetzt Tag-Namen und -Farben bearbeiten. Öffnen Sie den Tag-Selektor bei einer beliebigen Datei oder einem Verzeichnis, um Tags umzubenennen, ihre Farbe zu ändern oder sie zu löschen.

#### In-App-Updates

Sie können jetzt Updates direkt aus der Update-Benachrichtigung herunterladen und installieren, ohne die App zu verlassen.

#### Pfad kopieren

Option „Pfad kopieren" zum Kontextmenü von Dateien und Verzeichnissen hinzugefügt.

#### Doppelte Tabs schließen

Die Möglichkeit hinzugefügt, doppelte Tabs aus der Tab-Leiste zu schließen, wobei alle Tabs entfernt werden, die auf dasselbe Verzeichnis verweisen.

#### Kontextmenüs für Startseite und Dashboard

Elemente auf der Startseite und dem Dashboard haben jetzt vollständige Kontextmenüs, die der Funktionalität im Navigator entsprechen.

### Neue Einstellungen

- **Startseiten-Medienbanner anzeigen**: Medienbanner der Startseite ein- oder ausblenden (`Einstellungen > Erscheinungsbild > Medienbanner der Startseite`);
- **Tooltip-Verzögerung**: Verzögerung vor dem Erscheinen von Tooltips konfigurieren (`Einstellungen > Erscheinungsbild > Tooltips`);
- **Relative Zeit**: kürzliche Zeitstempel im relativen Format anzeigen, z.B. „vor 5 Min." (`Einstellungen > Allgemein > Datum / Uhrzeit`);
- **Datums- und Zeitformat**: Monatsformat, regionales Format, 12-Stunden-Uhr, Sekunden und Millisekunden konfigurieren (`Einstellungen > Allgemein > Datum / Uhrzeit`);
- **Dialog-Hintergrundunschärfe**: Unschärfeintensität für Dialog-Hintergründe festlegen (`Einstellungen > Erscheinungsbild > Stileinstellungen`);
- **Helligkeits- und Kontrastfilter**: Helligkeits- und Kontraststilfilter für die App-Oberfläche anpassen (`Einstellungen > Erscheinungsbild > Stileinstellungen`);
- **Medienhelligkeit der Überlagerung**: Helligkeit der visuellen Effekte-Überlagerungsmedien anpassen (`Einstellungen > Erscheinungsbild > Visuelle Effekte`);
- **Mischmodus für visuelle Effekte**: Mischmodus für visuelle Effekte anpassen, mit dem Sie wählen können, wie Hintergrundmedien mit der App-Oberfläche verschmelzen (`Einstellungen > Erscheinungsbild > Visuelle Effekte`);
- **Hintergrundvideo pausieren**: Startseiten-Banner und Hintergrundvideo pausieren, wenn die App inaktiv oder minimiert ist (`Einstellungen > Erscheinungsbild > Visuelle Effekte`);
- **Standard-Dateimanager**: Sigma File Manager als Standard-Dateiexplorer unter Windows festlegen (`Einstellungen > Experimentell`);
- **Beim Systemstart starten**: die App automatisch beim Anmelden am System starten (`Einstellungen > Allgemein > Startverhalten`);

### Neue Tastenkürzel

- **Aktuellen Verzeichnispfad kopieren** (`Ctrl+Shift+C`): den Pfad des aktuellen Verzeichnisses in die Zwischenablage kopieren;
- **Aktuelles Verzeichnis neu laden** (`F5`): die Dateiliste des Navigators aktualisieren;
- **Vergrößern / Verkleinern** (`Ctrl+=` / `Ctrl+-`): UI-Zoom vergrößern oder verkleinern;
- **Vollbild** (`F11`): Vollbildmodus umschalten;

### Neue Sprachen

- **Hindi**;
- **Urdu**;

### UX-Verbesserungen

#### Verbesserungen der Schnellansicht

- **Mediennavigation**: zwischen Dateien im aktuellen Verzeichnis navigieren, ohne die Schnellansicht zu schließen;
- **Textdateivorschau**: verbesserte Textdateivorschau mit korrekter Kodierungserkennung, Inline-Bearbeitung und gerendertem Markdown;

#### Verbesserungen der Schnellsuche

- **Alle Eigenschaften**: nach jeder Dateieigenschaft suchen – Name, Größe, Elementanzahl, Geändert, Erstellt, Zugegriffen, Pfad oder MIME-Typ (z.B. `modified: today`, `mime: image`);
- **Größenbereiche**: nach Größe filtern mit Vergleichen und Bereichen (z.B. `size: >=2mb`, `size: 1mb..10mb`);

#### Dateioperationen

- **Sicherheit bei Konfliktlösung**: verbesserte Dateisicherheit im Konfliktlösungsmodal zur Vermeidung versehentlichen Datenverlusts;
- **Einmaliges Einfügen**: kopierte Elemente können nur einmal eingefügt werden, um versehentliches doppeltes Einfügen zu verhindern;
- **Text kopieren**: Kopieren von UI-Text mit `Ctrl+C` erlauben, wenn keine Dateien ausgewählt sind;

#### Visuelle Effekte

- **Hintergrund-Manager**: Hintergrund-Manager zur Einstellungsseite für zentrale Hintergrundanpassung hinzugefügt;
- **Zurücksetzen der Hintergrundeffekte**: Zurücksetzungsschaltfläche in den Hintergrundeffekt-Einstellungen hinzugefügt;

#### Sonstiges

- **App-Größenreduzierung**: App-Bundle-Größe durch Ausschluss hochauflösender integrierter Hintergründe und Verwendung komprimierter Vorschauen im Medienbanner-Editor reduziert;
- **Globale Suche**: Schaltfläche „Einstellungen anzeigen" im Leerzustand anzeigen und Standard-Suchtiefe erhöht;
- **Windows-Verknüpfungen**: `.lnk`-Dateien öffnen jetzt ihr Ziel im Navigator, anstatt extern gestartet zu werden;
- **Dashboard**: verbessertes Layout des Tag-Bereichs;
- **Adressleisten-Kontextmenü**: Kontextmenü zu Adressleisten-Elementen hinzugefügt;
- **Navigator-Kontextmenü**: Kontextmenü beim Klicken auf leere Fläche im Navigator anzeigen;
- **In neuem Tab öffnen**: Verzeichnisse mit mittlerem Mausklick in einem neuen Tab öffnen;
- **Tab-Scrollen**: neu hinzugefügte Tabs automatisch in den sichtbaren Bereich scrollen;
- **Menüfokus**: Menüs geben den Fokus nicht mehr an ihre Auslöserschaltfläche zurück, wenn sie durch Klick außerhalb geschlossen werden;
- **Suche schließen**: globale Suche mit `Escape` schließen;
- **Schnellerer Start**: App-Startgeschwindigkeit durch Vorladen der Einstellungen in Rust leicht verbessert;
- **Benutzerverzeichnisse**: Möglichkeit zum Hinzufügen und Entfernen von Benutzerverzeichnissen auf der Startseite hinzugefügt;
- **Listenlimits**: Limits für häufig verwendete Einträge und Verlaufseinträge zur Leistungsverbesserung verringert;

### UI-Verbesserungen

- **Symbolleisten-Icons**: einheitliche Symbolleisten-Icon-Farben in der gesamten App;
- **Kartenanimationen**: gestaffelte Einblend- und Überblendeffekte für Karten hinzugefügt;
- **Helles Design**: verbesserte Farben und Kontrast des hellen Designs;
- **Startstabilität**: verbesserte visuelle Stabilität beim App-Start zur Reduzierung von Flackern;
- **Benachrichtigungen**: verbessertes Benachrichtigungsdesign für bessere Konsistenz;
- **Tab-Auto-Scroll**: automatisches Scrollen des ausgewählten Tabs in den sichtbaren Bereich beim Öffnen der Navigator-Seite;
- **Stammverzeichnis-Labels**: normalisierte Stammverzeichnis-Labels in Tabs und Informationspanel;
- **Übersetzungen**: verbesserte Übersetzungen in der gesamten App;

### Fehlerbehebungen

- Einfrieren der Oberfläche beim Kopieren oder Verschieben vieler Elemente behoben; Dateioperationsfortschritt zum Statuscenter hinzugefügt;
- Einfrieren der Oberfläche beim Löschen vieler Elemente behoben; Löschfortschritt zum Statuscenter hinzugefügt;
- Kontextmenü im Rasterlayout, das sich nicht für das aktuelle Verzeichnis öffnete, wenn ein anderes Element bereits ein Menü geöffnet hatte, behoben;
- Informationspanel, das nicht alle Informationen für das aktuelle Verzeichnis anzeigte, behoben;
- App-Tastenkürzel, die im Schnellansichtsfenster statt nur im Hauptfenster registriert wurden, behoben;
- Dateien, die aus Webbrowsern gezogen wurden und nicht verarbeitet wurden, behoben;
- Dateinamen aus externen URL-Drops, die keine gültigen Segmente beibehielten, behoben;
- Verschiebbares Startseiten-Banner behoben;
- Systemicon-Cache, der nicht nach Dateipfad indiziert war und falsche Icons verursachte, behoben;
- Unzugängliche Windows-Stammeinträge, die im Navigator angezeigt wurden, behoben;
- Benutzerdefinierte Tastenkürzel, die bei manchen Tastaturlayouts nicht erkannt wurden, behoben;
- SSHFS-Verbindungen unter Linux behoben;
- Adressleiste, die beim Klick auf Brotkrümel doppelte Verlaufseinträge erstellte, behoben;
- Globale Suchergebnisse, die nicht auf Tastaturnavigation reagierten, behoben;
- Globale Suchergebnisse, die sich beim Klicken nicht öffneten, behoben;
- Globaler Suchstatus, der nach inkrementeller Indexierung nicht synchronisiert wurde, behoben;
- Ausgehender Datei-Drag-and-Drop, der in einigen Anwendungen nicht funktionierte, behoben;
- Inkonsistentes Tastenkürzel-Badge-Design in der gesamten App behoben;
- Navigator-Spaltensichtbarkeit in schmalen Bereichen behoben;

---

## [2.0.0-beta.2] - February 2026

**Zusammenfassung:** Globale Tastenkürzel, neue Einstellungen, neue Funktionen, verbesserte Dateifilterung, verbesserte Adressleiste, Verbesserungen des Startseiten-Banners und Fehlerbehebungen.

### Globale Tastenkürzel

Sie können jetzt Tastenkürzel verwenden, um mit der App zu interagieren, auch wenn sie nicht im Fokus ist.

Hinzugefügte Tastenkürzel:

- `Win+Shift+E` zum Anzeigen und Fokussieren des App-Fensters;

### Neue Einstellungen

Einstellung hinzugefügt, um zu wählen, was passiert, wenn der letzte Tab geschlossen wird.

![Einstellung letzten Tab schließen](./public/changelog/assets/beta-2/setting-close-last-tab.png)

### Neue Funktionen

Neue Funktionen als frühe Vorschau hinzugefügt:

- Netzwerkorte: ermöglicht das Verbinden eines Netzwerkorts (SSHFS (SSH) / NFS / SMB / CIFS);
- [Linux] Laufwerke einbinden: ermöglicht das Aushängen von Orten;

### Dateifilter

Der Dateifilter wurde verbessert:
- Beim Verzeichniswechsel wird er jetzt automatisch geleert und geschlossen;
- Die Funktion „Filtern beim Tippen" aktiviert sich im ausgewählten Bereich, nicht im ersten;

### Adressleiste

- Verbessertes Design und Autovervollständigungslogik;
- Die Pfadtrenner sind jetzt Dropdown-Menüs, die eine schnelle Navigation zu jedem übergeordneten Verzeichnis ermöglichen;

![Trenner-Menüs](./public/changelog/assets/beta-2/divider-menus.png)

### Startseiten-Banner / Hintergrundeffekte

- Verbessertes Design des Medienbanner-Editors:
  - Das Optionsmenü des Medienbanners öffnet sich jetzt nach unten, um die Ansicht nicht zu verdecken;
  - Sie können jetzt außerhalb klicken, um den Hintergrundpositionseditor zu schließen;
  - URL-Eingabe über benutzerdefinierte Hintergründe verschoben;
- Benutzerdefinierte Bilder/Videos können in visuellen Hintergrundeffekten verwendet werden;
- Einige Standard-Medienbanner-Bilder entfernt;
- Neues Bannerbild „Exile by Aleksey Hoffman" hinzugefügt;

### UX-Verbesserungen

- App stellt die vorherige Fensterposition beim Start wieder her;
- Der aktuelle Tab kann jetzt mit dem Tastenkürzel `Ctrl+W` oder mittlerem Mausklick geschlossen werden;
- Datei-Icon-Größe in der Rasteransicht erhöht;

### Fehlerbehebungen

- Verschieben von Dateien zwischen Tabs, das sie manchmal an den falschen Ort verschob, behoben;
- Navigator, der manchmal falsche System-Icons für Verzeichnisse anzeigte, behoben;
- Erstellung mehrerer App- und Tray-Instanzen behoben;
- Shell-Erweiterungsmenü, das Daten periodisch neu abrief und die Liste ständig nach oben scrollte, behoben;

## [2.0.0-beta.1] - February 2026

**Zusammenfassung:** Wichtige Verbesserungen der Benutzerfreundlichkeit und des Designs, einschließlich Tastaturnavigation, neuer Tastenkürzel, Öffnen im Terminal, automatischer Verzeichnisaktualisierung, Drag & Drop sowie verbesserter Suche und Listenansichten.

### Tastaturnavigation

Navigieren Sie durch Dateien mit der Tastatur mit voller Unterstützung für Raster- und Listenlayouts sowie geteilte Ansicht.

- Pfeiltasten für räumliche Navigation in der Rasteransicht und sequentielle Navigation in der Listenansicht;
- Enter zum Öffnen des ausgewählten Verzeichnisses oder der Datei, Backspace zum Zurücknavigieren;
- Ctrl+Left / Ctrl+Right zum Wechseln des Fokus zwischen den Bereichen der geteilten Ansicht;
- Ctrl+T zum Öffnen des aktuellen Verzeichnisses in einem neuen Tab;
- Alle Navigations-Tastenkürzel sind konfigurierbar unter Einstellungen > Tastenkürzel;

### Automatische Verzeichnisaktualisierung

Die Navigatoransicht wird automatisch aktualisiert, wenn Dateien im aktuellen Verzeichnis erstellt, gelöscht, umbenannt oder geändert werden.

- Dateigrößen werden automatisch aktualisiert, wenn sie von externen Anwendungen geändert werden;
- Effiziente Dateisystemüberwachung mit Debouncing zur Vermeidung übermäßiger Aktualisierungen;
- Intelligente differenzbasierte Aktualisierungen ändern nur betroffene Elemente und erhalten Scrollposition und Auswahl;

### Drag & Drop

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/beta-1/drag-and-drop.mp4"></video>

Sie können jetzt Dateien und Ordner per Drag & Drop kopieren/verschieben. Ziehen Sie zwischen Bereichen, aus oder in Suchergebnislisten, aus oder in externe Anwendungen.

### Kopierkonflikte

Modales Fenster zur einfachen Kopier-/Verschiebekonfliktlösung hinzugefügt.

### Automatische Updates

Automatische Update-Prüfung hinzugefügt (kann in den Einstellungen gesteuert werden).

### Startseiten-Medienbanner-Editor

Editor zur Anpassung des Startseiten-Banners hinzugefügt. Sie können jetzt benutzerdefinierte Bilder und Videos hochladen (sowohl lokale als auch Remote-URL-Dateien werden unterstützt).

### Verbesserungen der Listenansicht

- Verbessertes Design und kleine Ärgernisse behoben;
- Spalten-Sichtbarkeitsanpassung hinzugefügt: wählen Sie, welche Spalten angezeigt werden;
- Spaltensortierung hinzugefügt: klicken Sie auf Spaltenüberschriften, um Einträge zu sortieren;
- Standardlayout des Navigators auf Listenansicht geändert;

### Verbesserungen der globalen Suche

- Aktualisiertes Layout und Design mit Drag-and-Drop-Unterstützung;
- Suche ist jetzt verfügbar, während Laufwerke noch indexiert werden;

### Im Terminal öffnen

Öffnen Sie Verzeichnisse direkt aus dem Kontextmenü in Ihrem bevorzugten Terminal.

- Automatische Erkennung installierter Terminals unter Windows, macOS und Linux;
- Windows Terminal zeigt alle konfigurierten Shell-Profile mit Programm-Icons;
- Linux-Standardterminal wird automatisch erkannt und zuerst angezeigt;
- Enthält normale und Administrator-/erhöhte Modi;
- Standard-Tastenkürzel: Alt+T;

### Lokalisierung

- Slowenische Sprache hinzugefügt (Dank an: @anderlli0053);

### UI- / UX-Verbesserungen

- Schriftartauswahl hinzugefügt: wählen Sie die UI-Schriftart aus installierten Systemschriftarten;
- Menü „Neu erstellen" zum schnellen Erstellen von Dateien oder Verzeichnissen hinzugefügt;
- Leerer Zustand wird beim Navigieren zu leeren Verzeichnissen angezeigt;
- Statusleiste zeigt Gesamtelemente mit versteckter Anzahl, wenn die Liste gefiltert ist;
- Neu erstellte, kopierte und verschobene Elemente werden automatisch in den sichtbaren Bereich gescrollt;
- Zwischenablage-Symbolleiste wird einmal unter den Bereichen angezeigt statt in jedem Bereich;
- Vereinfachtes Design des Umbenennen-Modals;
- Responsive Symbolleisten-Icons, die bei kleinen Fenstergrößen in ein Dropdown-Menü zusammenklappen;
- Leerer Tab „Navigation" aus den Einstellungen entfernt;
- Umbenennen eines Verzeichnisses aktualisiert jetzt seinen Pfad in allen Tabs, Arbeitsbereichen, Favoriten, Tags, Verlauf und häufig verwendeten Elementen;
- Löschen einer Datei oder eines Verzeichnisses entfernt es jetzt aus allen gespeicherten Listen und navigiert betroffene Tabs zur Startseite;
- Nicht existierende Pfade in Favoriten, Tags, Verlauf und häufig verwendeten Elementen werden jetzt beim Start automatisch bereinigt;

### Fehlerbehebungen

- Status der globalen Suchindexierung, der sich nicht in Echtzeit aktualisierte, behoben;
- Bereich der geteilten Ansicht, der sich nicht aktualisierte, wenn sein Verzeichnis vom anderen Bereich gelöscht oder umbenannt wurde, behoben;
- Tabs, die mit einem Fehler geladen wurden, wenn ihr gespeicherter Pfad nicht mehr existiert, behoben;
- System-Icons, die dasselbe Icon für alle Dateien desselben Typs anstelle eindeutiger Icons pro Datei anzeigten, behoben;
- Tastenkürzel, die im zweiten Bereich der geteilten Ansicht nicht funktionierten, behoben;
- Tastenkürzel, die nach Seitennavigation nicht mehr funktionierten, behoben;
- Speicherleck durch Filter-Keydown-Listener, die beim Unmount nicht bereinigt wurden, behoben;
- Linux: Unterstützung für die Ermittlung der Standardanwendung im „Öffnen mit"-Menü hinzugefügt;

---

## [2.0.0-alpha.6] - January 2026

**Zusammenfassung:** Neuigkeiten-Fenster, Schnellansicht, Kontextmenü-Verbesserungen und neue Einstellungen.

### Neuigkeiten-Fenster

Ein Änderungsprotokoll-Fenster, das neue Funktionen und Verbesserungen für jede Version anzeigt.

- Erscheint automatisch nach Updates (kann deaktiviert werden);
- Durch alle Versionen blättern;
- Detaillierte Beschreibungen und Screenshots für jede Funktion;

### Schnellansicht

Dateien ohne vollständiges Öffnen mit einem leichtgewichtigen Vorschaufenster vorschauen.

- Drücken Sie `Space` oder die Option „Schnellansicht" im Kontextmenü, um Dateien schnell anzuzeigen;
- Sofort schließen mit `Space` oder `Escape`.
- Unterstützt Bilder, Videos, Audio, Textdateien, PDFs und mehr;

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/alpha-6/quick-view.mp4"></video>

### Verzeichnisgrößenberechnung

- Die Größe von Verzeichnissen wird jetzt automatisch berechnet;
- Sie können die Gesamtgröße aller Verzeichnisse, einschließlich aller Unterverzeichnisse und Dateien, sehen, sobald Sie ein beliebiges Verzeichnis öffnen;

![Öffnen mit](./public/changelog/assets/alpha-6/size.png)

### Neue Kontextmenü-Optionen

#### Öffnen mit

- Wählen Sie, mit welcher Anwendung eine Datei geöffnet werden soll;
- Richten Sie benutzerdefinierte Vorlagen ein, um Dateien in Anwendungen mit Flags zu öffnen;
- Alle kompatiblen Anwendungen für jeden Dateityp anzeigen;
- Standardanwendungen für bestimmte Dateitypen festlegen;

![Öffnen mit](./public/changelog/assets/alpha-6/open-with.png)

#### Shell-Erweiterungen

- Zugriff auf Windows-Shell-Kontextmenüelemente;
- Zugriff auf Shell-Erweiterungen von Drittanbietern (7-Zip, Git, etc.);

![Shell-Erweiterungen](./public/changelog/assets/alpha-6/shell-extensions.png)

### Neue Einstellungen

#### Laufwerkserkennung

- Fokussiert die App, wenn Wechseldatenträger angeschlossen werden (kann deaktiviert werden);
- Steuern Sie das automatische Öffnungsverhalten des Windows-Explorers für Wechseldatenträger;

#### Filtern beim Tippen

Beginnen Sie an beliebiger Stelle im Navigator zu tippen, um Elemente im aktuellen Verzeichnis sofort zu filtern;

#### Tastenkürzel für Einstellungssuche

Neues Tastenkürzel für schnellen Zugriff auf die Einstellungssuche;

#### Benutzerstatistik-Daten

- Statistik-Einstellungsbereich hinzugefügt;
- Auf der Dashboard-Seite können Sie Verlauf, Favoriten und häufig verwendete Elemente anzeigen, navigieren und löschen;

### Verbesserungen der Suche

Verbesserte globale Suche mit einem hybriden indexiert + direkt Suchsystem für zuverlässigere und aktuellere Ergebnisse.

- Suchen dauern jetzt konsistent weniger als 1 Sekunde (~1 TB vollständig gefülltes Laufwerk), unabhängig davon, wo sich die Dateien auf Ihren Laufwerken befinden;
- Wenn Sie in Ihren „Prioritätspfaden" (die Sie häufig öffnen) suchen, erhalten Sie Ergebnisse sofort und die Dateien werden gefunden, auch wenn sie gerade erst erstellt und noch nicht indexiert wurden.

#### Prioritätspfade umfassen:
- Benutzerverzeichnisse: Downloads, Dokumente, Desktop, Bilder, Videos, Musik;
- Favoriten;
- Kürzlich geöffnet;
- Häufig verwendet;
- Markiert;

---

## [2.0.0-alpha.5] - January 2026

**Zusammenfassung:** Dateioperationen, globale Suche und Tastenkürzel-Anpassung.

### Globale Suche

Leistungsstarke Volllaufwerksuche, die Dateien auf allen Ihren Laufwerken indexiert und durchsucht. Mit unscharfer Suche zum Finden von Dateien auch bei Tippfehlern, automatischer periodischer Neuindexierung, Prioritätsindexierung für häufig verwendete Verzeichnisse und optionalem parallelen Scannen für schnellere Indexierung.

![Globale Suche](./public/changelog/assets/alpha-5/search.png)

### Dateioperationen

Vollständige Unterstützung von Dateioperationen mit Kopieren, Verschieben und Löschen einschließlich Fortschrittsverfolgung. Enthält auch das direkte Umbenennen von Dateien und Ordnern.

### Tastenkürzel-Editor

Passen Sie alle Tastenkürzel in der App an. Aktuelle Zuweisungen anzeigen, Konflikte erkennen und auf Standardwerte zurücksetzen.

### Navigator-Verbesserungen

Option zum Anzeigen nativer System-Icons für Dateien und Verzeichnisse anstelle minimalistischer Glyphen hinzugefügt. Navigations-Tabs der Einstellungen bleiben jetzt beim Scrollen oben auf der Seite fixiert.

---

## [2.0.0-alpha.4] - January 2026

**Zusammenfassung:** Startseite, visuelle Effekte und Benutzeranpassungsoptionen.

### Startseite

Eine schöne Startseite mit einem animierten Medienbanner, Laufwerksliste und Schnellzugriff auf gängige Benutzerverzeichnisse wie Dokumente, Downloads, Bilder und mehr.

### Visuelle Effekte

Anpassbarer Bereich für visuelle Effekte in den Einstellungen, der Unschärfe-, Opazitäts- und Rauscheffekte zum App-Hintergrund hinzufügt. Unterstützt verschiedene Einstellungen für jede Seite.

### Benutzerverzeichnis-Editor

Passen Sie Ihre Benutzerverzeichnis-Karten mit benutzerdefinierten Titeln, Icons und Pfaden an. Personalisieren Sie, wie Ihre Schnellzugriffs-Verzeichnisse auf der Startseite erscheinen.

### Bannerposition-Editor

Feinabstimmung der Position Ihrer Startseiten-Banner-Hintergründe. Zoom, horizontale und vertikale Positionierung für den perfekten Look anpassen.

### Verbesserungen der Einstellungen

- Einstellungssuche funktioniert jetzt in jeder Sprache, nicht nur in der aktuellen;
- Die App stellt den zuletzt besuchten Einstellungs-Tab beim Neuladen wieder her, anstatt immer den ersten zu öffnen;

---

## [2.0.0-alpha.3] - December 2025

**Zusammenfassung:** Navigatoransicht mit Tabs, Arbeitsbereichen und einem neuen Designsystem.

### Navigatoransicht

Das zentrale Dateibrowser-Erlebnis mit einem modernen Tab-System mit Arbeitsbereichsunterstützung, einem neuen Fenstersymbolleisten-Design mit integrierten Steuerelementen und Doppelbereichsnavigation für effizientes Dateimanagement.

### Video-Miniaturansichten

Vorschau-Miniaturansichten für Videodateien im Navigator hinzugefügt.

### Migration des Designsystems

Die App wurde von Vuetify zu Sigma-UI migriert für ein großzügigeres, moderneres Design mit verbesserter Codequalität.

---

## [2.0.0-alpha.1] - January 2024

**Zusammenfassung:** Vollständige Neuentwicklung mit modernen Technologien.

### Tauri-Migration

Sigma File Manager v2 wurde von Grund auf mit Vue 3 Composition API, TypeScript und Tauri v2 neu aufgebaut. Die Installationsgröße der App wurde von 153 MB auf nur 4 MB unter Windows reduziert. Die installierte App-Größe wurde von 419 MB auf 12 MB reduziert.

### Anpassbare Bereiche

Funktion für anpassbare Bereiche hinzugefügt, mit der Sie die Navigatoransicht halbieren und mit 2 Verzeichnissen nebeneinander arbeiten können.

### Erste Funktionen

Grundlegende Dateinavigation mit Verzeichnisliste, Fensterverwaltung mit Minimieren-, Maximieren- und Schließen-Steuerelementen sowie eine anfängliche Einstellungsseiten-Struktur.
