# Benutzeroberfläche

Der Aufbau des Editors sowie die Befehle und Tasten der täglichen Arbeit. Neue Benutzer beginnen mit dem [Tutorial](tutorial.md).

Der Editor ist wie EPLAN aufgebaut: ein **Menüband** mit der Registerkarte Datei
(Backstage-Ansicht: Start, Neu, Öffnen, Speichern, Import, Export, Drucken, Einstellungen) und
den Registerkarten *Start*, *Einfügen*, *Bearbeiten*, *Ansicht*, *Betriebsmittel*,
*Verbindungen*, *Projektdaten*, *Werkzeuge*, *Stammdaten*, *Plugins* und *Hilfe*, dazu
die Kontextregisterkarten *Layoutbereich* (Schaltschrankaufbau) und *Verdrahtung*
(Assistenten); eine **Schnellzugriffsleiste** darüber (Speichern, Rückgängig-Liste,
Seitenwechsel, Arbeitsbereich, Befehlssuche), unter Windows und Linux die Titelleiste
des Hauptfensters: Ziehen verschiebt das Fenster, ein Doppelklick maximiert es,
Minimieren, Maximieren und Schließen stehen an ihrem rechten Ende und die Ränder des
Fensters ändern seine Größe (*Einstellungen › Erscheinungsbild › Titelleiste des Systems
verwenden* gibt dem Fenster die Titelleiste des Systems zurück; die Befehlszeilenoption
`--system-title-bar` startet den Editor mit ihr und schaltet die Einstellung ein; mit
einem Intel-Grafiktreiber bis Build 20.19, etwa dem der HD Graphics 4400 und 4600, behält
das Fenster sie immer, da diese Treiber ein Fenster ohne sie gegen den Mauszeiger
verschoben zeichnen); andockbare **Fenster** für die Seite, die
Navigatoren, das Einfügezentrum, die Eigenschaften, die Meldungen und jedes Werkzeug;
eine **Statusleiste** mit Position, Raster, Ebene, Zoom, Sprache, Prüfergebnissen und den
Meldungen der Sitzung.

| Aktion | Wie |
| --- | --- |
| Beliebigen Befehl finden | `Strg+Umschalt+P` / `F3` oder das Suchfeld der Schnellzugriffsleiste: jeder Befehl des Editors und der Plugins nach Name, Tooltip oder Ort sowie die Einträge der festen Menüs (*Ausrichten: Linke Kanten*, *Neues Deckblatt*, …); ein Menübefehl (*Ausrichten*, *Fenster*, *Rastergröße*, …) öffnet sein Menü in einem kleinen Fenster |
| Projekt teilen | *Datei › Freigabelink kopieren* kopiert eine Adresse des Web-Editors, die das ganze Projekt komprimiert nach `#project=` enthält: Wer sie öffnet, sieht das Projekt im Browser. Nichts wird hochgeladen, denn der Teil nach `#` verlässt den Browser nie; der Desktop-Editor öffnet einen solchen Link, der ihm als Argument übergeben wird. Kleine Projekte passen in einen Chat oder einen Forenbeitrag, die Meldung nennt die Länge des Links (Befehl `share_link`) |
| Zugriffstasten | `Alt` (oder `F10`) zeigt einen Buchstaben unter jeder Registerkarte, ein zweiter Buchstabe (an der Ecke einer Schaltfläche) führt einen Befehl aus; `Esc` geht zurück |
| Symbol platzieren | *Einfügen › Einfügezentrum* (`Einfg`): Suche (`*` und `?` als Platzhalter), Favoriten, zuletzt verwendet, Symbole, Makros, Betriebsmittel aus Artikeln, nicht platzierte Funktionen; anklicken, dann in die Seite klicken, oder in die Seite ziehen, um es einmal zu platzieren und das Werkzeug zu behalten; `R` drehen, `M` spiegeln, `Esc` beenden |
| Leitungen zeichnen | `W` (*Einfügen › Leitung*), Anfangs- und Eckpunkte anklicken, endet automatisch an einem Anschlusspunkt; `Leertaste` wechselt die Ecke, `Eingabe` oder ein Doppelklick beendet die Leitung |
| Zeichenwerkzeuge | Leitung, Text, Grafik, Bemaßung, Verbindungs- und Kabeldefinitionen bleiben für das nächste Element aktiv; `Esc` oder ein Rechtsklick beendet das Werkzeug. Die Statusleiste zeigt den Hinweis des Werkzeugs mit den aktuellen Tasten |
| Auswählen / verschieben | Klick, `Umschalt`+Klick, Ziehen auf freier Fläche für die Fensterauswahl (von links nach rechts: die Elemente darin; von rechts nach links, gestrichelt: die Elemente, die es berührt), Elemente ziehen zum Verschieben; während des Ziehens im Schaltplan oder im Schaltschrankaufbau dreht ein Rechtsklick um 90° im Uhrzeigersinn und `Umschalt`+Rechtsklick um 90° gegen den Uhrzeigersinn. Die Pfeiltasten verschieben um einen Rasterschritt; Rechtsklick für die Befehle der Auswahl. Freigegebene, erzeugte und gesperrte Seiten lassen sich auswählen und kopieren, nicht ändern |
| Eigenschaften bearbeiten | Fenster *Eigenschaften* mit den Registerkarten *Betriebsmittel*, *Darstellung*, *Artikel*, *Eigenschaften*, *Verbindungen*; `F2` oder ein Doppelklick hebt das Fenster hervor oder zeigt die Eigenschaften in einem Fenster neben dem Mauszeiger, wenn das Fenster ausgeblendet ist; mehrere Symbole: ihre gemeinsamen Felder. *Gehört zum Betriebsmittel* verschiebt die Funktion zu einem anderen Betriebsmittel, wenn `Eingabe` gedrückt oder das Feld verlassen wird (`Esc` stellt wieder her); *Betriebsmittel umbenennen* benennt das ganze Betriebsmittel um |
| Seitenstruktur | *Start › Seiteneigenschaften* (oder Rechtsklick auf eine Seite): Funktion (`=`) und Ort (`+`) sowie die Dokumentart (`&`), sobald die Strukturkennzeichenverwaltung sie verwendet; *Start › Seiten nach Kennzeichnung sortieren* ordnet die Seiten danach |
| Strukturkasten | *Einfügen › Strukturkasten*: zwei Ecken anklicken, dann im Fenster *Eigenschaften* die Funktion (`=`) und / oder den Ort (`+`) des Bereichs einstellen (leer = geerbt), dazu die Ecke der Kennzeichen, den Textversatz und den Umriss; den Kasten an seinem Umriss greifen, um ihn zu verschieben |
| Ungespeicherte Änderungen | ein neues oder geöffnetes Projekt (auch aus der Liste der zuletzt geöffneten, einer Vorlage, der Projektdatenbank, dem Vault oder vom Projektserver) und das Schließen des Fensters fragen zuerst: *Speichern* speichert und fährt dann fort, *Änderungen verwerfen*, *Abbrechen*; ungespeicherte Änderungen bleiben ungespeichert (`*`), wenn die App erneut gestartet wird |
| Seite löschen | *Start › Seite löschen* (oder Rechtsklick auf eine Seite) fragt zuerst, wenn die Seite nicht leer ist; freigegebene Seiten und Seiten, die ein anderer Benutzer gesperrt hat, können nicht gelöscht werden; Rückgängig bringt eine Seite zurück |
| Seitenregisterkarten | die zuletzt geöffneten Seiten sind Registerkarten über der Seite (lange Namen enden auf `…`, der ganze Name und die Beschreibung beim Überfahren); `Strg+Tab` / `Strg+Umschalt+Tab` wechseln, `Strg+W`, das Kreuz der aktuellen Registerkarte oder ein Mittelklick schließt eine Registerkarte |
| Kabel | *Verbindungen › Kabel*; Leitungen auswählen › *Kabel zuweisen*; einzelne Leitung: Kabel und Ader |
| Verbindungsnummern | *Verbindungen › Leitungsnummerierung…*; einzelne Leitung: eine Nummer eintragen (die automatische Nummerierung behält sie bei) |
| Makros | Elemente auswählen, Rechtsklick › *Auswahl als Makro speichern…*; aus dem Einfügezentrum oder mit *Einfügen › Makro…* platzieren |
| Konfigurator | *Projektdaten › Konfigurator*: Optionen, Regeln mit Seitenmakros, *Seiten erzeugen* |
| Massenänderungen | *Projektdaten › In Tabelle bearbeiten* (oder die Tabellenschaltfläche eines Navigators): Betriebsmittel, Verbindungen, Klemmen, Kabel, Steckerpins, SPS-Punkte, Seiten, Artikel und die Ergebnisse der Prüfung; filtern, bearbeiten, füllen, suchen und ersetzen, CSV |
| Projektprüfung | Fenster *Meldungen* (`F4`): sortierbare Tabelle der Meldungen; ein Klick zeigt das Objekt, ein Rechtsklick akzeptiert, ändert die Stufe oder schaltet die Prüfung ab |
| Gehäuseklimatisierung | Schaltschrankaufbau: das Gehäuse auswählen › *Klimatisierung (IEC 60890)* |
| Klemmenleisten / SPS | *Betriebsmittel › Klemmenleisten* / *Betriebsmittel › SPS-Übersicht* |
| Stecker | Pins aus der Symbolgruppe *Stecker* platzieren; *Betriebsmittel › Stecker* für die Pinreihenfolge und beide Seiten |
| Revisionen | *Projektdaten › Revisionen*: Revisionen anlegen (und freigeben), Genehmigungsablauf, Seiten sperren / entsperren, Änderungen ansehen |
| Vergleichen | *Projektdaten › Vergleichen und Baselines*: Baselines anlegen, vergleichen, Unterschiede übernehmen |
| Kommentare | Arbeitsbereich oder Navigator *Kommentare*, *Einfügen › Kommentar* und *Einfügen › Markierung* (Redline / Greenline) |
| Einstellungen | *Datei › Einstellungen*: Projekteinstellungen (Leitungsnummerierung, Querverweise, Prüfungen, Beschriftung, Einstellungsschema) und Benutzereinstellungen (Erscheinungsbild, Skalierung der Oberfläche, Sprache, 3D-Ansicht von der Grafikkarte gezeichnet, Deckkraft der Wände, Öffnungswinkel der Tür, Drehrichtung und Schaltflächenleiste der 3D-Ansicht, Bildzeit und Bilder pro Sekunde in der Titelleiste, was beim Start geöffnet wird, Tasten und Gesten, Menüband, Server) in einem Dialog; *Erscheinungsbild › Fadenkreuz des Schaltplans* verlängert das Fadenkreuz beim Platzieren bis zu den Rändern der Zeichenfläche |
| Einstellungsschema | *Projektdaten › Einstellungen exportieren… / Einstellungen importieren…*: Leitungsnummerierung, Potenziale, Leitungsvorgaben und -farben, Beschriftung, Schlauchvorgaben, Querverweise, Prüfschema und Ebenen des Projekts als eine Datei für andere Projekte (Werkzeuge `export_settings`, `import_settings`); der Ebenen-Bereich exportiert und importiert die Ebenen allein |
| Fenster | die Registerkarte eines beliebigen Fensters (Seite, Navigatoren, Einfügezentrum, Eigenschaften, Meldungen, Werkzeuge) neben, über oder unter ein anderes oder zwischen dessen Registerkarten ziehen; Werkzeuge (Berichte, Kabel, Revisionen, Artikel, …) öffnen sich als schwebende Fenster, *Andocken* in einem Fenster setzt es in den Arbeitsbereich, und das Fenstermenü (`⋯`) dockt ein angedocktes Fenster wieder ab, setzt es neben seine Registerkarten (*Rechts teilen*, *Unten teilen*) oder schließt es (die Wahl wird gemerkt); die Seite kann nicht geschlossen werden (ein Klick auf eine Seite bringt sie zurück), Navigatoren haben kein Kreuz auf ihrer Registerkarte; eine Registerkartenleiste, die für ihre Titel zu schmal ist, zeigt Symbole und eine Liste aller ihrer Registerkarten (der Pfeil neben dem Fenstermenü); *Ansicht › Fenster* blendet jedes ein oder aus, nach Bereich, und *Anordnung der Fenster zurücksetzen* setzt die Fenster des aktuellen Arbeitsbereichs an ihre Plätze zurück; schwebende Fenster und die Andock-Wahl gehören zu ihrem Arbeitsbereich; `F6` wechselt zwischen den Fenstern |
| Mehrere Monitore | Fenstermenü (`⋯`) › *In neuem Programmfenster öffnen* zeigt ein Fenster in einem eigenen Programmfenster, das auf einen anderen Monitor verschoben, maximiert oder im Vollbild gezeigt wird (`F11`, *Ansicht › Vollbild*); *In Programmfenster verschieben* und *Zurück ins Hauptfenster* verschieben es weiter, seine Registerkarten werden wie im Hauptfenster geteilt und gezogen; *Ansicht › 3D-Ansicht in neuem Programmfenster* macht das für die 3D-Ansicht des Schaltschrankaufbaus, *Seite neben der 3D-Ansicht* zeigt beide nebeneinander auf einem Monitor; die Seite bleibt mit dem Menüband im Hauptfenster, die Tasten der Befehle wirken in jedem Programmfenster und *In der 3D-Ansicht anzeigen* geht zur 3D-Ansicht, wo sie ist; das Schließen eines Programmfensters setzt seine Fenster wieder ins Hauptfenster; die Programmfenster gehören zu ihrem Arbeitsbereich und öffnen sich, wo sie waren (auch in gespeicherten Arbeitsbereichen und beim nächsten Start: auf demselben Monitor, in ihrer Größe, maximiert oder im Vollbild, auch auf Monitoren mit anderer Skalierung), *Ansicht › Programmfenster einsammeln* holt sie zurück, nachdem ein Monitor getrennt wurde; im Browser sind sie Fenster innerhalb der Seite |
| Querauswahl | *Ansicht › Querauswahl-Modus* (`Ctrl+Shift+X`) hält die Markierungen von Schaltplan, Schaltschrankaufbau und seiner 3D-Ansicht gleich, in beide Richtungen und in jedem Programmfenster: ein Betriebsmittel, eine Klemme, eine Leitung oder ein Kabel, auf der Seite markiert, wird im Aufbau markiert, eines im Aufbau oder in der 3D-Ansicht gewählt auf der Seite (auf der gezeigten Seite, wenn es dort ist, sonst auf der Seite seiner Hauptfunktion); *In der 3D-Ansicht anzeigen* (`Ctrl+Shift+D`) und *Im Schaltschrankaufbau anzeigen* führen von der Seite in den Aufbau, *Im Schaltplan anzeigen* (`Ctrl+Shift+E`, *Layoutbereich › Ansicht* und das Rechtsklickmenü des Aufbaus) zurück; Ctrl + Klick oder ein Doppelklick auf einen Querverweis einer Spule oder eines Kontakts markiert den Kontakt oder die Spule auf der Seite, die er nennt; *Einstellungen › Tasten und Gesten › Maus*: ein Doppelklick auf ein Betriebsmittel, ein Kabel oder eine Leitung öffnet seine Eigenschaften oder zeigt es in der anderen Ansicht; was eine Ansicht löscht, ist in den anderen nicht mehr markiert; *Vollständig löschen* (`Ctrl+Delete`, *Start › Bearbeiten* und die Kontextmenüs des Aufbaus und der 3D-Ansicht) löscht die markierten Betriebsmittel aus dem ganzen Projekt: ihre Funktionen auf allen Seiten, ihre Plätze im Aufbau und ihre Betriebsmitteldaten (eine markierte Klemme allein) |
| Arbeitsbereiche | *Ansicht › Arbeitsbereiche* oder die Auswahl in der Schnellzugriffsleiste: *Schaltplan*, *Schaltschrankaufbau*, *Verdrahtung*, *Montage*, *Kommentare*, *Vorplanung*, *Simulation*, jeder mit seiner eigenen Anordnung der Fenster; *Arbeitsbereich speichern…* hält die Anordnung und das Menüband unter einem Namen fest (von der App gespeichert) |
| Menüband | Gruppen, die nicht in das Fenster passen, klappen von rechts zu einer Schaltfläche mit ihren Befehlen zusammen; ein Doppelklick auf eine Registerkarte oder der Pfeil rechts minimiert es; *Datei › Einstellungen › Menüband* blendet Gruppen aus, fügt eigene Befehlsgruppen hinzu und exportiert / importiert sie |
| Tasten und Gesten | *Datei › Einstellungen › Tasten und Gesten*, vier Abschnitte. *Tastenkürzel*: die Tasten jedes Befehls aufzeichnen, löschen oder zurücksetzen (auch Entf und die Pfeiltasten der Seite sowie die Tasten, die durch die 3D-Ansicht bewegen); nach Registerkarte des Menübands gruppiert, ein Filter durchsucht alle Gruppen; Konflikte werden dort gezeigt, wo beide Tasten wirken (die Seite, der Schaltschrankaufbau), die Tasten werden von der App gespeichert und in den Tooltips, den Hinweisen und der Hilfe gezeigt; `Esc` und die Tasten der Zwischenablage bleiben fest. *Zusatztasten*: Umschalt, Strg, Alt oder aus für das Hinzufügen zur Auswahl, das Öffnen des Links eines Textes, das Greifen eines einzelnen Elements einer Baugruppe, das Umkehren von *Verbindungen halten* für eine Verschiebung, das Zurückdrehen beim Verschieben, das schnellere Bewegen in 3D, das seitliche Scrollen und das Zoomen durch Scrollen. *Maus*: die Taste (mit einer Zusatztaste) aufzeichnen oder hinzufügen, die die flachen Ansichten verschiebt, die 3D-Ansicht dreht und verschiebt, eine Zeichnung abbricht, beim Verschieben dreht, sowie die Doppelklicks, die eine Zeichnung beenden, die Auswahl öffnen und die 3D-Ansicht ausrichten; die linke Taste allein bleibt die, die auswählt und zeichnet. *Mausrad und Touch*: was das Scrollen tut und seine Richtung, was zwei Finger tun (verschieben und zoomen zusammen, nur zoomen, nur verschieben; auf Touchscreens und Trackpads) und drei Finger auf einem Touchscreen (wie zwei oder eines davon). Konflikte werden in jedem Abschnitt gezeigt, jeder hat sein eigenes Zurücksetzen |
| Änderungsanträge | *Projektdaten › Änderungsanträge*: Anträge, CSV- / JSON-Import und -Export |
| Export | *Datei › Export*: PDF, DXF / DWG (Seite / alle), SVG, HTML, Fertigungs-Leitungsliste, Schaltschrankaufbau in 3D (glTF / STEP / IGES / IFC / JT / Parasolid / SolidCraft) |
| Alte Zeichnungen importieren | *Datei › Import › DXF / DWG als Seite importieren…* |
| Eigene Symbole | *Stammdaten › Symboleditor*; sie erscheinen unter *Benutzersymbole* im Einfügezentrum |
| Schriftfelder / Berichtsformulare | *Stammdaten › Formulare und Rahmen*; je Seite in den Seiteneigenschaften |
| Schaltschrankfertigung | Registerkarte *Layoutbereich*: *Sammelschiene*, *Ausschnitt*, *NC-Daten* (DXF / DWG / CSV) |
| Türgeräte | *Layoutbereich › Tür (Vorderseite)* für Türgeräte und Ausschnitte, *Tür (Innenseite)* (gespiegelt) für Kabelkanäle und die Türverdrahtung; 3D: *Tür offen* in der Reihe von Schaltflächen oben in der 3D-Ansicht und in *Layoutbereich › Anzeigen*, der Öffnungswinkel im Menü eines Rechtsklicks (90 … 180°, gespeichert wie die anderen Benutzereinstellungen); die Reihe von Schaltflächen schaltet die Einstellungen von *Layoutbereich › Anzeigen* (Leitungen, offene Kabelkanäle, Wände davor, …), *Einstellungen › Erscheinungsbild › Ansichtsschaltflächen* blendet sie aus |
| Schaltschrank verdrahten | Arbeitsbereich *Verdrahtung*: einen Draht in der Liste oder in 3D wählen, *Verdrahtet* / *Problem*, der Pfeil rechts neben dem aktuellen Draht blendet seine Einzelheiten für eine größere 3D-Ansicht aus; *Verdrahtung › Tablet-Modus* für Touchscreens; `--wiring` (Web: `#wiring`) startet im Arbeitsbereich Verdrahtung mit Tablet-Modus für diese Sitzung, `#wiring&server=/projects&open=<Projekt>` mit diesem Projekt des Projektservers ([Projektserver](project-server.md)) |
| Projekttexte in mehreren Sprachen | *Projektdaten › Projektsprachen*: Zielsprachen, *Texte aus dem Projekt sammeln*, übersetzen (oder CSV für Übersetzer); *Projektdaten › Als PDF in Sprache exportieren* |
| Prüfprotokoll | *Werkzeuge › Prüfprotokoll* (IEC 60364-6 / DIN VDE 0100-600, ohne Projektserver): die Protokolldaten, die Werte an der Einspeisung und die Besichtigung mit eigenen Punkten, die Grenzwerte, *Protokoll unterschreiben*, ein Abschnitt je SELV- / PELV-Quelle und je Stromkreis (aus dem Schaltplan ausgefüllt, *fehlt* markiert, *Im Schaltplan zeigen*); Werte werden übernommen, wenn ein Feld verlassen wird; *Excel exportieren*; die Webseite des Projektservers zeigt dasselbe Protokoll auf einem Tablet |
| Schläuche / PLT-Stellen | Leitungen zwischen Fluid- / R&I-Anschlüssen zeichnen; Schlaucheigenschaften und Konfiguration in den Leitungseigenschaften; *Werkzeuge › Fluid und Verfahrenstechnik* (Schläuche, Gerätegruppen, Elektro-Fluid-Verknüpfungen und *Abgleichen*, PLT-Stellen) |
| Kabelbäume | *Verbindungen › Kabelbäume*; die Leitungen zwischen zwei Betriebsmitteln auswählen › *Kabelbaum zuweisen*, oder je Verbindung in den Leitungseigenschaften; 3D-Topologie, Schutz, Befestigungen, Endenbehandlung, KBL, Kabelbaum-Schnittstelle und 3D-Export im Fenster |
| Hilfe | `F1` öffnet das Tutorial-Kapitel des verwendeten Fensters; das Fenster Hilfe enthält die Kurzanleitung (die erste Stunde, mit Links in das Tutorial), das Tutorial, die Tastenkürzel; *Hilfe › Tutorial*, *Hilfe › Startseite* (*Datei › Start* mit allen 13 Kapiteln), *Hilfe › Über OpenECraft*, *Hilfe › Versionsverlauf* (eine Seite je Version, nach Reihen gegliedert; beim ersten Start einer neuen Version zeigt *Neu in OpenECraft* ihre Änderungen), *Hilfe › Rechtliches und Datenschutz* (der Haftungsausschluss, die Datenschutzerklärung und, in einem gehosteten Web-Editor, das Impressum seines Betreibers) |
| Dialoge | öffnen sich mittig über dem Editor und behalten den Platz und die Größe, die man ihnen gegeben hat; `Esc` schließt den obersten, *Abbrechen* verwirft die Eingaben; die Befehlssuche schließt sich bei einem Klick außerhalb |
| Verschieben / Zoomen | Ziehen mit der rechten oder mittleren Maustaste / Mausrad (horizontales Mausrad und `Umschalt`+Mausrad verschieben seitlich; Tasten und Zusatztasten in *Einstellungen › Tasten und Gesten*), `F` passt die Seite ein; *Ansicht › Zoom*: Seite einpassen, Zoom 100 %, vergrößern, verkleinern |
| Trackpad / Touchscreen | in jeder 2D- und 3D-Ansicht: Aufziehen zoomt, zwei Finger verschieben (auch zusammen mit dem Aufziehen); auf einem Touchscreen wirkt ein Finger wie die linke Maustaste. *Einstellungen › Tasten und Gesten › Mausrad und Touch*: Scrollen *Automatisch* (erkannte Trackpads verschieben, erkannte Mausräder zoomen); *Quelle de la molette*: *Windows-Trackpad annehmen* (Standard) behandelt unbekanntes punktbasiertes Scrollen oder Scrollen in Zeilenbruchteilen als Trackpad-Eingabe, während das Scrollen um ganze Zeilen und Seiten zoomt; *Streng* behandelt jede unbekannte Quelle als Mausrad; *Zoomt (Mausrad)* oder *Verschiebt (Trackpad)*, die Richtung des Verschiebens durch Scrollen umgekehrt, zwei Finger auf nur zoomen oder nur verschieben gestellt, drei Finger auf ihre eigene Wahl |
| Bewegen in 3D | Ziehen: drehen; rechte / mittlere Taste oder Umschalt+Ziehen: verschieben; Mausrad: zoomen am Mauszeiger (weiter in einen Raum hinein); Doppelklick: auf das Angeklickte blicken; `W` `A` `S` `D` / Pfeiltasten, `Q` `E`: bewegen (Umschalt: schneller); Leiste in der Ansicht: vorne, links, rechts, hinten, oben, isometrisch, *Einpassen* (`Pos1`) |
| Seiten | `Bild auf` / `Bild ab`, Navigator *Seiten* (sein Kontextmenü fügt auch eine Schaltplanseite nach der Seite ein, nummeriert Seiten neu und löscht sie), Seitenwechsel der Schnellzugriffsleiste |
| Rückgängig / Wiederholen | `Strg+Z` / `Strg+Y`; die Rückgängig-Liste der Schnellzugriffsleiste macht mehrere Schritte rückgängig |
| Kopieren / Einfügen | `Strg+C` / `Strg+X` / `Strg+V`, *Start › Ausschneiden* / *Kopieren* / *Einfügen* |

## Gebogene Leitungen auf dem Blatt

Im Auswahlmodus eine Leitung mit Strg ziehen, um sie zwischen ihren festen Endpunkten zu biegen. Den mittleren Griff der ausgewählten Kurve ziehen, um die Form am Raster zu ändern. Zum Verschieben an einer anderen Stelle ziehen. Den Griff auf die Gerade zwischen den Endpunkten ziehen, um die Leitung zu begradigen. Die Taste lässt sich in den Mausgesten einstellen. Druck und Export übernehmen die Kurve.

## KI-Assistent

*Plugins › KI-Assistent* (Strg+Alt+I) öffnet neben der Seite einen Chat mit einem
KI-Modell Ihrer Wahl. In *Einstellungen › KI-Assistent* verbinden Sie Dienste mit Ihrem
eigenen Schlüssel: Anthropic (Claude), OpenAI, Google Gemini, Mistral, OpenRouter, ein
Modell auf diesem Computer (Ollama, LM Studio) oder einen anderen Dienst mit der
OpenAI-Schnittstelle; *Modelle laden* listet ihre Modelle auf. Schlüssel liegen in der
Anmeldeinformationsverwaltung von Windows, anderswo bis der Editor schließt; nie in den
Einstellungen oder im Projekt.

Mit einem Abo von Claude, ChatGPT oder Gemini fügen Sie statt eines Schlüssels dessen
Agentenprogramm hinzu (nur Desktop): *Claude-Abo (Claude Code)*, *ChatGPT-Abo (Codex)*
oder *Gemini-Abo (Gemini CLI)*. Installieren Sie das Programm und melden Sie sich einmal
in einem Terminal an (`claude` dann `/login`, `codex login`, `gemini`); *Programm testen* zeigt
die gefundene Version. Das Programm führt jede Anfrage mit seinem eigenen Modell und den
Grenzen des Abos aus; der Editor sieht das Konto nie. Es erreicht das geöffnete Projekt
nur über die Werkzeuge des Editors (einen eigenen MCP-Endpunkt auf diesem Computer),
seine Änderungen warten wie die des Assistenten auf Sie, und seine eigenen Werkzeuge
(Dateien, Befehle) sind abgeschaltet oder nur lesend. Ein Chat setzt die Sitzung des
Programms fort.

- *Fragen* antwortet aus dem Projekt und ändert nichts; *Agent* darf es ändern. Der
  Assistent nutzt die Befehle der Plugins, die Projektprüfung, die Auswertungen und die
  Exporte: die Werkzeuge des MCP-Servers.
- Eine Änderung wartet auf Sie: *Erlauben*, *In diesem Chat erlauben*, *Immer erlauben*
  oder *Überspringen*. Was nur liest, läuft sofort.
- Jede Anfrage ist ein Rückgängig-Schritt; *Wiederherstellen* an einer Anfrage kehrt zum
  Stand davor zurück, mit Projekt und Chat.
- Die Schaltflächen über der Eingabe wählen, was mit einer Anfrage mitgeht: die
  angezeigte Seite, die Auswahl und die Meldungen der Prüfung. `#` nennt eine Seite oder
  ein Gerät, `/` startet einen Prompt der Plugins
  (`/draw_circuit ein Motorstarter mit Überlastrelais`).
- Die Chats bleiben je Projekt erhalten (*Chats*). *KI-Assistenten fragen* im Menü einer
  Meldung der Prüfung und der Auswahl auf der Seite übergibt sie dem Assistenten.
- Agenten auf diesem Computer (Claude Code, VS Code, Cursor, Claude Desktop) können das
  geöffnete Projekt über den MCP-Endpunkt des Editors nutzen, eingerichtet auf derselben
  Einstellungsseite.
