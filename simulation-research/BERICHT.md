# FieldCraft im Vergleich zu FE- und MKS-Werkzeugen

Stand 2026-12-25. Code: `develop` f1ce2d8 (2026-12-24). Ausgeführt: unverändertes Release v0.11.0, Linux x86_64, `fieldcraft-cli`. Issues und PRs: beigelegter Textstand (728 Issues, 962 PRs).

Dieser Bericht wächst abschnittsweise. Zuerst steht die Tabelle, danach folgen Plan, Grenze zu SolidCraft und Quellen.

## 2. Fit-Gap-Tabelle

**Lesehilfe.** Spalte „Beleg“: **A** = in v0.11.0 ausgeführt und das Ergebnis gesehen, **C** = im Code oder in der Projektdokumentation von `develop` f1ce2d8 gelesen, **P** = nur geplant (Roadmap, Issue oder offener PR). Offene PRs sind Vorschläge, ich habe sie gelesen, aber nicht gebaut. Pfade beziehen sich auf `develop` f1ce2d8. „Größe“ schätzt den Umfang relativ: klein = ein PR in ein bis zwei Crates, mittel = zwei bis vier PRs, groß = eigene Serie mit Entwurf. NEU-xx verweist auf die Textentwürfe in diesem Ordner.

### 2.1 Vorbereitung

| Aufgabe | FieldCraft heute | Beleg | Geplant, Issue, PR | Fehlt | Nutzen | Größe | Status |
|---|---|---|---|---|---|---|---|
| CAD öffnen, Namen von Flächen behalten | `geometry.open` liest `.solidcraft`, STEP, IGES (`crates/engine/src/cmd/geometry.rs:26`). Änderung von 100 auf 150 mm Balkenlänge mit `model: "keep"`: Mengen, Lager und Last blieben, nach neuem Netz neues Ergebnis | A | M1, [#967](https://github.com/tangency-labs/fieldcraft/issues/967) | Designs aktueller SolidCraft-Versionen werden abgelehnt, wenn das Format neuer ist als der eingebundene Stand (`docs/architecture.md`, SolidCraft pin). Eigener Kommentar dazu liegt bereits in [solidcraft#30799](https://github.com/tangency-labs/solidcraft/issues/30799) | hoch | klein | teilweise |
| Geometrie vereinfachen | `geometry.defeature`, `geometry.check`, Flächen verbinden und teilen (`defeature.rs:22`, `geometry.rs:66`) | C | M1, [#1356](https://github.com/tangency-labs/fieldcraft/issues/1356) | nichts Dringendes | hoch | | vorhanden |
| Mittelflächen | `geometry.midsurface` für ebene, konische und zylindrische Wände (`midsurface.rs:21`) | C | M8, [#1478](https://github.com/tangency-labs/fieldcraft/issues/1478) | Freiformwände, veränderliche Dicke | mittel | groß | teilweise |
| Balken und Rahmen | Balken 2 und 3 Knoten, Profile, `mesh.member.*` | C | M27, [#1306](https://github.com/tangency-labs/fieldcraft/issues/1306), PR [#1545](https://github.com/tangency-labs/fieldcraft/pull/1545) | Knicken und große Verformung für Balken ([#1308](https://github.com/tangency-labs/fieldcraft/issues/1308)) | hoch | mittel | teilweise |
| Schalen | quad4 (MITC4), tri3 (MITC3). Der Mesher kann zweite Ordnung, der Löser lehnt tri6 und quad8 ab (`docs/architecture.md`, Implicit solver) | C | M8, [#888](https://github.com/tangency-labs/fieldcraft/issues/888), [#1307](https://github.com/tangency-labs/fieldcraft/issues/1307) | gekrümmte quadratische Schalen im Löser | mittel | mittel | teilweise |
| Symmetrie | Ebene, geneigte Ebene, zyklisch statisch (`symmetry.rs:21`, `cyclic.rs:18`) | C | [#1248](https://github.com/tangency-labs/fieldcraft/issues/1248) | zyklische Moden. Antisymmetrie geht über einzelne Verschiebungen, ohne eigenen Befehl | mittel | klein | teilweise |
| Hexaeder | sweep, extrude, revolve, mapped, blocks, octree (`hex.rs:250`, `octree.rs:17`) | C | M5, M6 | Loft, Hex-dominant, Polycube | mittel | groß | teilweise |
| Tetraeder, lokale Größe, Güte | `mesh.tet.generate`, `mesh.size.set`, `mesh.quality`, `mesh.verify` (`mesh.rs:201,114,134`) | A | M2, [#1720](https://github.com/tangency-labs/fieldcraft/issues/1720) | nichts Dringendes | hoch | | vorhanden |
| Baugruppe, Lage der Teile | Instanzen aus dem Design | C | M7, [#1649](https://github.com/tangency-labs/fieldcraft/issues/1649) mit PR [#1697](https://github.com/tangency-labs/fieldcraft/pull/1697), PR [#1762](https://github.com/tangency-labs/fieldcraft/pull/1762) | Verschieben und Muster sind in Arbeit | hoch | klein | geplant |
| Fügeverbindung Tie, Kopplung | `interaction.tie` (dual mortar, Volumen), kinematisch und verteilend (`contact.rs:249`) | C | [#1722](https://github.com/tangency-labs/fieldcraft/issues/1722) | Schale an Volumen | hoch | mittel | teilweise |
| Schrauben | keine fertige Funktion. Umweg über Balken und Kopplungen | C | M7, [#882](https://github.com/tangency-labs/fieldcraft/issues/882), PR [#1736](https://github.com/tangency-labs/fieldcraft/pull/1736) | Vorspannung, Schnittgrößen je Schraube, **Nachweis nach Norm** ([NEU-06](neu-06-bolt-check.md)) | hoch | mittel | geplant, Nachweis fehlt |
| Schweißnähte | keine fertige Funktion | C | M7, PR [#1737](https://github.com/tangency-labs/fieldcraft/pull/1737), PR [#1745](https://github.com/tangency-labs/fieldcraft/pull/1745) | Strukturspannung ist in Arbeit, **Ermüdungsklasse und Bewertung** fehlen ([NEU-07](neu-07-weld-fatigue.md)) | hoch | mittel | geplant, Nachweis fehlt |
| Klebungen | Bond im Rasterlöser, Tie | C | M20 | Kohäsivgesetz, Ablösung | mittel | groß | geplant |
| Federn, Dämpfer, Lager | Feder, Dämpfer, Buchse mit Diagonalwerten; Gelenktypen starr, Scharnier, Schieber, Zylinder, Kugel, Ebene (`docs/manual/structural/constraints-and-connectors.md`) | C | [#1645](https://github.com/tangency-labs/fieldcraft/issues/1645), [#1731](https://github.com/tangency-labs/fieldcraft/issues/1731) | volle 6x6-Matrix, Anschläge, Kennlinien in Arbeit | hoch | mittel | geplant |
| Presssitz | `initial_penetration` kennt nur `adjust` und `refuse` (`crates/model/src/contact.rs:140`). Überdeckung 0,03 mm: Druck 0, Hinweis im Ergebnis | A | kein Issue | **Übermaß als Last** ([NEU-02](neu-02-press-fit.md)). Umweg über erfundene Temperatur trifft Lamé auf 0,01 % | hoch | klein | Umweg |
| Werkstoffe | isotrop, orthotrop in globalen Achsen, J2, Johnson-Cook, drei Hyperelastikgesetze, 27 Metalle mit Quelle (`library.rs:20`) | C | M17, [#887](https://github.com/tangency-labs/fieldcraft/issues/887), [#983](https://github.com/tangency-labs/fieldcraft/issues/983), PR [#1761](https://github.com/tangency-labs/fieldcraft/pull/1761) | Orientierung ([#887](https://github.com/tangency-labs/fieldcraft/issues/887)), **Temperaturabhängigkeit im Strukturlöser** ([NEU-09](neu-09-temperature-dependent-elasticity.md)) | hoch | mittel | teilweise |
| Einheiten | SI intern, Umrechnung am Rand (`docs/units.md`, `model.units`) | A | | nichts Dringendes | hoch | | vorhanden |
| Masse und Schwerpunkt prüfen | nur als Nebenergebnis von `solve.frequency` (`crates/solver/src/analysis.rs:205-215`). `model.info` und statische Lösung nennen keine Masse | A | kein Issue | **eigene Kontrolle gegen das Design** ([NEU-04](neu-04-mass-check.md)) | hoch | klein | fehlt nach Prüfung |

### 2.2 Rechnen

| Aufgabe | FieldCraft heute | Beleg | Geplant, Issue, PR | Fehlt | Nutzen | Größe | Status |
|---|---|---|---|---|---|---|---|
| Linear statisch | `solve.static`, Volumen, Schalen, Balken, Stäbe, 2D (`solve.rs:34`) | A | M4 | nichts Dringendes | hoch | | vorhanden |
| Lastfälle mit Faktoren | jeder Schritt wird einzeln gelöst und neu zerlegt (`analysis.rs:676`): 1 Schritt 4,7 s, 6 Schritte 24,1 s (23 409 Knoten) | A | PR [#1670](https://github.com/tangency-labs/fieldcraft/pull/1670) Umhüllende, PR [#1738](https://github.com/tangency-labs/fieldcraft/pull/1738) Differenz | **Kombination mit Faktoren, eine Zerlegung für viele Lasten** ([NEU-01](neu-01-load-combinations.md)) | hoch | klein bis mittel | fehlt nach Prüfung |
| Nichtlinear statisch | Newton, Riks, J2, Hyperelastik, Follower-Druck für Volumen und 2D | C | M15, [#1307](https://github.com/tangency-labs/fieldcraft/issues/1307), [#1308](https://github.com/tangency-labs/fieldcraft/issues/1308) | Schalen und Balken werden abgelehnt (`nonlinear.rs:1540`), PRs [#1682](https://github.com/tangency-labs/fieldcraft/pull/1682), [#1677](https://github.com/tangency-labs/fieldcraft/pull/1677), [#1683](https://github.com/tangency-labs/fieldcraft/pull/1683) offen | hoch | groß | geplant |
| Kontakt | explizit Penalty, implizit Mortar mit Reibung | A | M7, [#1303](https://github.com/tangency-labs/fieldcraft/issues/1303) | implizit: Selbstkontakt, tet10 bei großer Verformung | hoch | groß | teilweise |
| Beulen | Volumen, 2D, Stäbe, Schalen (Balken abgelehnt, `buckle.rs:160`) | C | [#1308](https://github.com/tangency-labs/fieldcraft/issues/1308) | Balkenknicken | mittel | klein | teilweise |
| Eigenfrequenzen | mit Teilnahmefaktoren und effektiver Masse (`solve.rs:64`) | C | M4 | nichts Dringendes | hoch | | vorhanden |
| Vorgespannte Eigenfrequenzen | `preload` ist unbekannt, Kontakt wird abgelehnt (`analysis.rs:912`) | A | [#1650](https://github.com/tangency-labs/fieldcraft/issues/1650) | Arbeit ist angekündigt | hoch | mittel | geplant |
| Harmonisch | direkt (`solve.rs:74`) | C | [#1655](https://github.com/tangency-labs/fieldcraft/issues/1655) mit PR [#1679](https://github.com/tangency-labs/fieldcraft/pull/1679) | modal und Fußpunkterregung in Arbeit | mittel | mittel | geplant |
| Zufallsschwingung | `solve.psd`, Fußpunkterregung (`psd.rs:15`) | C | PR [#1748](https://github.com/tangency-labs/fieldcraft/pull/1748) | Ermüdung im Frequenzbereich (Dirlik) | mittel | klein | teilweise |
| Antwortspektrum | fehlt | C | PR [#1744](https://github.com/tangency-labs/fieldcraft/pull/1744) | in Arbeit | mittel | klein | geplant |
| Transient implizit | linear, Newmark und HHT, ohne Zeitverlauf der Last | C | [#1309](https://github.com/tangency-labs/fieldcraft/issues/1309) mit PRs [#1631](https://github.com/tangency-labs/fieldcraft/pull/1631) bis [#1773](https://github.com/tangency-labs/fieldcraft/pull/1773) | Zeitverläufe, Fußpunkterregung, nichtlinear | hoch | groß | geplant |
| Explizit | hex8, tet4, 2D, Balken, Schalen, Selbstkontakt, Schädigung | C | M10, [#1721](https://github.com/tangency-labs/fieldcraft/issues/1721) | Starrkörper, plastische Schalen | hoch | groß | teilweise |
| Wärme | stationär und transient, Strahlung, Phasenwechsel (`solve.rs:54`) | C | [#1733](https://github.com/tangency-labs/fieldcraft/issues/1733), [#1647](https://github.com/tangency-labs/fieldcraft/issues/1647) | Wärme in Schalen | hoch | mittel | teilweise |
| Gekoppelt thermisch-mechanisch | stationär, einseitig | C | [#1654](https://github.com/tangency-labs/fieldcraft/issues/1654) mit PR [#1674](https://github.com/tangency-labs/fieldcraft/pull/1674), [#1733](https://github.com/tangency-labs/fieldcraft/issues/1733) | Dehnung in Schalen und Balken in Arbeit | hoch | mittel | geplant |
| Strömung auf Struktur | LBM und FV vorhanden, `model.initial_field.map` überträgt nur aus Struktur- und Wärmeschritten | C | M13 (volle Kopplung) | **einseitige Übergabe von Druck und Wandtemperatur** ([NEU-11](neu-11-fluid-loads-on-structure.md)) | mittel | mittel | fehlt nach Prüfung |
| Ermüdung | Wöhlerlinie, Mittelspannung, Rainflow, Miner (`fatigue.rs:40`), nur auf `develop`, nicht im Release | C | M20, [#1723](https://github.com/tangency-labs/fieldcraft/issues/1723) | mehrachsig in Arbeit, Dehnungswöhler, Schweißnaht ([NEU-07](neu-07-weld-fatigue.md)) | hoch | mittel | teilweise |
| Bruch | fehlt | P | M20, [#1039](https://github.com/tangency-labs/fieldcraft/issues/1039), [#1279](https://github.com/tangency-labs/fieldcraft/issues/1279), RFC 0002 | J-Integral, Rissfortschritt | mittel | groß | geplant |
| Verbundwerkstoffe | orthotrope Konstanten | C | M18, [#887](https://github.com/tangency-labs/fieldcraft/issues/887) | Orientierung, Lagen, Versagenskriterien | hoch | groß | geplant |
| Substrukturen | fehlt | P | [#1725](https://github.com/tangency-labs/fieldcraft/issues/1725) | Craig-Bampton ist angekündigt. Ergänzung für den Austausch: Kommentar zu [#1725](https://github.com/tangency-labs/fieldcraft/issues/1725) | hoch | mittel | geplant |
| Rotordynamik | fehlt | P | M16, eine Zeile, kein Issue | **Kreiselwirkung, Campbell-Diagramm** ([NEU-12](neu-12-rotor-dynamics.md)) | mittel | mittel | fehlt nach Prüfung |
| Akustik | fehlt | P | M19, M23 | Druckfeld, Kopplung mit Struktur | gering | groß | geplant |
| Kriechen, Relaxation | fehlt | P | M17 | Norton-Gesetz | mittel | mittel | geplant |
| Topologieoptimierung | fehlt | P | M22, [#688](https://github.com/tangency-labs/fieldcraft/issues/688) | in Planung | mittel | groß | geplant |
| Parameterstudien | fehlt im Release | P | [#984](https://github.com/tangency-labs/fieldcraft/issues/984), [#841](https://github.com/tangency-labs/fieldcraft/issues/841) mit PR [#1709](https://github.com/tangency-labs/fieldcraft/pull/1709) | Streuungen und Zufallsstudien (Zeile in der Übersicht) | hoch | mittel | geplant |

### 2.3 Mehrkörpersimulation

| Aufgabe | SolidCraft und FieldCraft heute | Beleg | Geplant, Issue, PR | Fehlt | Gehört nach |
|---|---|---|---|---|---|
| Starre Körper, Gelenke, Kinematik | SolidCraft: Gelenke, Antriebe, Bewegungsstudien | C (Issue-Text) | [solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719) | | SolidCraft |
| Dynamik, Reaktionen | SolidCraft: `motion.simulate`, `motion.load_case` (seit v0.70.0) | C (Issue-Text) | [solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719) | weitere Stufen offen | SolidCraft |
| Kontakt, Reibung zwischen Körpern | in SolidCraft bewusst nicht in der ersten Fassung, detailliert in FieldCraft | C | [solidcraft#10040](https://github.com/tangency-labs/solidcraft/issues/10040), [#1721](https://github.com/tangency-labs/fieldcraft/issues/1721) | Reibung in Gelenken, Anschläge als Stoß | SolidCraft grob, FieldCraft genau |
| Federn, Dämpfer, Motoren | SolidCraft im Rahmen von [solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719), FieldCraft als Verbindungselement | C | [solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719), [#1645](https://github.com/tangency-labs/fieldcraft/issues/1645), [#1731](https://github.com/tangency-labs/fieldcraft/issues/1731) | gleiche Kennlinien auf beiden Seiten | beide, getrennt |
| Regelung, FMI | nur in Randnotizen ([solidcraft#8715](https://github.com/tangency-labs/solidcraft/issues/8715)) | C | | Schnittstelle | SolidCraft |
| Statik und Gleichgewicht, inverse Dynamik | SolidCraft im Rahmen von [solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719) | P | [solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719) | | SolidCraft |
| Linearisierung des Mechanismus | nicht gefunden | C | | Eigenwerte um eine Lage | SolidCraft |
| Lastübergabe an FE | Datei wird von SolidCraft geschrieben, FieldCraft liest sie noch nicht | C | [#1651](https://github.com/tangency-labs/fieldcraft/issues/1651) mit PR [#1696](https://github.com/tangency-labs/fieldcraft/pull/1696) | **unvollständige Lastfälle ablehnen, ganze Bewegung statt einzelner Zeitpunkte** (Kommentar zu [#1651](https://github.com/tangency-labs/fieldcraft/issues/1651)) | FieldCraft liest |
| Elastischer Körper zurück | fehlt auf beiden Seiten | P | [#1725](https://github.com/tangency-labs/fieldcraft/issues/1725), [solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719) (Stufe später) | **Inhalt der Datei festlegen** (Kommentare zu [#1725](https://github.com/tangency-labs/fieldcraft/issues/1725) und [solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719)) | FieldCraft schreibt, SolidCraft rechnet |
| Gelenke bei großer Drehung im FE-Modell | Gelenke rechnen linear, der nichtlineare Schritt warnt (`nonlinear.rs:1581`) | C | [#1721](https://github.com/tangency-labs/fieldcraft/issues/1721) (explizite Kopplungen), [#1645](https://github.com/tangency-labs/fieldcraft/issues/1645) | **Gelenke mit endlicher Drehung** ([NEU-13](neu-13-joints-large-rotation.md)) | FieldCraft |

### 2.4 Auswerten

| Aufgabe | FieldCraft heute | Beleg | Geplant, Issue, PR | Fehlt | Nutzen | Größe | Status |
|---|---|---|---|---|---|---|---|
| Spannungen in Bauteilrichtung | nur globale Komponenten und Hauptspannungen (`crates/engine/src/results.rs:532`). Rohr unter 45°: xx = yy = 3,34, xy = -13,33 MPa, gesucht sind 16,67 MPa Umfangsspannung | A | „local frames“ für Verschiebungen in M7 | **Zylinder- und lokale Systeme** ([NEU-03](neu-03-local-axes-results.md)) | hoch | klein | fehlt nach Prüfung |
| Sicherheit gegen Streckgrenze | `safety_factor` als Kontur | C | PR [#1747](https://github.com/tangency-labs/fieldcraft/pull/1747) | in Arbeit | hoch | klein | geplant |
| Nachweis nach Regelwerk | ASME-Linearisierung für statische Volumenmodelle (`linearize.rs:20`) | C | | Schraube ([NEU-06](neu-06-bolt-check.md)), Schweißnaht ([NEU-07](neu-07-weld-fatigue.md)) | hoch | mittel | teilweise |
| Anforderungen und Reserven | fehlt | A | [#1732](https://github.com/tangency-labs/fieldcraft/issues/1732) Bericht | **Grenzwerte als Modelldaten, Status je Lastfall** ([NEU-05](neu-05-requirements.md)) | hoch | klein bis mittel | fehlt nach Prüfung |
| Singularität, Netzkonvergenz | fehlt im Release | P | [#1652](https://github.com/tangency-labs/fieldcraft/issues/1652) mit PR [#1698](https://github.com/tangency-labs/fieldcraft/pull/1698) | in Arbeit | hoch | mittel | geplant |
| Schnittkräfte | Reaktionen, Linearisierung | C | [#1644](https://github.com/tangency-labs/fieldcraft/issues/1644) mit PR [#1699](https://github.com/tangency-labs/fieldcraft/pull/1699) | in Arbeit | hoch | klein | geplant |
| Vergleich mit Versuch | `results.import.vtu` zeigt fremde Ergebnisse | C | | **Messpunkte, Dehnungsmessstreifen, MAC** ([NEU-08](neu-08-test-comparison.md)) | hoch | mittel | fehlt nach Prüfung |
| Bericht | CSV, VTU, Bilder | C | [#1732](https://github.com/tangency-labs/fieldcraft/issues/1732) | in Planung | hoch | mittel | geplant |
| Rückverfolgbarkeit | Ergebnisse tragen den Stand des Modells, Journal als Skript (`edit.rs:86`) | C | [#916](https://github.com/tangency-labs/fieldcraft/issues/916) mit PR [#1705](https://github.com/tangency-labs/fieldcraft/pull/1705) (Strömung) | Version, Design und Annahmen je Nachweis (in [NEU-05](neu-05-requirements.md)) | hoch | klein | teilweise |

### 2.5 Arbeitsablauf

| Aufgabe | FieldCraft heute | Beleg | Geplant, Issue, PR | Fehlt | Nutzen | Größe | Status |
|---|---|---|---|---|---|---|---|
| Modell ändern, neu rechnen | mit vier Befehlen: öffnen, vernetzen, lösen, auswerten | A | [#984](https://github.com/tangency-labs/fieldcraft/issues/984) | ein Befehl | hoch | mittel | Umweg |
| Vorlagen | Skript aus dem Journal, `related` und `stale` melden Fremdes | C | | Aufbau auf ein anderes Bauteil übertragen (Zeile in der Übersicht) | mittel | mittel | Umweg |
| Stapelbetrieb, Agenten | CLI, MCP, Steuerkanal, alles als Befehl | A | | nichts Dringendes, im Vergleich ein Vorteil | hoch | | vorhanden |
| Abaqus-Eingabe | schreiben und Teilumfang lesen (`deck.rs:13,23`) | C | [#98](https://github.com/tangency-labs/fieldcraft/issues/98), [#1191](https://github.com/tangency-labs/fieldcraft/issues/1191), [#1236](https://github.com/tangency-labs/fieldcraft/pull/1236) | Baugruppen, Kontakt beim Lesen | hoch | mittel | teilweise |
| Nastran Bulk Data | schreiben für SOL 101 und 103 (`crates/decks/src/nastran/mod.rs:320-340`), lesen abgelehnt (`deck.rs:35`) | A | M9 ohne Issue | **lesen** ([NEU-10](neu-10-nastran-reader.md)) | hoch | mittel | teilweise |
| LS-DYNA Keyword | schreiben | C | M9, [#1276](https://github.com/tangency-labs/fieldcraft/issues/1276) | lesen | mittel | mittel | teilweise |
| Ergebnisse anderer Löser | VTU und PVD | C | M9 | OP2, d3plot, fil | mittel | groß | geplant |
| STEP AP242 und AP209 | AP242-Geometrie über SolidCraft | C | [solidcraft#13736](https://github.com/tangency-labs/solidcraft/issues/13736), [scx#436](https://github.com/tangency-labs/scx/issues/436) | AP209 fehlt überall | gering | groß | fehlt, mein Vorschlag: zurückstellen |
| FMI | fehlt | C | | siehe MKS | gering | mittel | fehlt, mein Vorschlag: zurückstellen |
| Bedienung für Konstrukteure | geführte Formulare, Befehlssuche, Voraussetzungen werden genannt | C | [solidcraft#30799](https://github.com/tangency-labs/solidcraft/issues/30799), [#1476](https://github.com/tangency-labs/fieldcraft/issues/1476) | ein kurzer Weg „Teil, Lager, Last, Ergebnis“ mit klaren Grenzen | hoch | groß | teilweise |
