# Eingebauter Livemodus

Live-Streams ohne Medienserver und ohne Zusatzsoftware. Der Host sendet aus dem
Browser oder der App, alles läuft über den vorhandenen API-Server.

## Wie es funktioniert

1. Der Host startet ein Live. Sein Browser nimmt Kamera und Mikrofon mit der
   eingebauten Aufnahmefunktion (`MediaRecorder`) auf, in Abschnitten von 4
   Sekunden. Jeder Abschnitt ist eine vollständige Videodatei.
2. Jeder Abschnitt geht per `POST /api/v1/lives/:id/segments?seq=N&dur=ms` an
   den Server und liegt dann unter `/uploads/live/<stream_key>/<N>.mp4`.
3. Zuschauer fragen alle 2 Sekunden `GET /api/v1/lives/:id/playlist` ab, laden
   neue Abschnitte und spielen sie nacheinander ab.

Die Verzögerung gegenüber der Wirklichkeit liegt bei etwa 8 bis 12 Sekunden.

Verwaltung, Liste, Trinkgeld und Promotion sind unverändert (`api/lives.rs`);
neu ist nur der Medienweg (`api/live_media.rs`, im Frontend die Funktionen
`_builtinBroadcast` und `_builtinWatch`).

## Regeln

| Punkt | Wert |
|---|---|
| Wer senden darf | nur der Host, nur solange das Live läuft |
| Format | MP4 (bevorzugt) oder WebM, am Dateianfang geprüft |
| Größe je Abschnitt | höchstens 6 MB (üblich: 0,3 bis 0,7 MB) |
| Bitrate | Video 1 Mbit/s, Ton 64 kbit/s, bis 1280 × 720 |
| Aufbewahrung | die letzten 30 Abschnitte (etwa 2 Minuten), danach gelöscht |
| Nach dem Ende | Dateien und Einträge werden entfernt, es gibt keine Aufzeichnung |
| Abgebrochener Stream | sendet der Host 90 Sekunden nichts, wird das Live beendet |
| 18+-Lives | Playlist nur für altersverifizierte Nutzer, in der Android-App gar nicht |
| Pfad | zufälliger `stream_key`, nicht aus der Live-ID ableitbar |
| 18+-Lives in den Listen | nur für altersverifizierte Nutzer; der Server entscheidet, nicht der Client |
| Zuschauerzahl | gezählt wird, wer in den letzten 12 Sekunden die Playlist abgefragt hat; nach dem Verlassen sinkt die Zahl binnen etwa 45 Sekunden |

## Einschalten

Der gesamte Live-Bereich hängt am Schalter `LIVES_FEATURE_ENABLED` (Standard seit
2026-12-07: an; `LIVES_FEATURE_ENABLED=false` in der `.env` schaltet ihn wieder ab). Ist er an und kein LiveKit-Server eingetragen, wird der eingebaute Modus
verwendet; `GET /api/v1/lives/config` meldet dann `"mode": "builtin"`. Mit
eingetragenem LiveKit (`LIVEKIT_*`) bleibt alles beim alten WebRTC-Weg.

## Grenzen

- **Kein Echtzeit-Dialog:** Durch die Verzögerung eignet sich der Modus zum
  Senden, nicht für Gespräche zwischen Host und Zuschauern.
- **Last:** Jeder Zuschauer lädt rund 1,1 Mbit/s vom Server. 100 Zuschauer
  sind etwa 110 Mbit/s. Für große Streams braucht es später ein CDN oder
  LiveKit.
- **Browser:** Der Host braucht einen Browser mit `MediaRecorder` (aktuelle
  Chrome-, Edge-, Firefox- und Safari-Versionen). Nimmt der Host WebM auf
  (z. B. Firefox), können ältere Safari-Versionen nicht zuschauen; der
  Zuschauer bekommt dann einen Hinweis.
- **Zwischen den Abschnitten:** Der Zuschauer hat zwei Player; der nächste
  Abschnitt ist im zweiten schon geladen und übernimmt am Ende des laufenden
  (gemessen am 2026-12-22 in Chromium: etwa 3 ms Lücke statt vorher etwa 60 ms).
  Der Ton jedes Abschnitts ist rund 70 ms kürzer als das Bild, eine winzige
  Tonlücke bleibt also.
- **Echo:** Schaut der Host sein eigenes Live auf einem zweiten Gerät im selben
  Raum, nimmt sein Mikrofon den verzögerten Ton auf und Zuschauer hören alles
  doppelt. Das zweite Gerät stummschalten oder Kopfhörer nutzen.

## Getestet (2026-12-05)

Mit simulierter Kamera in Chromium gegen einen lokalen Server: Host sendet
MP4-Abschnitte in 1280 × 720, ein zweiter Browser spielt fünf Abschnitte
nacheinander ohne Fehler, Kamera-Schalter wirkt, nach dem Beenden sieht der
Zuschauer den Hinweis und Dateien und Einträge sind weg. Dazu 23 Regelprüfungen
(Senderecht, Dateiprüfung, Größe, Aufräumen, 18+-Sperre, abgebrochene Streams).

Erneut getestet am 2026-12-06 (gleicher Aufbau): Senden und Zuschauen, Zuschauerzahl
bei Host und Zuschauer (steigt auf 1, fällt nach dem Verlassen auf 0), 18+-Lives in
der Liste nur für altersverifizierte Nutzer, nicht anonym und nicht in der Android-App.

Nicht getestet: echte Kameras, Handys, iPhone/Safari, Firefox, schlechte
Verbindungen, viele gleichzeitige Zuschauer.
