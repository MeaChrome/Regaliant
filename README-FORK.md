# Regaliant 0.1.10 – Fork-Build mit zwei Grafik-Fixes (fork.2)

Inoffizieller Build von [Regaliant](https://github.com/SulphurS16/Regaliant) 0.1.10 aus dem Fork
[MeaChrome/Regaliant](https://github.com/MeaChrome/Regaliant). Er stammt **nicht** vom
Regaliant-Autor. Fehler in diesem Build bitte im Fork melden, nicht beim Original.

## Was ist anders als im offiziellen 0.1.10

1. **Pinke Nebel und regenbogenfarbene Flächen behoben.** Der Port hat in manche
   blockkomprimierten Texturen (Reflexions-Probes) uralte Daten aus wiederverwendetem
   Grafikspeicher kopiert. Zu sehen war das als pinker Nebel und bunt rauschende beleuchtete
   Flächen, z. B. am Kessel, an den bunten Fenstern und im Bossraum von 1-1. Die Prüfung, ob die
   Daten noch zur Textur gehören, stammt aus
   [Monumental](https://github.com/v-maxson/Monumental) (Commit `cbcbc1a`, GPL v3), das denselben
   Fehler unabhängig gefunden hat.
2. **Flimmern am Turm im Tutorial behoben (NVIDIA RTX 30 und älter).** Diese Karten bekommen jetzt
   die vorsichtigere Shader-Übersetzung, die das Original bisher nur Karten ab der RTX 50, AMD und
   Intel gab. RTX 40 und RTX 50 sind davon nicht betroffen.

Sonst ist alles wie im offiziellen 0.1.10.

## Installation

1. Das offizielle **Regaliant 0.1.10** muss installiert sein und laufen
   ([Releases](https://github.com/SulphurS16/Regaliant/releases)).
   Dieser Build enthält nur die zwei Programme, nicht den Ordner `upscalers`.
2. Im Regaliant-Ordner `regaliant.exe` und `regaliant-launcher.exe` sichern, z. B. umbenennen.
3. Die beiden Dateien aus diesem Zip in den Regaliant-Ordner kopieren und ersetzen.
4. Mit einer **RTX 30 oder älter** bereitet der Launcher die Shader beim ersten Start einmal neu
   vor, weil sich die Übersetzung geändert hat.

Zurück zum Original: die gesicherten Dateien wieder zurückkopieren.

## Gut zu wissen

- Dieser Build ist ohne die profilgeführte Optimierung (PGO) des offiziellen Builds gebaut und
  kann daher ein paar Prozent langsamer sein.
- Bietet der Launcher ein Update auf eine neuere offizielle Version an, ersetzt das diesen Build.
- **Noch offen:** ein seltenes Aufblitzen für ein Bild im Tunnel am Anfang von 1-1 und im Bossraum
  (fehlende Schatten, kurz schwarzes Gras). Es kommt von der parallelen Befehlsaufzeichnung.
  Wer es loswerden will, startet den Launcher mit `set DS_FORWARD_COPIES=0` (kostet spürbar fps).

## Quelltext und Lizenz

Regaliant steht unter der GNU GPL Version 3 (`LICENSE`). Der Quelltext dieses Builds liegt im
Fork unter dem gleichnamigen Tag. Das Zip enthält keine Dateien des Spiels.
