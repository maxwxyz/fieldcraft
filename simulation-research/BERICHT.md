# FieldCraft im Vergleich zu FE- und MKS-Werkzeugen

Stand 2026-12-25. Code: `develop` f1ce2d8 (2026-12-24). Ausgeführt: unverändertes Release v0.11.0, Linux x86_64, `fieldcraft-cli`. Issues und PRs: beigelegter Textstand (728 Issues, 962 PRs). Quellen: nur öffentliche Handbücher, Produktseiten, Fachartikel und Normen.

Inhalt: [1 Zusammenfassung]([#1](https://github.com/tangency-labs/fieldcraft/pull/1)-zusammenfassung), [2 Fit-Gap-Tabelle]([#2](https://github.com/tangency-labs/fieldcraft/pull/2)-fit-gap-tabelle), [3 Vergleich mit anderen Werkzeugen]([#3](https://github.com/tangency-labs/fieldcraft/pull/3)-vergleich-mit-anderen-werkzeugen), [4 Eigene Rechenfälle]([#4](https://github.com/tangency-labs/fieldcraft/pull/4)-eigene-rechenfälle), [5 Grenze zwischen SolidCraft und FieldCraft]([#5](https://github.com/tangency-labs/fieldcraft/pull/5)-grenze-zwischen-solidcraft-und-fieldcraft), [6 Umsetzungsplan]([#6](https://github.com/tangency-labs/fieldcraft/pull/6)-umsetzungsplan), [7 Risiken]([#7](https://github.com/tangency-labs/fieldcraft/pull/7)-risiken), [8 Offene Fragen mit Empfehlung]([#8](https://github.com/tangency-labs/fieldcraft/pull/8)-offene-fragen-mit-empfehlung), [9 Veröffentlichung]([#9](https://github.com/tangency-labs/fieldcraft/pull/9)-veröffentlichung), [10 Startprompts]([#10](https://github.com/tangency-labs/fieldcraft/pull/10)-startprompts), [11 Nicht geprüft und eigene Entscheidungen]([#11](https://github.com/tangency-labs/fieldcraft/pull/11)-nicht-geprüft-und-eigene-entscheidungen), [12 Quellen]([#12](https://github.com/tangency-labs/fieldcraft/pull/12)-quellen)

## 1. Zusammenfassung

**Was gut ist.** FieldCraft vernetzt robust, rechnet linear, nichtlinear mit Kontakt, explizit, thermisch und mit Strömung, und jede Funktion ist als Befehl erreichbar. Die Prüfung gegen Theorie ist ungewöhnlich gründlich: Laut `docs/oracle.md` liegen 657 von 667 geprüften Größen innerhalb der Toleranz. Von 158 aktiven Fällen stützen sich 128 auf Theorie, 29 auf veröffentlichte Benchmarks und nur einer auf einen Versuch.

**Was fehlt.** Bei den Lösern sind die meisten Lücken bekannt und haben schon ein Issue oder einen PR. Lücken ohne Issue liegen vor allem am Ende der Arbeit, auf dem Weg vom gerechneten Modell zur Entscheidung:

1. Lastfälle mit Faktoren addieren ([NEU-01](neu-01-load-combinations.md))
2. Presssitze ([NEU-02](neu-02-press-fit.md))
3. Spannungen in Zylinder- und Bauteilrichtung ([NEU-03](neu-03-local-axes-results.md))
4. Masse und Schwerpunkt gegen das Design prüfen ([NEU-04](neu-04-mass-check.md))
5. Grenzwerte im Modell und Reserve je Lastfall ([NEU-05](neu-05-requirements.md))
6. Nachweise für Schraube und Schweißnaht ([NEU-06](neu-06-bolt-check.md), [NEU-07](neu-07-weld-fatigue.md))
7. Vergleich mit Messwerten ([NEU-08](neu-08-test-comparison.md))

Dazu kommen Temperaturabhängigkeit ([NEU-09](neu-09-temperature-dependent-elasticity.md)), Nastran lesen ([NEU-10](neu-10-nastran-reader.md)), Strömungslast auf Struktur ([NEU-11](neu-11-fluid-loads-on-structure.md)), Rotordynamik ([NEU-12](neu-12-rotor-dynamics.md)) und Gelenke bei großer Drehung ([NEU-13](neu-13-joints-large-rotation.md)).

**Drei Befunde, die ich gerechnet habe und die zählen:**

- Eine Umhüllende ersetzt keine Kombination. Zwei Lastfälle ergaben einzeln höchstens 9,93 MPa, zusammen 12,42 MPa.
- Ein Presssitz mit 0,03 mm Übermaß ergibt in v0.11.0 null Druck, richtig wären 79,1 MPa. Eine Meldung weist darauf hin, dass die Überdeckung herausgenommen wurde.
- Eine um 90° gedrehte Führung gleitet weiter in der alten Richtung: 10 mm statt 0 mm. Auch hier erscheint eine Warnung.

**Grenze zu SolidCraft.** SolidCraft bewegt starre Teile und berechnet Gelenkkräfte. FieldCraft berechnet Verformung und Festigkeit. Lasten gehen je Teil von SolidCraft nach FieldCraft, später geht ein reduzierter elastischer Körper zurück (Abschnitt 5).

**Empfohlener Anfang.** [NEU-01](neu-01-load-combinations.md), [NEU-02](neu-02-press-fit.md) und [NEU-04](neu-04-mass-check.md) sind klein bis mittel, voneinander unabhängig und brauchen fast keine Vorarbeit. [NEU-03](neu-03-local-axes-results.md) ist ebenfalls klein, braucht aber vorher die Einigung auf ein gemeinsames Koordinatensystem mit [#887](https://github.com/tangency-labs/fieldcraft/issues/887).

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

## 3. Vergleich mit anderen Werkzeugen

**Belegstufen.** (g) = Seite oder Handbuch in dieser Recherche geöffnet. (s) = nur Auszug aus der Suche, vor Verwendung prüfen. „Nicht gefunden“ heißt nicht „gibt es nicht“. Funktionen hängen oft an Edition und Zusatzmodul, das steht dabei, wo die Quelle es nennt. Die Begründungen in den englischen Texten stützen sich nicht auf diese Tabelle, sondern auf Theorie, Norm und Nutzen.

### 3.1 Nach Aufgabe

| Aufgabe | Beispiele aus anderen Werkzeugen | FieldCraft |
|---|---|---|
| Lastfälle kombinieren | [Ansys Mechanical 2026 R1](https://ansyshelp.ansys.com/public/views/secured/corp/v261/en/wb_sim/ds_Solution_Combinations.html): Faktor je Lastfall, linear oder SRSS, Umhüllende (g). [SOLIDWORKS Simulation Professional und Premium](https://www.goengineer.com/blog/solidworks-simulation-load-case-manager): Gleichungen aus Primärlastfällen (g, Händler). [PrePoMax 2.4.0](https://prepomax.fs.um.si/wp-content/uploads/2025/10/PrePoMax-v2.4.0-manual.pdf): Umhüllende und freie Formeln, Faktoren je Lastfall nicht gefunden (g) | [NEU-01](neu-01-load-combinations.md) |
| Presssitz | [Abaqus/Standard](https://docs.software.vt.edu/abaqusv2025/English/SIMACAEITNRefMap/simaitn-c-contactinterference.htm): Übermaß wird über den Schritt aufgebracht (g). [Creo Simulate](https://support.ptc.com/help/creo/creo_pma/r12/usascii/simulate/simulate/convergence_tab.html): Press-Fit-Option (g). [CalculiX 2.22](http://www.dhondt.de/ccx_2.22.pdf): Spalt oder Überlappung je Kontaktpaar vorgeben (g) | [NEU-02](neu-02-press-fit.md) |
| Ergebnisse in lokalen Achsen | [PrePoMax 2.4.0](https://prepomax.fs.um.si/wp-content/uploads/2025/10/PrePoMax-v2.4.0-manual.pdf): rechtwinklige und zylindrische Systeme für Lager, Lasten und Ergebnisse (g) | [NEU-03](neu-03-local-axes-results.md) |
| Massenkontrolle | [Autodesk Nastran 2017](https://help.autodesk.com/cloudhelp/2017/ENU/NSTRN-Reference/files/GUID-2CBDF2D8-94BD-4A83-9901-4985F27B9B4F.htm): Masse, Schwerpunkt, Hauptträgheiten auf Anforderung (g). [CalculiX 2.22](http://www.dhondt.de/ccx_2.22.pdf): Masse bei der Frequenzrechnung (g) | [NEU-04](neu-04-mass-check.md) |
| Schraubennachweis | [CADFEM-Zusatz für Ansys](https://www.cadfem.net/en/our-solutions/cadfem-ansys-extensions/bolt-assessment.html): Nachweis nach VDI 2230 mit Bericht (g). Vorspannung ohne Nachweis: CalculiX, PrePoMax, [SimScale](https://www.simscale.com/docs/simulation-setup/boundary-conditions/bolt-preload/) (g) | [#1736](https://github.com/tangency-labs/fieldcraft/pull/1736), [#882](https://github.com/tangency-labs/fieldcraft/issues/882), [NEU-06](neu-06-bolt-check.md) |
| Schweißnaht | [fe-safe, Modul Verity](https://www.3ds.com/products/simulia/fe-safe/verity-module): netzunempfindliche Strukturspannung (g, Zusatzlizenz). [SOLIDWORKS Simulation](https://www.goengineer.com/blog/solidworks-simulation-edge-weld-connector): Nahtgröße nach Regelwerk, Ermüdung nicht genannt (g, Händler) | [#1745](https://github.com/tangency-labs/fieldcraft/pull/1745), [NEU-07](neu-07-weld-fatigue.md) |
| Vergleich mit Versuch | [Simcenter FE Model Correlation](https://www.mayahtt.com/brochures/Siemens-PLM-Simcenter-FE-Model-Correlation.pdf): MAC, Kreuzorthogonalität, Messdatenimport (g, Zusatz). [fe-safe](https://www.3ds.com/products/simulia/fe-safe): virtuelle Dehnungsmessstreifen (g) | [NEU-08](neu-08-test-comparison.md) |
| Temperaturabhängige Plastizität, Kriechen | [CalculiX 2.22](http://www.dhondt.de/ccx_2.22.pdf): beides (g). [PrePoMax 2.4.0](https://prepomax.fs.um.si/wp-content/uploads/2025/10/PrePoMax-v2.4.0-manual.pdf): Plastizität mit Temperatur, Kriechen nicht gelistet (g) | [NEU-09](neu-09-temperature-dependent-elasticity.md), M17 |
| Strömungsdruck auf Struktur | [Ansys Mechanical 2024 R2](https://ansyshelp.ansys.com/public/Views/Secured/corp/v242/en/wb_sim/ds_fluid_structure_interaction_imported.html): Druck, Temperatur, Wärmeübergang (g). [PrePoMax 2.4.0](https://prepomax.fs.um.si/wp-content/uploads/2025/10/PrePoMax-v2.4.0-manual.pdf): Druck aus OpenFOAM mit Vorschau (g) | [NEU-11](neu-11-fluid-loads-on-structure.md) |
| Rotordynamik | [Simcenter Nastran Rotor Dynamics](https://www.plm.automation.siemens.com/media/global/en/Siemens%20SW%20Simcenter%20Nastran%20Rotor%20Dynamics%20fs_tcm27-82199.pdf): Campbell-Daten, kritische Drehzahlen (g, Zusatz). [Code_Aster](https://docaster-en-codeaster-doc-4113bb35b8213385c636b94f1536856d7f617.gitlab.io/manuals/man_u/u2/u2.06.32/Post-traitements_pour_les__tudes___machines_tournantes__.html): Campbell-Diagramm (g). CalculiX: Coriolis-Moden, Diagramm nicht gefunden (g) | [NEU-12](neu-12-rotor-dynamics.md) |
| Vorgespannte Moden, Antwortspektrum, Zufall | [Inventor Nastran 2026](https://help.autodesk.com/cloudhelp/2026/ENU/NINCAD-SelfTraining/files/GUID-EA9566CB-2A9F-4ADE-983E-A486B44D3B2C.htm) und [COMSOL Structural Mechanics](https://www.comsol.com/structural-mechanics-module): alle drei (g) | [#1650](https://github.com/tangency-labs/fieldcraft/issues/1650), [#1744](https://github.com/tangency-labs/fieldcraft/pull/1744), `solve.psd` |
| Substrukturen | [COMSOL](https://www.comsol.com/structural-mechanics-module) und [OptiStruct 2026](https://help.altair.com/hwsolvers/os/topics/getting_started/features_os_c.htm): Craig-Bampton oder CMS (g) | [#1725](https://github.com/tangency-labs/fieldcraft/issues/1725) |
| Konvergenz | [Creo Simulate](https://support.ptc.com/help/creo/creo_pma/r12/usascii/simulate/simulate/convergence_tab.html): adaptiv über den Polynomgrad (g). [Onshape Simulation](https://cad.onshape.com/help/Content/Assembly/simulation.htm): automatisch verfeinert, ohne Netzsteuerung (g) | [#1652](https://github.com/tangency-labs/fieldcraft/issues/1652) |
| Parameterstudien | [Isight](https://www.3ds.com/fileadmin/PRODUCTS-SERVICES/SIMULIA/RESOURCES/simulia-isight-brochure.pdf): Versuchspläne, Monte Carlo (g). [HEEDS 2604](https://www.siemens.com/en-us/products/simcenter/integration-solutions/heeds/): adaptive Suche (g) | [#841](https://github.com/tangency-labs/fieldcraft/issues/841), [#984](https://github.com/tangency-labs/fieldcraft/issues/984) |
| Topologie | [Tosca Structure 8.1](https://www.3ds.com/fileadmin/PRODUCTS/SIMULIA/PDF/datasheets/tosca-structure-datasheet.pdf): Topologie, Form, Sicken, Blechdicke (g, altes Datenblatt) | [#688](https://github.com/tangency-labs/fieldcraft/issues/688) |
| Rissfortschritt | [Abaqus/Standard v2016](https://ceae-server.colorado.edu/v2016/books/usb/pt04ch11s04abo13.html): J-Integral, vorgegebene Pfade, XFEM (g). CalculiX: zyklischer Rissfortschritt nach Paris (g) | [#1039](https://github.com/tangency-labs/fieldcraft/issues/1039), [#1279](https://github.com/tangency-labs/fieldcraft/issues/1279) |

### 3.2 MKS und die Verbindung zur FE-Rechnung

| Aufgabe | Beispiele | Folgerung für uns |
|---|---|---|
| Ein Zeitpunkt als Lastfall | [Ansys „Motion Load“](https://ansyshelp.ansys.com/public/views/secured/corp/v261/en/wb_sim/ds_Motion_Load.html): eine Datei je Zeitpunkt, ein Bauteil, Trägheitsentlastung (g). [Creo Mechanism Dynamics](https://support.ptc.com/help/creo/creo_plus/usascii/simulate/mech_des/about_ld_trans_struct.html) und [Inventor Dynamic Simulation 2026](https://help.autodesk.com/cloudhelp/2026/ENU/Inventor-Help/files/GUID-E66D0870-20F7-4679-BA3C-909EED0C0BDF.htm): Gelenk- und Trägheitslasten je Teil (g) | entspricht [#1651](https://github.com/tangency-labs/fieldcraft/issues/1651). FieldCraft kann mehrere Zeitpunkte in einem Zug einlesen |
| Ganze Bewegung | [Adams-Export nach Ansys](https://ansyshelp.ansys.com/public/views/secured/corp/v261/en/ans_substr/advtrans12902.html): nennt Verformung je Zeitpunkt, modale Koordinaten und Einheitslasten als Wege zur Spannung (g) | Einheitslastfälle, Kommentar zu [#1651](https://github.com/tangency-labs/fieldcraft/issues/1651) |
| Elastische Körper | [Simpack Flexible Body](https://www.3ds.com/products/simulia/simpack/flexible-body.md), [Project Chrono Modal](https://api.projectchrono.org/manual_modal.html), [MotionView 2026](https://help.altair.com/hwdesktop/hwx/topics/tutorials/mv/tut_mv_2000_introduction_to_flexible_bodies_r.htm): reduzierte Körper nach Craig-Bampton (g). [RecurDyn](https://www.nafems.org/downloads/North_America/2022/nrc-sponsors/recurdyn-brochure.pdf): zusätzlich nichtlineare FE-Körper im selben Löser (g) | [#1725](https://github.com/tangency-labs/fieldcraft/issues/1725), Kommentar mit Dateiinhalt |
| Linearisierung | [MotionSolve 2026](https://help.altair.com/hwsolvers/ms/topics/solvers/ms/linear_simulation_in_motionsolve.htm): um Modellstellung, Gleichgewicht oder Ende eines Laufs (g). [Exudyn](https://exudyn.readthedocs.io/en/latest/docs/manual/solver.html): Eigenwerte mit Zwangsbedingungen (g) | gehört nach SolidCraft, nicht dringend |
| Kontakt, Reibung | RecurDyn: Körper und Primitive (g). [MBDyn 1.7.3](https://www.mbdyn.org/userfiles/documents/mbdyn-input-1.7.3.pdf): zwei Reibmodelle mit Warnung vor singulärem Zustand (g) | [solidcraft#10040](https://github.com/tangency-labs/solidcraft/issues/10040), [solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719) |
| Regelung, FMI | [Simcenter 3D Motion 2021](https://www.plm.automation.siemens.com/media/global/it/Siemens%20SW%20Simcenter%203D%20for%20motion%20simulation%20Solution%20Guide_tcm56-71028.pdf): FMI 1.0 und 2.0, beide Arten (g). [FMI 3.0](https://fmi-standard.org/docs/3.0/): Model Exchange, Co-Simulation, Scheduled Execution (g) | [solidcraft#8715](https://github.com/tangency-labs/solidcraft/issues/8715) behandelt das bereits, FieldCraft braucht es vorerst nicht |

Üblich ist also: Ein starrer Mechanismus liefert Lasten je Zeitpunkt, ganze Verläufe laufen über Einheitslasten oder modale Spannungen. Das ist meine Folgerung aus den Quellen, keine Herstelleraussage.

### 3.3 Nach Produkt

| Produkt | Umfang laut Quelle | Beleg |
|---|---|---|
| Abaqus, CATIA-Analyse, 3DEXPERIENCE-Rollen | implizit, explizit, Bruch. In 3DEXPERIENCE auf Rollen verteilt, zum Beispiel [Structural Performance Engineer](https://www.cati.com/role/structural-performance-engineer-sfo/) und [Mechanical Motion Designer](https://3dswym.3dexperience.3ds.com/wiki/catia-user-community/catia-mechanical-motion-designer_PFk113HVRJidvPYD3A-Ajw). Zu CATIA V5 habe ich nichts belegt | g |
| SOLIDWORKS Simulation, Motion | nach Edition gestuft: [Standard bis Premium](https://www.goengineer.com/guide-to-buying-solidworks-simulation). [Motion](https://dl-ak.solidworks.com/nonsecure/training/TOC_PMTxx42-ENG_SWM.pdf) mit Kontakt, Reibung, Buchsen, Lastexport | g, Händler und Kursinhalt |
| Simpack, fe-safe, Isight, Tosca | MKS, Ermüdung, Studien, Optimierung als eigene Produkte | g |
| Simcenter 3D, Nastran, Femap, HEEDS | FE, Motion mit flexiblen Körpern, Rotordynamik und Versuchsabgleich als Zusätze. [Femap](https://www.siemens.com/en-us/products/simcenter/mechanical-simulation/femap/femap-nastran/xaas/) als Vor- und Nachbereitung | g |
| Simcenter Amesim | 1D-Systemsimulation, kein 3D-MKS, daher nur Abgrenzung | s |
| Ansys Mechanical, [Motion](https://ansyshelp.ansys.com/public/Views/Secured/corp/v251/en/motion_ug/motion_ug_intro_capab.html) | breite FE, Zusätze für Schrauben, Rotoren, Versuchsabgleich. Motion mit starren, modalen und knotenbasierten Körpern | g |
| LS-DYNA | explizit und implizit, [Starrkörpergelenke](https://ansyshelp.ansys.com/public/Views/Secured/corp/v242/en/lsdyna_ug/exd_ag_lsdyna_kinematic_joints_keywords.html) | g für Gelenke, sonst s |
| MSC Nastran, Marc, Adams | Seiten lehnten den Abruf ab. Umfang nur aus Suchauszügen, laut diesen seit 2026 bei Cadence | s |
| OptiStruct, Radioss, MotionSolve | [OptiStruct 2026](https://help.altair.com/hwsolvers/os/topics/getting_started/features_os_c.htm) mit Ermüdung, Akustik, Rotor, CMS, Optimierung. [MotionSolve](https://help.altair.com/hwsolvers/ms/topics/solvers/ms/analysis_in_motionsolve.htm) als volles MKS | g, Radioss s |
| COMSOL, RecurDyn | Multiphysik in Modulen. MKS mit nichtlinearer FE in einem Löser | g |
| Fusion, Inventor Nastran | Fusion: Rechnung in der Cloud (s). Inventor Nastran 2026: bis nichtlinear transient, Verbund, Ermüdung (g) | gemischt |
| Creo Simulate, Onshape, SimScale | Statik bis Schock mit p-Methode. Onshape: lineare Statik und Moden in Baugruppen. SimScale: Cloud, auch nichtlinear | g |
| CalculiX, PrePoMax | freier Löser mit breitem Umfang, freie Oberfläche dazu | g, Handbuch im Volltext durchsucht |
| [Elmer 26.1](https://www.nic.funet.fi/pub/sci/physics/elmer/doc/ElmerModelsManual.pdf), [Z88Aurora V6](https://en.z88.de/7067/), Code_Aster mit Salome, [FreeCAD 1.1 FEM](https://freecad.github.io/Website/news/what-is-new-in-fem-for-freecad-1-1/) | Multiphysik, nichtlinear mit Bericht, breite Statik und Dynamik, Oberfläche für CalculiX und Elmer | g, Salome selbst nicht |
| OpenRadioss | explizit, Crash | s |
| MBDyn, Project Chrono, Exudyn | freie MKS mit elastischen Körpern | g |

**Einordnung.** Im Umfang liegt FieldCraft bei Vernetzung, Explizit, Kontakt und Strömung schon über vielen CAD-nahen Werkzeugen. Hinter etablierten Werkzeugen liegt es bei Verbindungen, Nachweisen, Dynamik mit Vorspannung und beim Lesen fremder Modelle. Eigene Stärken sind vollständige Steuerung per Befehl, reproduzierbare Ergebnisse und offene Prüffälle. Das ist mein Urteil aus den Tabellen, kein Benchmark.

## 4. Eigene Rechenfälle

Alle mit dem unveränderten Release v0.11.0 (Prüfsumme des Pakets verglichen), Linux x86_64, selbst erstellte Modelle. Stahl mit E = 210.000 MPa und ν = 0,3. Die Skripte zu 1, 2, 4 und 6 stehen ausklappbar in den Issue-Texten und wurden aus dem fertigen Text heraus noch einmal ausgeführt.

| Nr | Fall | Ergebnis | Vergleich | Folgerung |
|---:|---|---|---|---|
| 1 | Stab 200 x 20 x 20 mm, 1000 N längs und 100 N quer, einzeln und zusammen | von Mises 2,500 und 9,925, zusammen 12,418 MPa | Summe der Tensoren gleich direkte Lösung auf 1e-13 MPa | [NEU-01](neu-01-load-combinations.md) |
| 2 | Presssitz, Welle 10 bis 30 mm, Nabe 30 bis 60 mm, Übermaß 0,03 mm | `adjust`: Druck 0. `refuse`: Fehler | Lamé: 79,12 MPa | [NEU-02](neu-02-press-fit.md) |
| 3 | derselbe Sitz über 60 K erfundene Erwärmung (0,0234 mm) | Kontaktkraft 116.337 N | Lamé 116.329 N | Kontakt rechnet richtig, nur die Eingabe fehlt |
| 4 | Rohr 20/40 mm, 10 MPa, hex20 | Bohrung bei 0°: yy 16,672 MPa, bei 45°: xx = yy = 3,339, xy = -13,333 MPa | Lamé 16,667 MPa | [NEU-03](neu-03-local-axes-results.md) |
| 5 | Masse des Stabs | nur über `solve.frequency`: 6,28e-4 t, Schwerpunkt und Trägheit richtig | geschlossene Formel | [NEU-04](neu-04-mass-check.md) |
| 6 | Führung (Schieber) um 90° gedreht, 100 N quer zur neuen Richtung | 10,0 mm Bewegung, Warnung | richtig: 0 mm und 100 N Führungskraft | [NEU-13](neu-13-joints-large-rotation.md) |
| 7 | Scharnier am festen Punkt um 90° gedreht, 200 mm Hebel | Endlage exakt, Spannung unter 1e-8 MPa | geometrisch exakt | große Drehung einer Kopplung geht schon |
| 8 | Rechenzeit, 23.409 Knoten | 1 Schritt 4,7 s, 6 Schritte 24,1 s | gleiche Lagerung, sechsmal zerlegt | [NEU-01](neu-01-load-combinations.md), Teil 2 |
| 9 | Design von 100 auf 150 mm geändert | Mengen, Lager, Last bleiben. Nach neuem Netz neues Ergebnis (0,159 auf 0,533 mm) | Balkentheorie 0,192 und 0,645 mm, grobes tet4-Netz ist zu steif | Ablauf funktioniert, vier Befehle |
| 10 | Abfragen: `stress_rr`, `strain_xx`, `deck.read` mit Nastran, `results.combine`, Vorspannung im Frequenzschritt | alle abgelehnt, Meldungen benennen den Grund | | [NEU-01](neu-01-load-combinations.md), 03, 08, 10 |

Zeiten sind Einzelmessungen auf einer Cloud-Maschine. Sie zeigen das Verhältnis, keine absolute Leistung.

## 5. Grenze zwischen SolidCraft und FieldCraft

**Regel:** SolidCraft beantwortet, wie sich eine Baugruppe bewegt und welche Kräfte dabei an den Teilen wirken. FieldCraft beantwortet, wie sich ein Teil verformt und ob es hält.

| Thema | SolidCraft | FieldCraft |
|---|---|---|
| Starre Körper, Gelenke, Motoren, Federn im Mechanismus | ja | nein |
| Kinematik, Dynamik, Gleichgewicht, inverse Dynamik | ja ([solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719)) | nein |
| Linearisierung des Mechanismus, Regelung, FMI | ja, später ([solidcraft#8715](https://github.com/tangency-labs/solidcraft/issues/8715)) | nein |
| Anschläge, Gelenkreibung, einfacher Kontakt starrer Teile | ja, später | nein |
| Genauer Kontakt, Pressung, Plastizität, Aufprall | nur Lage und Kandidaten liefern ([solidcraft#10040](https://github.com/tangency-labs/solidcraft/issues/10040)) | ja |
| Spannung, Ermüdung, Nachweise | nein | ja |
| Gelenke als Verbindung im Netz | nein | ja ([#1645](https://github.com/tangency-labs/fieldcraft/issues/1645), [#1731](https://github.com/tangency-labs/fieldcraft/issues/1731), [NEU-13](neu-13-joints-large-rotation.md)) |
| Reduzierter elastischer Körper | nutzt ihn im Mechanismus | erzeugt ihn ([#1725](https://github.com/tangency-labs/fieldcraft/issues/1725)) |
| Masse, Schwerpunkt, Trägheit | Quelle ist das Design | vergleicht das Netz damit ([NEU-04](neu-04-mass-check.md)) |
| Messen am echten Teil | Geometrie ([solidcraft#39276](https://github.com/tangency-labs/solidcraft/issues/39276)) | Dehnung, Verschiebung, Eigenformen ([NEU-08](neu-08-test-comparison.md)) |

```mermaid
flowchart LR
  SC[SolidCraft: Baugruppe und Bewegung] -->|Lastfall je Teil, JSON| FC[FieldCraft: Netz, Spannung, Nachweis]
  FC -.->|später: reduzierter Körper, JSON| SC
  SC -->|Design, Flächennamen, Werkstoffe| FC
```

**Warum kein MKS in FieldCraft.** Gelenke, Antriebe und Massen stehen im Design. Ein zweiter Mechanismus-Löser müsste sie kopieren und nachführen. Umgekehrt braucht SolidCraft kein Netz, solange die Teile starr genug sind. Wann das gilt, zeigt die niedrigste Eigenfrequenz des gelagerten Teils im Vergleich zu den Frequenzen der Last.

**Zwei Wege vom Lastverlauf zur Spannung:**

1. Einzelne Zeitpunkte. Das macht [#1696](https://github.com/tangency-labs/fieldcraft/pull/1696). Gut für einen klaren Höchstwert.
2. Einheitslastfälle. Bei starrem Teil genügen 6 Fälle je Schnittstelle und 12 für Schwerkraft, Beschleunigung und Drehung. Die Spannung zu jedem Zeitpunkt ist dann eine Summe. Das deckt die ganze Bewegung ab und liefert Eingaben für die Ermüdung ([#1723](https://github.com/tangency-labs/fieldcraft/issues/1723)). Einzelheiten im Kommentar zu [#1651](https://github.com/tangency-labs/fieldcraft/issues/1651).

Die Aufteilung ist mein Vorschlag. Sie passt zu den bisherigen Festlegungen in [solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719) und [solidcraft#10040](https://github.com/tangency-labs/solidcraft/issues/10040), ist dort aber nicht ausdrücklich beschlossen. Deshalb steht sie als Frage im Kommentar zu [solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719).

## 6. Umsetzungsplan

Der Plan ordnet sich in M7, M9, M13, M16, M17 und M20 ein. Er setzt voraus, dass die offenen PRs der anderen Beteiligten weiterlaufen. „Größe“ wie in Abschnitt 2.

### 6.1 Etappen

| Etappe | Inhalt | Nutzbar nach | Parallel möglich | Braucht vorher |
|---|---|---|---|---|
| 1 Ergebnisse richtig lesen | [NEU-04](neu-04-mass-check.md), [NEU-01](neu-01-load-combinations.md) Teil 1, [NEU-02](neu-02-press-fit.md), dann [NEU-03](neu-03-local-axes-results.md) | jedem einzelnen PR | 01, 02 und 04 gleichzeitig, sie berühren verschiedene Dateien | nur [NEU-03](neu-03-local-axes-results.md): Einigung mit [#887](https://github.com/tangency-labs/fieldcraft/issues/887) |
| 2 Entscheiden | [NEU-05](neu-05-requirements.md), [NEU-06](neu-06-bolt-check.md), [NEU-07](neu-07-weld-fatigue.md) | [NEU-05](neu-05-requirements.md) allein | 05 und 07 (Weg über Oberflächenspannung) | 06: [#1736](https://github.com/tangency-labs/fieldcraft/pull/1736). 07: [NEU-03](neu-03-local-axes-results.md) |
| 3 Von der Bewegung zur Lebensdauer | [#1696](https://github.com/tangency-labs/fieldcraft/pull/1696), [NEU-01](neu-01-load-combinations.md) Teil 2, Einheitslastfälle, [#1723](https://github.com/tangency-labs/fieldcraft/issues/1723) | [#1696](https://github.com/tangency-labs/fieldcraft/pull/1696) allein | [NEU-01](neu-01-load-combinations.md) Teil 2 schon während Etappe 1 | Einheitslastfälle: [#1696](https://github.com/tangency-labs/fieldcraft/pull/1696) und [NEU-01](neu-01-load-combinations.md) |
| 4 Vergleichen und austauschen | [NEU-08](neu-08-test-comparison.md), [NEU-10](neu-10-nastran-reader.md) | jedem einzelnen PR | beide | 08: [NEU-03](neu-03-local-axes-results.md) für lokale Richtungen |
| 5 Mehr Physik | [NEU-09](neu-09-temperature-dependent-elasticity.md), [NEU-11](neu-11-fluid-loads-on-structure.md), [NEU-13](neu-13-joints-large-rotation.md), [NEU-12](neu-12-rotor-dynamics.md) | jedem einzelnen PR | alle vier | 13: Abstimmung mit [#1645](https://github.com/tangency-labs/fieldcraft/issues/1645) und [#1731](https://github.com/tangency-labs/fieldcraft/issues/1731) |

**Erste nutzbare Verbesserung:** [NEU-04](neu-04-mass-check.md), die Massenkontrolle. Nur lesen, kein Eingriff in Löser oder Dateiformat, geschlossene Formeln als Prüfung. Direkt danach [NEU-01](neu-01-load-combinations.md) Teil 1, das im Alltag den größten Nutzen hat.

### 6.2 Pakete

| Paket | Priorität und Grund | Größe | Vorgänger | Umgebung | Prüfung | Entscheid der Maintainer |
|---|---|---|---|---|---|---|
| [NEU-04](neu-04-mass-check.md) Masse | 1, findet häufige Eingabefehler | klein | keine | Cloud, Anzeige in der App lokal | Quader, Hohlzylinder, Kugel, Steiner | nein |
| [NEU-01](neu-01-load-combinations.md) Kombination | 1, in fast jedem Nachweis nötig | klein bis mittel | keine | Cloud | direkte Lösung, Balkentheorie | Name und Platz im Modell |
| [NEU-02](neu-02-press-fit.md) Presssitz | 1, falsches Nullergebnis heute | klein | keine | Cloud | Lamé, 2D und 3D | Eigenschaft des Kontakts oder Last |
| [NEU-03](neu-03-local-axes-results.md) Lokale Achsen | 1, Grundlage für 07 und 08 | klein | Absprache [#887](https://github.com/tangency-labs/fieldcraft/issues/887) | Cloud, Darstellung lokal | Rohr nach Lamé, gedrehtes Modell | ja, gemeinsames Koordinatensystem |
| [NEU-05](neu-05-requirements.md) Anforderungen | 2, macht Ergebnisse prüfbar | mittel | besser nach 01 | Cloud, Panel lokal | Balken mit bekannter Durchbiegung | Datenmodell und Dateiformat |
| [NEU-06](neu-06-bolt-check.md) Schraube | 2 | mittel | [#1736](https://github.com/tangency-labs/fieldcraft/pull/1736) | Cloud | Formeln der NASA-STD-5020B, Beispiel im Text | Regelwerk |
| [NEU-07](neu-07-weld-fatigue.md) Schweißnaht | 2 | mittel | [NEU-03](neu-03-local-axes-results.md) | Cloud, große Netze lokal | lineares Feld, drei Netze, Versuchsreihe | keine mitgelieferten Klassen |
| [NEU-08](neu-08-test-comparison.md) Versuch | 3, erster Schritt früher möglich | mittel | [NEU-03](neu-03-local-axes-results.md) | Cloud. Echte Messdaten nur lokal | Zugstab, Rosette, MAC mit sich selbst | CSV-Aufbau |
| [NEU-09](neu-09-temperature-dependent-elasticity.md) Temperatur | 3 | mittel | keine | Cloud | Stab mit E(T), geschlossene Lösung | Platz der Tabellen |
| [NEU-10](neu-10-nastran-reader.md) Nastran lesen | 3 | mittel | keine | Cloud | schreiben, lesen, schreiben | Umfang der ersten Karten |
| [NEU-11](neu-11-fluid-loads-on-structure.md) Strömungslast | 4 | mittel | keine | Cloud, Strömung mit GPU lokal | Auftrieb, konstante Last | FV oder LBM zuerst |
| [NEU-13](neu-13-joints-large-rotation.md) Gelenke | 4 | mittel | Absprache [#1645](https://github.com/tangency-labs/fieldcraft/issues/1645), [#1731](https://github.com/tangency-labs/fieldcraft/issues/1731) | Cloud | gedrehte Führung, Schubkurbel | nein |
| [NEU-12](neu-12-rotor-dynamics.md) Rotor | 4 | mittel | keine | Cloud | Rayleigh-Welle, Scheibe | neuer Eigenwertlöser |

„Cloud“ heißt: reine Rechenlogik mit kleinen Tests, ohne Bildschirm und GPU. „Lokal“ heißt: echte App-Ansicht, GPU, vertrauliche Messdaten oder die schweren Tests mit vorhandenem Cache.

### 6.3 Zusammenspiel mit laufenden Arbeiten

- **Wartet auf andere:** [#1736](https://github.com/tangency-labs/fieldcraft/pull/1736), [#1745](https://github.com/tangency-labs/fieldcraft/pull/1745), [#1696](https://github.com/tangency-labs/fieldcraft/pull/1696), [#1670](https://github.com/tangency-labs/fieldcraft/pull/1670). Diese PRs nicht doppelt bauen.
- **Kann doppelt entstehen:** Kombination ([NEU-01](neu-01-load-combinations.md)) und die Kanäle in [#1723](https://github.com/tangency-labs/fieldcraft/issues/1723) brauchen dieselbe Prüfung, ob Schritte zusammenpassen. [NEU-05](neu-05-requirements.md) und [#1747](https://github.com/tangency-labs/fieldcraft/pull/1747) haben beide einen Sollwert. [NEU-13](neu-13-joints-large-rotation.md) berührt dieselben Dateien wie [#1645](https://github.com/tangency-labs/fieldcraft/issues/1645).
- **Vor jedem Start:** aktuellen Stand der genannten PRs lesen. Alle Aussagen hier gelten für den 2026-12-25.

### 6.4 Was die Prüffälle der Projektseite bringen

Die Sammlung hat nur einen Versuchsfall. [NEU-07](neu-07-weld-fatigue.md) (Ermüdungsversuche mit offenen Daten) und [NEU-08](neu-08-test-comparison.md) (gemessene Dehnungen) wären gute Gründe, weitere aufzunehmen. Dafür muss jeweils geprüft werden, ob Geometrie, Werkstoff und Messwerte vollständig veröffentlicht sind.

## 7. Risiken

| Risiko | Folge | Gegenmaßnahme |
|---|---|---|
| Sehr viele offene PRs, meist von zwei Personen | Überschneidung, Texte veralten schnell | vor Veröffentlichung und vor jedem Start neu abgleichen, zentrale Übersicht pflegen |
| Offene PRs nur gelesen, nicht gebaut | Umfang kann sich noch ändern | in den Texten als offen gekennzeichnet |
| Schraubennachweis mit falscher Kraft | doppelt gezählte oder fehlende Last | Kommando lehnt Modelle ab, in denen verklebte oder berührende Flächen Last am Bolzen vorbeileiten |
| „Erfüllt“ bei veraltetem Ergebnis | falsche Sicherheit | nur aktuelle Ergebnisse dürfen den Status „met“ erhalten |
| Tabellen aus Normen | Rechte Dritter | keine Tabellen ausliefern, Nutzer gibt Werte mit Quelle ein |
| Kombination von Vergleichsspannungen statt Tensoren | falsche Werte | im Issue als Regel und als Prüffall festgelegt |
| Einheitslastfälle bei nachgiebigen Teilen | Eigenschwingung fehlt | Bedingung in der Antwort nennen, später [#1725](https://github.com/tangency-labs/fieldcraft/issues/1725) |
| Ein Koordinatensystem je Funktion | dreifache Eingabe, widersprüchliche Achsen | vorher mit [#887](https://github.com/tangency-labs/fieldcraft/issues/887) klären |

## 8. Offene Fragen mit Empfehlung

| Frage | Wer | Empfehlung |
|---|---|---|
| Passt die Reihenfolge? | Maintainer | mit [NEU-04](neu-04-mass-check.md), [NEU-01](neu-01-load-combinations.md), [NEU-02](neu-02-press-fit.md) beginnen |
| Ein benanntes Koordinatensystem für Werkstoff, Lager und Ergebnis? | Maintainer, [#887](https://github.com/tangency-labs/fieldcraft/issues/887) | ja, als eigener kleiner PR |
| Welches Regelwerk zuerst für Schrauben? | Maintainer | NASA-STD-5020B, weil der Volltext frei ist. VDI 2230 ist kostenpflichtig und im Maschinenbau verbreiteter, später als weitere Methode |
| Presssitz als Eigenschaft des Kontakts oder als Last? | Maintainer | Eigenschaft des Kontakts |
| Strömungslast zuerst aus Finite-Volumen oder Lattice-Boltzmann? | Maintainer | Finite-Volumen, dort sind Druck und Schub auf echten Wandflächen vorhanden |
| Gelenkreibung und einfacher Kontakt in SolidCraft? | Maintainer beider Projekte | ja, siehe Abschnitt 5 |
| Alle 13 Issues auf einmal veröffentlichen? | Max | ja, damit die Verweise stimmen. Arbeiten aber nur an den ersten drei beginnen |
| Hinweis auf KI-Unterstützung in den Texten? | Max | ich habe keinen eingefügt. Andere Beiträge im Projekt nennen es, zum Beispiel ein Kommentar in [#882](https://github.com/tangency-labs/fieldcraft/issues/882). Ich empfehle eine kurze Zeile |

## 9. Veröffentlichung

| Datei | Ziel | Art |
|---|---|---|
| `00-overview.md` | tangency-labs/fieldcraft | neues Sammel-Issue |
| `neu-01` bis `neu-13` | tangency-labs/fieldcraft | neue Issues, erste Zeile ist der Titel |
| `kommentar-1651.md`, `kommentar-1725.md`, `kommentar-887.md` | gleichnamige Issues in fieldcraft | Kommentar |
| `kommentar-solidcraft-9719.md` | tangency-labs/solidcraft | Kommentar |

**Platzhalter.** `#NEW-00` ist das Sammel-Issue, `#NEW-01` bis `#NEW-13` sind die neuen Issues. Ablauf: Sammel-Issue anlegen, 13 Issues in Reihenfolge anlegen, dann in allen Texten die Platzhalter durch die echten Nummern ersetzen und aktualisieren. Kommentare zuletzt, weil sie auf die neuen Nummern verweisen.

**Vorher prüfen:** Gibt es seit dem 2026-12-25 neue Issues zu load combination, press fit, interference, cylindrical, mass, requirement, bolt check, weld fatigue, strain gauge, MAC, temperature-dependent, Nastran read, fluid load, Campbell, connector rotation? Neue Kommentare in [#887](https://github.com/tangency-labs/fieldcraft/issues/887), [#1651](https://github.com/tangency-labs/fieldcraft/issues/1651), [#1725](https://github.com/tangency-labs/fieldcraft/issues/1725) und [solidcraft#9719](https://github.com/tangency-labs/solidcraft/issues/9719) lesen.

**Bewusst kein Kommentar:** [solidcraft#10787](https://github.com/tangency-labs/solidcraft/issues/10787) und [#1393](https://github.com/tangency-labs/fieldcraft/issues/1393). Dort stehen die Hinweise zu unvollständigen Lastfällen schon in eigenen Kommentaren vom 2026-12-23. Im Kommentar zu [#1651](https://github.com/tangency-labs/fieldcraft/issues/1651) steht nur ein kurzer Verweis, weil die Beschreibung von [#1696](https://github.com/tangency-labs/fieldcraft/pull/1696) das Kennzeichen nicht nennt. [solidcraft#30799](https://github.com/tangency-labs/solidcraft/issues/30799) hat ebenfalls schon einen eigenen Kommentar zum Versionsstand. Zu [#882](https://github.com/tangency-labs/fieldcraft/issues/882) und [#1732](https://github.com/tangency-labs/fieldcraft/issues/1732) hatte ich nichts, was über die neuen Issues hinausgeht.

## 10. Startprompts

Jeder Text ist allein kopierbar. Zuerst die Veröffentlichung, danach die vier Pakete der Etappe 1. Für die übrigen Pakete gilt derselbe Aufbau mit den Angaben aus Tabelle 6.2 und dem jeweiligen Issue-Text. Sie sollten erst formuliert werden, wenn ihre Vorgänger gemergt sind.

**Veröffentlichung (lokal, weil dort die GitHub-Rechte für das Hauptprojekt liegen)**

> Veröffentliche die Ergebnisse aus dem Fork maxwxyz/fieldcraft, Branch `claude/simulation-research`, Ordner `simulation-research/`, in tangency-labs/fieldcraft und tangency-labs/solidcraft. Lies zuerst BERICHT.md, Abschnitte 8 und 9. Prüfe vorher, ob seit 2026-12-25 passende neue Issues, Kommentare oder PRs entstanden sind, und zeige mir Abweichungen. Lege dann das Sammel-Issue und danach [NEU-01](neu-01-load-combinations.md) bis [NEU-13](neu-13-joints-large-rotation.md) in dieser Reihenfolge an. Erste Zeile jeder Datei ist der Titel, der Rest der Text. Ersetze danach alle Platzhalter `#NEW-xx` in Issues und Sammel-Issue durch die echten Nummern. Schreibe zuletzt die Kommentare zu fieldcraft 887, 1651, 1725 und solidcraft 9719. Prüfe zum Schluss Links, Tabellen und Mermaid-Diagramme in der gerenderten Ansicht. BERICHT.md bleibt privat. Bei Teilfehlern bereits Angelegtes erst suchen, nichts doppelt anlegen. Keine Labels und keine fremden Texte ändern. Schließe mit der Liste der Links ab.

**[NEU-04](neu-04-mass-check.md)**

> Arbeite an [NEU-04](neu-04-mass-check.md): Massen- und Schwerpunktkontrolle als lesender Befehl `model.mass`, in tangency-labs/fieldcraft über den Fork maxwxyz/fieldcraft. Die Beschreibung ist das Issue mit diesem Thema, falls noch nicht veröffentlicht die Datei `simulation-research/neu-04-mass-check.md` auf dem Fork-Branch `claude/simulation-research`. Beginne in der Cloud, weil es reine Rechenlogik mit kleinen Tests ist. Die Anzeige in der App lokal prüfen. Lies zuerst AGENTS.md, CONTRIBUTING.md und docs/architecture.md, sie sind verbindlich. Aktualisiere den Stand (bisher geprüft: `develop` f1ce2d8, Release v0.11.0). Prüfe Vorgänger und laufende Arbeit: keine. Prüfe [#1676](https://github.com/tangency-labs/fieldcraft/pull/1676) und [#1696](https://github.com/tangency-labs/fieldcraft/pull/1696), beide rechnen mit Massen. Beginne mit Code erst, wenn das Issue veröffentlicht, von den Maintainern zugeordnet und mir das bestätigt ist. Reproduziere: v0.11.0: Stab 200 x 20 x 20 mm, `solve.frequency` meldet 6,28e-4 t, `model.info` meldet nichts. Nutze vorhandene Bausteine: `total_mass`, `center_of_mass`, `total_inertia` in `crates/solver/src/analysis.rs:205-215`, Elementmassen aus `crates/fem`. Theorie nur aus den im Issue genannten öffentlichen Quellen, keinen Code anderer Simulationsprogramme lesen. Erfüllt ist die Aufgabe, wenn die Prüffälle unter „Checks“ als Tests bestehen, hostile Eingaben benannt abgelehnt werden und docs/features.md stimmt. Lokal nur `cargo check` und die Tests der berührten Crates, keinen vollen Bau des Arbeitsbereichs. Bei hoher RAM- oder Plattenlast Jobs reduzieren und nur eigene Artefakte entfernen. Ein Schreiber je Branch, keine Doppelbuilds. Kein PR und kein Kommentar ohne meinen Auftrag. Schließe mit Stand, Messwerten, Version und nächstem Schritt ab.

**[NEU-01](neu-01-load-combinations.md)**

> Arbeite an [NEU-01](neu-01-load-combinations.md): Lastfallkombination mit Faktoren, zuerst nur Teil 1 (benannte Kombination), Teil 2 als eigener PR, in tangency-labs/fieldcraft über den Fork maxwxyz/fieldcraft. Die Beschreibung ist das Issue mit diesem Thema, falls noch nicht veröffentlicht die Datei `simulation-research/neu-01-load-combinations.md` auf dem Fork-Branch `claude/simulation-research`. Beginne in der Cloud, weil kleine Modelle genügen. Lies zuerst AGENTS.md, CONTRIBUTING.md und docs/architecture.md, sie sind verbindlich. Aktualisiere den Stand (bisher geprüft: `develop` f1ce2d8, Release v0.11.0). Prüfe Vorgänger und laufende Arbeit: keine. Prüfe [#1670](https://github.com/tangency-labs/fieldcraft/pull/1670), [#1738](https://github.com/tangency-labs/fieldcraft/pull/1738) und [#1723](https://github.com/tangency-labs/fieldcraft/issues/1723) auf gemeinsame Prüfung der Schritte. Beginne mit Code erst, wenn das Issue veröffentlicht, von den Maintainern zugeordnet und mir das bestätigt ist. Reproduziere: v0.11.0: Skript im Issue, einzeln 2,500 und 9,925 MPa, zusammen 12,418 MPa. Nutze vorhandene Bausteine: Spannungstensoren der gespeicherten statischen Ergebnisse, Abfragen in `crates/engine/src/results.rs`, Lösung in `crates/solver/src/analysis.rs:624-690`. Theorie nur aus den im Issue genannten öffentlichen Quellen, keinen Code anderer Simulationsprogramme lesen. Erfüllt ist die Aufgabe, wenn die Prüffälle unter „Checks“ als Tests bestehen, hostile Eingaben benannt abgelehnt werden und docs/features.md stimmt. Lokal nur `cargo check` und die Tests der berührten Crates, keinen vollen Bau des Arbeitsbereichs. Bei hoher RAM- oder Plattenlast Jobs reduzieren und nur eigene Artefakte entfernen. Ein Schreiber je Branch, keine Doppelbuilds. Kein PR und kein Kommentar ohne meinen Auftrag. Schließe mit Stand, Messwerten, Version und nächstem Schritt ab.

**[NEU-02](neu-02-press-fit.md)**

> Arbeite an [NEU-02](neu-02-press-fit.md): Übermaß im Kontakt für nichtlineare statische Schritte, in tangency-labs/fieldcraft über den Fork maxwxyz/fieldcraft. Die Beschreibung ist das Issue mit diesem Thema, falls noch nicht veröffentlicht die Datei `simulation-research/neu-02-press-fit.md` auf dem Fork-Branch `claude/simulation-research`. Beginne in der Cloud, weil ein kleines achsensymmetrisches Netz genügt. Lies zuerst AGENTS.md, CONTRIBUTING.md und docs/architecture.md, sie sind verbindlich. Aktualisiere den Stand (bisher geprüft: `develop` f1ce2d8, Release v0.11.0). Prüfe Vorgänger und laufende Arbeit: keine. Prüfe [#1303](https://github.com/tangency-labs/fieldcraft/issues/1303), [#1516](https://github.com/tangency-labs/fieldcraft/issues/1516) und [#1694](https://github.com/tangency-labs/fieldcraft/pull/1694). Beginne mit Code erst, wenn das Issue veröffentlicht, von den Maintainern zugeordnet und mir das bestätigt ist. Reproduziere: v0.11.0: Skript im Issue, `adjust` ergibt Druck 0, Lamé 79,12 MPa. Nutze vorhandene Bausteine: `InitialPenetration` in `crates/model/src/contact.rs:140`, `fn overclosure` in `crates/solver/src/contact.rs:966-1002`, Lastpfade der nichtlinearen Schritte. Theorie nur aus den im Issue genannten öffentlichen Quellen, keinen Code anderer Simulationsprogramme lesen. Erfüllt ist die Aufgabe, wenn die Prüffälle unter „Checks“ als Tests bestehen, hostile Eingaben benannt abgelehnt werden und docs/features.md stimmt. Lokal nur `cargo check` und die Tests der berührten Crates, keinen vollen Bau des Arbeitsbereichs. Bei hoher RAM- oder Plattenlast Jobs reduzieren und nur eigene Artefakte entfernen. Ein Schreiber je Branch, keine Doppelbuilds. Kein PR und kein Kommentar ohne meinen Auftrag. Schließe mit Stand, Messwerten, Version und nächstem Schritt ab.

**[NEU-03](neu-03-local-axes-results.md)**

> Arbeite an [NEU-03](neu-03-local-axes-results.md): benannte Koordinatensysteme und Ergebnisse in Zylinder- und lokalen Achsen, in tangency-labs/fieldcraft über den Fork maxwxyz/fieldcraft. Die Beschreibung ist das Issue mit diesem Thema, falls noch nicht veröffentlicht die Datei `simulation-research/neu-03-local-axes-results.md` auf dem Fork-Branch `claude/simulation-research`. Beginne in der Cloud, die Darstellung der Achsen in der App lokal prüfen. Lies zuerst AGENTS.md, CONTRIBUTING.md und docs/architecture.md, sie sind verbindlich. Aktualisiere den Stand (bisher geprüft: `develop` f1ce2d8, Release v0.11.0). Prüfe Vorgänger und laufende Arbeit: Einigung mit [#887](https://github.com/tangency-labs/fieldcraft/issues/887) auf eine gemeinsame Definition. Beginne mit Code erst, wenn das Issue veröffentlicht, von den Maintainern zugeordnet und mir das bestätigt ist. Reproduziere: v0.11.0: Skript im Issue, unter 45° xx = yy = 3,339 und xy = -13,333 MPa, gesucht 16,67 MPa. Nutze vorhandene Bausteine: Richtungen des Zylinderlagers in `crates/model/src/bcs.rs:546`, Felder in `crates/engine/src/results.rs:532`. Theorie nur aus den im Issue genannten öffentlichen Quellen, keinen Code anderer Simulationsprogramme lesen. Erfüllt ist die Aufgabe, wenn die Prüffälle unter „Checks“ als Tests bestehen, hostile Eingaben benannt abgelehnt werden und docs/features.md stimmt. Lokal nur `cargo check` und die Tests der berührten Crates, keinen vollen Bau des Arbeitsbereichs. Bei hoher RAM- oder Plattenlast Jobs reduzieren und nur eigene Artefakte entfernen. Ein Schreiber je Branch, keine Doppelbuilds. Kein PR und kein Kommentar ohne meinen Auftrag. Schließe mit Stand, Messwerten, Version und nächstem Schritt ab.

## 11. Nicht geprüft und eigene Entscheidungen

**Nicht ausgeführt oder nicht gelesen**

- Offene PRs habe ich gelesen, aber nicht gebaut. Aussagen dazu stammen aus deren Beschreibung.
- `develop` habe ich nicht gebaut. Dort neue Befehle (Ermüdung, Stabnetze) kenne ich nur aus dem Code.
- Zu [NEU-11](neu-11-fluid-loads-on-structure.md) und [NEU-12](neu-12-rotor-dynamics.md) habe ich keinen eigenen Fall gerechnet. Die Zahlen in [NEU-12](neu-12-rotor-dynamics.md) stammen aus der angegebenen Formel, nicht aus einem FE-Lauf. Ebenso die Beispielzahlen in [NEU-06](neu-06-bolt-check.md), [NEU-07](neu-07-weld-fatigue.md) und [NEU-09](neu-09-temperature-dependent-elasticity.md).
- Die Desktop-App habe ich nicht gestartet. Aussagen zur Bedienung stammen aus Code und Dokumentation. Bilder für die Issues fehlen deshalb.
- SolidCraft habe ich nicht ausgeführt. Aussagen dazu stammen aus den beigelegten Issues.
- Issues des Hauptprojekts nach dem beigelegten Stand kenne ich nicht.

**Quellen, die nicht erreichbar oder nicht frei waren**

- VDI 2230, IIW-Empfehlungen und Eurocode sind kostenpflichtig. Ich habe keine Werte daraus übernommen.
- Nicht geöffnet, nur bibliographisch: Niemi/Fricke/Maddox 2018, Farhat u. a. 1998, Nelson/McVaugh 1976, Allemang 2003, Craig/Bampton 1968, Géradin/Cardona 2001, Dong 2001 sowie die Lehrbücher. Diese Angaben vor der Umsetzung am Original prüfen.
- Seiten von Hexagon, Cadence, EDF und dem FreeCAD-Wiki lehnten den Abruf ab, die SOLIDWORKS-Hilfe war nicht lesbar. Dafür stehen andere Quellen oder die Stufe (s).
- Ein Unteragent hat help.solidworks.com einmal mit einer Browser-Kennung abgerufen, ein zweiter Abruf ohne diese wurde abgelehnt. Aus dieser Seite stammt keine Aussage.

**Eigene Entscheidungen**

- Skill `solidcraft-industry-research` war vorhanden und wurde genutzt.
- Gearbeitet nur auf `claude/simulation-research`, kein PR, keine Kommentare.
- Der Auftrag nennt M1 bis M26, die Roadmap enthält inzwischen auch M27 (Stäbe und Rahmen). M27 ist mitbetrachtet.
- 13 statt 15 Issues. Alles Weitere steht als Zeile in der Übersicht, weil Nutzen oder Reife geringer sind oder ein Meilenstein es schon nennt.
- STEP AP209 und FMI zurückgestellt. AP209 lohnt erst bei Langzeitablage oder Austausch mit Partnern, FMI gehört zur Mechanismus- und Regelungsseite.
- In den englischen Texten stehen keine Produktnamen außer Dateiformaten. Sie begründen sich aus Theorie, Norm und Nutzen.

## 12. Quellen

**Projekt.** [ROADMAP](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/ROADMAP.md), [Architektur](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/docs/architecture.md), [Parität](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/docs/parity.md), [Befehlsliste](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/docs/features.md), [Prüfergebnisse](https://github.com/tangency-labs/fieldcraft/blob/f1ce2d8e350b04dc3c6f005faf1569f04cce3efe/docs/oracle.md), jeweils `develop` f1ce2d8.

**Normen und Theorie, geöffnet**

- NASA-STD-5020B, Schraubenverbindungen, 2021: https://standards.nasa.gov/sites/default/files/standards/NASA/B/0/2021-08-06-nasa-std-5020b_final.pdf
- NASA-STD-5002B, Lastanalyse, 2026: https://standards.nasa.gov/system/files/tmp/Final%20Approved%20NASA-STD-5002_REV%20B%20-%2003-10-2026.pdf
- Braun u. a. 2020, Schweißnahtkonzepte, freies Manuskript: https://arxiv.org/pdf/2006.10151
- Kahraman u. a. 1992, Rotoren mit Balkenelementen: https://ntrs.nasa.gov/api/citations/20150021002/downloads/20150021002.pdf
- Ellenbroek und Schilder 2018, elastische Körper im MKS, offen: https://pmc.ncbi.nlm.nih.gov/articles/PMC6435193/
- Barnett u. a. 1995, Trägheitsentlastung, NASA TM-106836: https://ntrs.nasa.gov/citations/19950013233
- NASTRAN User's Manual, NASA SP-222(04), 1979, freie Nutzung laut Eintrag (Eintrag geprüft, Handbuch nicht durchgearbeitet): https://ntrs.nasa.gov/citations/19800018195
- MAC-Definition: https://community.sw.siemens.com/articles/en_US/Knowledge/modal-assurance-criterion-mac
- FMI 3.0: https://fmi-standard.org/docs/3.0/

**Nur als Suchtreffer oder bibliographisch**

- Craig und Bampton 1968: https://doi.org/10.2514/3.4741
- Niemi, Fricke, Maddox 2018: https://doi.org/10.1007/978-981-10-5568-3
- Shabana 1997: https://doi.org/10.1023/A:1009773505418
- STEP AP209, ISO 10303-209:2014: https://www.iso.org/standard/59780.html

Links zu den verglichenen Werkzeugen stehen in Abschnitt 3 direkt an der Aussage.
