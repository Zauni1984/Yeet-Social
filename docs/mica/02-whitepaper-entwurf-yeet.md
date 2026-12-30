# 02 — Krypto-Whitepaper (ENTWURF): YEET Token

**Status: ENTWURF / NICHT NOTIFIZIERT / KEINE GEBILLIGTE FASSUNG.**
Aufbau nach MiCA Titel II (Art. 6 i. V. m. Anhang I) für „andere Kryptowerte".
Alle technischen und betrieblichen Angaben entsprechen dem Stand des Quellcodes vom
2026-12-30. Was noch fehlt, steht in `⟦…⟧` und ist am Ende unter **„Verbleibende
Platzhalter"** vollständig aufgelistet — jeweils mit dem, der es liefern muss.
Vor einer Veröffentlichung als MiCA-Whitepaper: NCA-Notifizierung (mind. 20 Arbeitstage
vorher, Art. 8), maschinenlesbares Format (iXBRL gemäß ESMA-RTS), Übermittlung ans
ESMA-Register.

---

## Pflichthinweise (Art. 6 Abs. 3, 5, 6 MiCA — wörtlich aufzunehmen)

> Dieses Krypto-Whitepaper wurde von keiner zuständigen Behörde eines Mitgliedstaats der
> Europäischen Union gebilligt. Der Anbieter des Kryptowerts trägt die alleinige
> Verantwortung für den Inhalt dieses Krypto-Whitepapers.

> Dieser Kryptowert kann seinen Wert ganz oder teilweise verlieren, ist möglicherweise
> nicht immer übertragbar und möglicherweise nicht liquide.

> Der Kryptowert fällt nicht unter die Anlegerentschädigungssysteme nach der
> Richtlinie 97/9/EG und nicht unter die Einlagensicherungssysteme nach der
> Richtlinie 2014/49/EU.

**Erklärung des Leitungsorgans (Art. 6 Abs. 6):** Die Geschäftsführung der BlockSocial UG
(haftungsbeschränkt) bestätigt, dass dieses Whitepaper den Anforderungen des Titels II
MiCA entspricht und dass die darin enthaltenen Informationen nach bestem Wissen redlich,
eindeutig und nicht irreführend sind und keine wesentlichen Auslassungen enthalten.
⟦Die Erklärung gilt erst mit Unterzeichnung der notifizierten Fassung; für diesen Entwurf
ist sie nicht abgegeben.⟧

**Datum der Notifizierung:** ⟦TT.MM.JJJJ⟧ · **Version:** 0.3-ENTWURF (Stand 2026-12-30:
Angaben zum Anbieter, Projektbeschreibung, Risiken, Interessenkonflikte und Beschwerdeweg
ausformuliert; Contract-Angaben an die gehärtete Fassung angepasst)

## Zusammenfassung (Art. 6 Abs. 7)

**Warnhinweise.** Diese Zusammenfassung ist als Einführung in das Krypto-Whitepaper zu
lesen. Eine Entscheidung über den Erwerb des Kryptowerts sollte sich auf das gesamte
Whitepaper stützen und nicht allein auf die Zusammenfassung. Das hier beschriebene Vorhaben
ist kein Angebot und keine Aufforderung zum Kauf von Finanzinstrumenten; ein solches Angebot
könnte nur mittels eines Prospekts oder anderer Angebotsunterlagen nach nationalem Recht
erfolgen. Dieses Whitepaper ist kein Prospekt im Sinne der Verordnung (EU) 2017/1129 und
keine andere Angebotsunterlage nach Unionsrecht oder nationalem Recht.

**Worum es geht.** YEET ist der Utility-Token der Social-Media-Plattform Yeet Social
(justyeet.it), betrieben von der BlockSocial UG (haftungsbeschränkt), Beilngries. Nutzer
sammeln auf der Plattform **Punkte** für Beiträge, Kommentare, Reshares und erhaltene
Trinkgelder. Punkte lassen sich in der App ausgeben oder — einmalig und nur in eine
Richtung — in YEET umwandeln, die dann in der eigenen Wallet des Nutzers liegen.

- Token: **YEET** (Ticker `YEET`, Contract-Adresse ⟦0x… nach Mainnet-Deployment⟧), Utility-Token
  der Social-Plattform Yeet (justyeet.it), auf der **BNB Smart Chain (BEP-20)**.
  **Derzeit Testphase auf dem BNB-Smart-Chain-Testnet (Chain-ID 97):** dort ausgegebene
  Test-YEET haben keinen Wert und werden nicht auf das Mainnet übertragen (Teil J).
- **Feste Höchstmenge: 21.000.000.000 YEET (21 Mrd.)** — im Contract als `MAX_SUPPLY`
  fixiert (kein „Uncapped"). 25 % (Developer/Team/Reserve) werden beim Deploy an die
  Treasury-Adresse ausgegeben; die 75 %-Rewards-Tranche wird ausschließlich bei
  Punkte→YEET-Umwandlungen bis zur Obergrenze gemintet; eine andere Mint-Funktion existiert
  nicht. Minten darf nur eine einzelne **Minter-Rolle** (Backend der Plattform), begrenzt
  durch ein **Tageslimit**; der Eigentümer des Contracts kann das Minting jederzeit
  anhalten, selbst aber nicht minten.
- **Ein Contract, sonst nichts on-chain:** Die gesamte Plattform-Ökonomie (Rewards, Tips,
  Pay-per-View, Gutscheine) läuft als **Punkte** in einem geprüften Off-Chain-Journal der
  Plattform. Die Blockchain wird nur berührt, wenn ein Nutzer Punkte in YEET umwandelt;
  die YEET gehen dann direkt in seine eigene Wallet. Die Plattform verwahrt nichts.
- Funktionen: Trinkgelder (Tips), Pay-per-View-Freischaltungen, Promotionen, Rewards,
  Einweg-Umtausch von Plattform-Punkten in YEET.
- Angebotstyp: **keine öffentliche Emission, kein Verkauf** — YEET wird ausschließlich als
  Aktivitäts-Reward zugeteilt bzw. gegen Plattform-Punkte ausgezahlt; der Note→YEET-Swap
  läuft über eine **eigene Swap-Seite auf justyeet.it** (siehe Eckdaten). Ein Marktpreis
  kann nur an externen Handelsplätzen entstehen; der Anbieter betreibt keine.
- Zielgruppe: ausschließlich **volljährige** Nutzer (Mindestalter 18); eine Umwandlung in
  YEET setzt eine abgeschlossene Altersverifikation voraus.
- Wesentliche Risiken: Totalverlust des Werts, fehlende Liquidität, Abhängigkeit vom
  Fortbestand der Plattform, technische Fehler, Verlust des eigenen Wallet-Schlüssels
  (Teil H).
- Vollständige Kennzahlen: siehe **Teil J — Tokenomics-Eckdaten**.

## Teil A — Angaben zum Anbieter (bzw. zur Person, die die Zulassung beantragt)

| Feld | Angabe |
| --- | --- |
| Name / Rechtsform | BlockSocial UG (haftungsbeschränkt) |
| Eingetragene Anschrift / Sitz | Kratzmühlstr. 14, 92339 Beilngries, Deutschland |
| Registergericht / Registernummer | Amtsgericht Ingolstadt, HRB 11740 |
| Umsatzsteuer-Identifikationsnummer | DE354082556 |
| LEI | ⟦falls vorhanden; sonst „keine"⟧ |
| Kontakt (E-Mail, Website) | info@blocksocial.eu / https://justyeet.it |
| Leitungsorgan | Geschäftsführer: Alexandre Ederer, Stefan Zaunreither (Anschrift wie oben) |
| Geschäftstätigkeit | Entwicklung und Betrieb der Social-Media-Plattform Yeet Social |
| Gründungsdatum | ⟦TT.MM.JJJJ⟧ |
| Finanzlage der letzten 3 Jahre | ⟦bzw. seit Gründung: Eigenkapital, Ergebnis, Finanzierung — aus den Jahresabschlüssen⟧ |
| Zuständige Behörde (Herkunftsmitgliedstaat Deutschland) | Bundesanstalt für Finanzdienstleistungsaufsicht (BaFin) |

## Teil B — Angaben zum Emittenten (falls vom Anbieter verschieden)

Entfällt — Emittent und Anbieter sind identisch (BlockSocial UG). Das Minting erfolgt durch
das Backend der Plattform über die Contract-Rolle `minter` (Funktion `batchMintRewards`),
ausschließlich zur Erfüllung von Punkte→YEET-Umwandlungen. Contract-Eigentümer (`owner`)
ist in der Testnet-Phase der Deployer-Schlüssel des Betreibers; auf dem Mainnet eine
Multisig-Wallet des Betreibers ⟦Adresse, Signer, Schwelle⟧ (das Deploy-Skript lehnt auf dem
Mainnet einen Eigentümer ab, der kein Contract ist).

## Teil C — Angaben zum Betreiber der Handelsplattform (nur bei Admission to Trading)

Entfällt derzeit — es ist keine Zulassung zum Handel beantragt und der Anbieter betreibt
keine Handelsplattform und keine Liquidity-Pools. ⟦Strategie: Wird ein Listing angestrebt,
ist dieser Teil vor dem Antrag mit den Angaben des Handelsplatzbetreibers zu füllen.⟧

## Teil D — Das Kryptowert-Projekt

- **Projektname:** Yeet Social — Social-Media-Plattform unter https://justyeet.it.
- **Was die Plattform bietet:** Beiträge, die nach 24 Stunden verschwinden, und dauerhafte
  Beiträge; Kommentare und Reshares; Audio-Stories bis 60 Minuten; Live-Übertragungen
  direkt im Browser, ohne Zusatzsoftware; Ende-zu-Ende-verschlüsselte Direktnachrichten;
  Übersetzung von Beiträgen, Oberfläche in über 40 Sprachen; Anmeldung per E-Mail oder
  Wallet (WalletConnect), Zwei-Faktor-Anmeldung. Die Plattform ist **nur für Erwachsene**
  (Mindestalter 18); Inhalte ab 18 sehen nur altersverifizierte Nutzer. Eine Android-App
  ist vorbereitet.
- **Zweck des Tokens:** In-App-Ökonomie: Tips an Creator (90/10-Split zugunsten des
  Creators), Pay-per-View-Inhalte, Promotion/Boosts, Aktivitäts-Rewards. In der App werden
  diese Vorgänge in Punkten abgewickelt; YEET ist die auszahlbare, frei übertragbare Form.
- **Beteiligte Personen:** Alexandre Ederer (Geschäftsführer, CEO), Stefan Zaunreither
  (Geschäftsführer ⟦Funktion⟧). ⟦Weitere Teammitglieder, Berater, Dienstleister — mit
  Funktion.⟧ Externe Prüfer des Contracts: ⟦nach Beauftragung⟧.
- **Meilensteine — erreicht:**

  | Zeitpunkt | Meilenstein |
  | --- | --- |
  | September 2026 | Öffentliches Änderungsprotokoll auf der Plattform; Rechtstexte auf Deutsch; Sanktionslisten-Prüfung der Auszahlungsadressen |
  | Oktober 2026 | Interner Code-Audit; Umstellung auf das Punkte-Modell ohne Verwahrung; `YeetToken` mit Minter-Rolle, Tageslimit und Not-Aus; Whitepaper-Entwurf 0.2 |
  | November 2026 | Zwei-Faktor-Anmeldung und zweiter Sicherheitsaudit; Härtung des Contracts (begrenztes Tageslimit, Guardian, getrennte Treasury, Multisig-Pflicht auf dem Mainnet); Plattform nur noch für Erwachsene; Vorbereitung für Google Play |
  | Dezember 2026 | Eingebauter Live-Modus; Altersverifikation mit Prüfung durch einen Menschen in Betrieb |

- **Meilensteine — geplant** (Reihenfolge verbindlich, Termine ⟦Gründer⟧):
  1. Deployment von `YeetToken` auf dem BNB-Smart-Chain-Testnet und Ende-zu-Ende-Test der
     Umwandlung (Antrag, Freigabe, Mint, Explorer-Anzeige, Not-Aus).
  2. Externes Audit des Contracts in der finalen Fassung.
  3. Multisig-Wallet als Eigentümer und Treasury; Vesting für Developer- und Team-Anteil.
  4. Rechtsgutachten zur Einstufung, Notifizierung dieses Whitepapers.
  5. Deployment auf dem Mainnet (neue Contract-Adresse), Start der Umwandlung in YEET.
  6. Start des Note→YEET-Swaps.
- **Mittelverwendung:** Entfällt — es werden keine Mittel eingeworben; es gibt keinen
  Verkauf des Tokens durch den Anbieter.

## Teil E — Öffentliches Angebot / Zulassung zum Handel

| Feld | Angabe |
| --- | --- |
| Art | Kein öffentliches Angebot / kein Sale — Zuteilung nur als Reward bzw. Punkte-Auszahlung (Whitepaper freiwillig; Einstufung als Utility-Token angestrebt) |
| Emissionsvolumen / Höchstmenge | **21.000.000.000 YEET, fix** (Contract-Obergrenze; Rewards-Tranche wird schrittweise bis zur Obergrenze gemintet, darüber hinaus kein Minting). Aufteilung: 10 % Developer (2,1 Mrd.), 10 % Team (2,1 Mrd.), 5 % Reserve (1,05 Mrd.), Rest 75 % (15,75 Mrd.) Rewards-/Community-Pool inkl. Registrierungs-Bonus, Posting-Rewards und Note-Swap-Pool. Details: Teil J. |
| Preis / Preisermittlung | Keine Zeichnung/kein Ausgabepreis; unentgeltliche Zuteilung als Reward. Marktpreis ergibt sich ausschließlich aus Angebot/Nachfrage an externen Handelsplätzen — Yeet hat keinen Einfluss. |
| Zeichnungsfrist | Entfällt — keine Zeichnung. Die Zuteilung läuft fortlaufend, solange die Rewards-Reserve nicht erschöpft ist. |
| Zielgruppe | Registrierte, volljährige Nutzer der Plattform mit abgeschlossener Altersverifikation und selbst verwahrter Wallet |
| Mitgliedstaaten | Die Plattform ist nicht auf einzelne Mitgliedstaaten beschränkt. ⟦Anwalt: Liste für die Notifizierung, Ausschluss von Drittstaaten.⟧ |
| Widerrufsrecht (Art. 13) | Kein Erwerb gegen Entgelt vom Anbieter, daher kein Kaufpreis, der zu erstatten wäre. ⟦Anwalt: bestätigen; bei späterem Verkauf 14 Tage für Kleinanleger.⟧ |
| Verwahrung der eingenommenen Mittel | Entfällt — der Anbieter nimmt weder Geld noch Kryptowerte von Nutzern entgegen. |
| Zahlungsdienstleister / Kryptowerte-Dienstleister | Keine beteiligt. |

## Teil F — Der Kryptowert: Rechte und Pflichten

- **Rechte:** Nutzung innerhalb der Plattform (Tips, PPV, Promotion). **Keine** Dividenden-,
  Stimm-, Rückzahlungs- oder sonstigen Ansprüche gegen den Rechtsträger; kein Anspruch auf
  Rücknahme oder Umtausch in Geld. ⟦Anwalt: Wording prüfen.⟧
- **Übertragbarkeit:** On-Chain-YEET sind ein gewöhnlicher BEP-20-Token und **frei
  übertragbar**; der Contract enthält keine Transfersperren, Blacklists oder Transfergebühren,
  und der Eigentümer kann Transfers nicht anhalten (nur das Minting). **Punkte** dagegen
  sind nicht übertragbar und nicht handelbar; sie können innerhalb der Plattform verwendet
  (Tips, Pay-per-View, Gutscheine) oder einmalig in YEET umgewandelt werden.
- **Bedingungen für Funktionsänderungen:** Der Token-Contract ist **nicht upgradefähig**
  (kein Proxy); seine Regeln (Höchstmenge, Tranchen, Mint-Beschränkung, Obergrenze des
  Tageslimits) sind unveränderlich. Der Eigentümer hat genau vier Stellschrauben:
  Minter-Adresse wechseln, Guardian benennen, Tageslimit innerhalb der festen Obergrenze
  setzen, Minting anhalten/fortsetzen; jede davon löst ein öffentliches Event aus. Auf das
  Eigentum kann nicht verzichtet werden (`renounceOwnership` ist gesperrt), damit der
  Not-Aus nie verloren geht. Änderungen des **Umwandlungsverhältnisses** Punkte→YEET gelten
  nur für künftige Umwandlungen und müssen mindestens **14 Tage vorher** angekündigt werden
  (technisch erzwungen, Teil J; AGB §6). Änderungen der Reward-Regeln (Punkte je Aktivität,
  Tageskappe) werden im öffentlichen Changelog der Plattform angekündigt. ⟦Anwalt:
  Übergangsregel für bereits angesammelte Punkte.⟧
- **Off-Chain-Guthaben (Punkte-Modell):** Aktivität auf der Plattform wird in internen
  **Punkten** geführt und angezeigt (Yeet betreibt **keine** eigene Wallet). Punkte lassen
  sich **1:1 und ausschließlich in eine Richtung** in On-Chain-YEET umtauschen
  (Points → YEET), Auszahlung an eine vom Nutzer **selbst verwahrte, signaturverifizierte
  externe Wallet**. Ein Rücktausch YEET → Punkte ist ausgeschlossen. Yeet nimmt zu keinem
  Zeitpunkt Kundengelder oder -Token in Verwahrung (non-custodial). Voraussetzung für die
  Auszahlung: abgeschlossene **Altersverifikation (18+)** — ein Mensch prüft ein
  Gesichtsfoto und bei Zweifeln einen Ausweis; eine Person, eine Auszahlungsidentität.
  Eine Identitätsfeststellung im geldwäscherechtlichen Sinn findet derzeit nicht statt.
  ⟦Anwalt: Reicht die Altersverifikation als Auszahlungsvoraussetzung, oder ist eine
  Identifizierung nötig?⟧ Alle Transaktionen sind öffentlich im Blockchain-Explorer
  einsehbar. **Auszahlungen werden in der Startphase manuell von einem Admin
  freigegeben** (Betrugs-/Missbrauchsschutz); ohne Freigabe erfolgt keine
  On-Chain-Zahlung, eine Ablehnung erstattet die Punkte. Automatisierte Regeln
  ersetzen diese manuelle Freigabe später. Weitere Bedingungen: Mindestmenge **100 Punkte**
  je Umwandlung; die Zielwallet wird gegen öffentliche **Sanktionslisten** geprüft
  (Treffer → keine Auszahlung); Umwandlungen sind auf den verbleibenden Rewards-Pool
  begrenzt (Teil J, Drain-Schutz). Punkte **verfallen derzeit nicht**. ⟦Anwalt: Rechtsnatur
  des Punkteguthabens (Leistungsanspruch ohne Geldwert), Verjährung/Verfall, Behandlung
  bei Account-Löschung und Plattform-Einstellung — vgl. 09-ledger-und-auszahlung.md §10.⟧

## Teil G — Zugrunde liegende Technologie

- **Netzwerk:** **BNB Smart Chain (BEP-20)**; Konsens: Proof of Staked Authority mit einer
  kleinen, per Stake gewählten Validatormenge (Größenordnung 45 aktive Validatoren; Zahl
  zum Stichtag der Notifizierung erheben). Nutzer benötigen für On-Chain-Aktionen (u. a.
  Swap, Transfers) etwas **BNB zur Deckung der Netzwerkgebühren** (Beispielgröße
  ~0,01 BNB); den Mint einer Umwandlung bezahlt die Plattform.
- **Smart Contract `YeetToken`** (Quelle: `contracts/src/YeetToken.sol`, Solidity 0.8.24,
  OpenZeppelin 5.1.0; 31 automatisierte Tests für den Token, 61 über alle Contracts):
  Standard BEP-20/ERC-20 mit `ERC20Burnable` und `ERC20Permit`, 18 Dezimalstellen,
  **nicht upgradefähig**.
  - Adresse Testnet (Chain-ID 97): ⟦0x… nach Testnet-Deployment⟧ · Adresse Mainnet
    (Chain-ID 56): ⟦0x… nach Mainnet-Deployment⟧.
  - **Höchstmenge** `MAX_SUPPLY` = 21 Mrd.; 25 % beim Deploy an die **Treasury-Adresse**
    (auf dem Mainnet zwingend ein Multisig-Contract); die **75 %-Rewards-Reserve**
    (`REWARD_RESERVE`, 15,75 Mrd.) ist die einzige nach dem Deploy mintbare Menge,
    kumulativ gezählt (`rewardsMinted`) — Burns öffnen sie nicht wieder. Eine andere
    Mint-Funktion existiert nicht.
  - **Rollen:** `owner` (Ownable2Step, zweistufige Übergabe; Mainnet: Multisig) setzt Minter,
    Guardian, Tageslimit und Pause, mintet aber **nie selbst** und kann das Tageslimit nicht
    über `MAX_DAILY_MINT_CAP` = 0,5 % der Rewards-Reserve (78,75 Mio. YEET pro Tag) heben;
    ein Tageslimit von 0 ist nicht zulässig. `guardian` (optional) kann ausschließlich
    pausieren, nicht fortsetzen. `minter` (ein Backend-Schlüssel der Plattform) kann
    ausschließlich `batchMintRewards(address[], uint256[], string[])` aufrufen: max. 200
    Empfänger je Aufruf, Summe ≤ Rewards-Reserve, Summe ≤ **Tageslimit** `dailyMintCap`
    pro UTC-Tag, kein Null-Empfänger, atomar (ein Fehler verwirft den ganzen Aufruf).
  - **Not-Aus:** `setMintingPaused(true)` stoppt das Minting; Transfers der Nutzer sind
    davon **nie** betroffen.
  - **Ereignisse** (öffentlich nachvollziehbar): `RewardMinted`, `MinterUpdated`,
    `GuardianUpdated`, `DailyMintCapUpdated`, `MintingPaused`.
  - Bewusst **nicht** enthalten: Verkaufs-/Presale-Logik, Transfergebühren, Blacklist,
    Proxy/Upgrade, Zugriff des Betreibers auf Nutzerguthaben, Vesting (separat, Teil J).
- **Weitere Contracts:** Keine. Zahlungs-, Escrow- und NFT-Contracts existieren als
  getestete Entwürfe im Quellcode, werden aber **nicht deployt**, solange Zahlungen als
  Punkte abgewickelt werden (siehe 10-testnet-contract.md).
- **Off-Chain-Komponente:** Punkte und deren Bewegungen werden in einem append-only
  **Transaktionsjournal mit Hash-Kette** geführt (jede Buchung referenziert den Hash der
  vorherigen); Saldo und Journal werden regelmäßig automatisch abgeglichen; Nutzer können
  ihr eigenes Journal einsehen und exportieren. Details: Teil J und 09-ledger-und-auszahlung.md.
- **Betriebsphase:** Zuerst **BNB Smart Chain Testnet (Chain-ID 97)**; die Umstellung auf das
  Mainnet (Chain-ID 56) erfolgt nach externem Audit und Multisig-Übergabe mit einem neuen
  Deployment (10-testnet-contract.md §6).
- **Audits:** Externes Contract-Audit: **noch nicht beauftragt** ⟦Prüfer, Datum, Bericht,
  Commit-Hash der geprüften Fassung⟧. Intern: Code-Audit des Backends vom 2026-10-03
  (`docs/audit-2026-10-03.md`) und Sicherheitsaudit vom 2026-11-13
  (`docs/security-audit-2026-11-13.md`); Befunde und ihr Status stehen in den Berichten.

## Teil H — Risiken

Die folgenden Risiken können einzeln oder zusammen dazu führen, dass YEET wertlos wird
oder nicht mehr genutzt werden kann.

1. **Risiken aus dem Anbieter und der Plattform.** YEET hat außerhalb von Yeet Social
   keinen vorgesehenen Verwendungszweck. Stellt die BlockSocial UG den Betrieb ein, wird
   sie insolvent oder verliert die Plattform ihre Nutzer, entfällt dieser Zweck. Der
   Anbieter ist eine kleine Gesellschaft mit zwei Geschäftsführern; der Ausfall einzelner
   Personen kann den Betrieb beeinträchtigen. **Punkte** sind ein Anspruch gegen die
   Plattform und kein Kryptowert: bei einer Einstellung der Plattform können noch nicht
   umgewandelte Punkte verfallen ⟦Anwalt/Gründer: Regelung — z. B. Ankündigungsfrist und
   letzte Umwandlungsmöglichkeit⟧.
2. **Marktrisiken.** Es gibt keinen Marktpreis und keine Zusage, dass je einer entsteht.
   Der Anbieter verkauft keine YEET, stellt keine Liquidität und betreibt keine
   Handelsplätze. Entsteht ein Handel an Plätzen Dritter, kann der Preis stark schwanken
   und auf null fallen; Inhaber finden unter Umständen keinen Käufer. 25 % der Höchstmenge
   liegen nach dem Deploy beim Anbieter und sind derzeit **nicht** durch Vesting gesperrt
   (Teil J); ein Verkauf aus diesem Bestand würde einen Marktpreis belasten.
3. **Technische Risiken.** Der Contract kann trotz Tests Fehler enthalten; ein externes
   Audit steht aus. Er ist nicht upgradefähig — ein Fehler lässt sich nur durch ein neues
   Deployment beheben. Die BNB Smart Chain kann ausfallen, überlastet sein oder ihre Regeln
   ändern. **Kompromittierung des Minter-Schlüssels:** der Schaden ist auf höchstens ein
   Tageslimit der Rewards-Reserve begrenzt; Eigentümer oder Guardian können pausieren, der
   Eigentümer den Schlüssel wechseln. **Kompromittierung des Eigentümer-Schlüssels:** der
   Angreifer könnte den Minter austauschen und das Tageslimit bis zur festen Obergrenze
   anheben; deshalb ist auf dem Mainnet eine Multisig vorgeschrieben. Transfers und
   Auszahlungen sind endgültig; ein Rückruf ist nicht möglich.
4. **Risiken der eigenen Verwahrung.** YEET liegen in der Wallet des Nutzers. Wer seinen
   Schlüssel verliert oder weitergibt, verliert den Zugriff endgültig; der Anbieter kann
   nichts wiederherstellen. Gibt der Nutzer eine falsche Zielwallet an, ist die Auszahlung
   verloren. Das Punkteguthaben liegt dagegen in der Datenbank der Plattform; ein
   Datenverlust wird durch tägliche Sicherungen und das Journal mit Hash-Kette begrenzt,
   ist aber nicht ausgeschlossen.
5. **Risiken aus der Netzwerkwahl.** Die BNB Smart Chain wird von wenigen Validatoren
   betrieben und ist eng mit einem einzelnen Unternehmensumfeld verbunden. Behördliche
   Maßnahmen gegen dieses Umfeld, Ausfälle oder Zensur durch Validatoren können die
   Übertragbarkeit von YEET beeinträchtigen. Ein Wechsel des Netzwerks wäre nur über einen
   neuen Contract und einen Umtausch möglich.
6. **Operative Risiken des Belohnungssystems.** Rewards werden automatisch halbiert,
   sobald der Auszahlungs-Pool unter 10 % seines Basiswerts fällt. Eine Umwandlung kann
   abgelehnt oder verzögert werden (manuelle Freigabe, Sanktionsprüfung, Tageslimit,
   erschöpfter Pool, pausiertes Minting). Das Umwandlungsverhältnis kann mit 14 Tagen
   Vorlauf geändert werden; Reward-Regeln können sich ändern. Konten, die das System
   missbrauchen (Mehrfachkonten, automatisierte Aktivität), können gesperrt werden.
7. **Testnet-Phase.** Test-YEET auf der Testkette haben keinen Wert und keine Beziehung zum
   späteren Mainnet-Token; Testdaten können zurückgesetzt werden. Ob während der Testphase
   gesammelte Punkte zum Mainnet-Start anerkannt werden, ist noch nicht entschieden (Teil J).
8. **Rechtliche und steuerliche Risiken.** Die Einstufung als Utility-Token ist angestrebt,
   aber nicht durch ein Rechtsgutachten oder eine Behörde bestätigt. Eine abweichende
   Einstufung — des Tokens oder des Punkteguthabens — kann Zulassungspflichten auslösen und
   dazu führen, dass Funktionen eingeschränkt oder eingestellt werden. Künftige
   Level-2/Level-3-Maßnahmen zu MiCA können die Anforderungen ändern. Der Erhalt, die
   Umwandlung und die Veräußerung von Punkten und YEET können steuerpflichtig sein; dafür
   ist der Nutzer selbst verantwortlich.
9. **Risiken aus der Altersverifikation.** Ohne abgeschlossene Altersverifikation ist keine
   Umwandlung möglich. Die Prüfung verarbeitet ein Gesichtsfoto und gegebenenfalls ein
   Ausweisdokument; eine Ablehnung oder Verzögerung liegt im Ermessen der Prüfer.

## Teil I — Nachhaltigkeitsangaben (Art. 6 Abs. 1 lit. j, ESMA-RTS)

**Konsensmechanismus und Anreize.** YEET nutzt die BNB Smart Chain. Deren Konsens ist
Proof of Staked Authority: eine kleine Zahl von Validatoren, gewählt nach hinterlegtem und
delegiertem BNB, erzeugt reihum Blöcke. Es gibt kein Mining und keinen Wettbewerb um
Rechenleistung; der Energiebedarf entspricht im Wesentlichen dem Dauerbetrieb der
Validator- und Kandidaten-Server. Validatoren erhalten die Transaktionsgebühren der von
ihnen erzeugten Blöcke; Fehlverhalten wird durch Abzug vom hinterlegten Einsatz bestraft.
Der Token selbst verursacht nur die Transaktionen, die er auslöst: Sammel-Mints der
Plattform (bis zu 200 Empfänger je Transaktion) und Transfers der Inhaber.

Pflichtindikator: **jährlicher Gesamtenergieverbrauch des Konsensmechanismus (kWh)**;
liegt dieser über 500.000 kWh/Jahr, zusätzlich u. a. Anteil erneuerbarer Energien,
Energieintensität je Transaktion, THG-Emissionen.

| Indikator | Wert | Quelle |
| --- | --- | --- |
| Energieverbrauch p. a. (kWh) | ⟦zu erheben⟧ | ⟦CCRI oder eigene Erhebung, Stichtag⟧ |
| Erneuerbaren-Anteil | ⟦falls > 500.000 kWh⟧ | ⟦…⟧ |
| Energieintensität / Tx | ⟦…⟧ | ⟦…⟧ |
| THG-Emissionen Scope 1 / Scope 2 | ⟦…⟧ | ⟦…⟧ |
| Anteil des Projekts am Netz | ⟦eigene Transaktionen ÷ Netztransaktionen⟧ | eigene Zähler |

Die Werte sind **noch nicht erhoben**. Methodik (CCRI-Bottom-up für
Proof-of-Staked-Authority), Indikatorliste und Rechner liegen vor:
[11-nachhaltigkeitsindikatoren.md](11-nachhaltigkeitsindikatoren.md);
`tools/sustainability.py` erzeugt diese Tabelle aus `tools/bsc-inputs.json`, sobald dort
erhobene statt geschätzter Eingaben stehen. Vergleich mit anderen Netzwerken:
[03-chain-assessment.md](03-chain-assessment.md).

## Teil J — Tokenomics-Eckdaten

> Stand 2026-12-30: Eckdaten festgelegt und im Smart Contract `YeetToken` umgesetzt
> (Teil G); Deploy **zuerst auf dem BNB-Smart-Chain-Testnet**, Mainnet nach Audit und
> Multisig-Übergabe. Der Note→YEET-Swap läuft über eine **eigene Seite auf justyeet.it**
> (`/swap.html`); Swaps sind bis zum Mainnet-Start gesperrt (Start wird angekündigt).
> Technisches Design: `docs/swap-note-to-yeet.md`.

### Token

| Feld | Wert |
| --- | --- |
| Name / Ticker | Yeet Token / `YEET` |
| Chain / Standard | BNB Smart Chain, BEP-20 |
| Dezimalstellen | 18 (BEP-20-Standard) |
| **Höchstmenge** | **21.000.000.000 YEET — FIX** (`MAX_SUPPLY`); 25 % beim Deploy, 75 % Rewards-Tranche nur per `batchMintRewards` bis zur Obergrenze (`REWARD_RESERVE`), keine weitere Mint-Funktion |
| Mint-Berechtigung | nur die Rolle `minter` (Backend-Schlüssel), begrenzt durch Tageslimit `dailyMintCap` (Startwert 1.000.000 YEET/Tag; vom Eigentümer anpassbar, höchstens 78.750.000 YEET/Tag = 0,5 % der Rewards-Reserve, nie 0); Eigentümer kann Minting pausieren und den Minter wechseln, mintet nie selbst; ein optionaler Guardian kann nur pausieren |
| Eigentümer (`owner`) | Testnet: Deployer-Schlüssel des Betreibers; Mainnet: **Multisig** ⟦Adresse, Signer, Schwelle⟧ (zweistufige Übergabe; Verzicht auf das Eigentum ist gesperrt) |
| Treasury | Empfänger der 25 % beim Deploy; Testnet: Deployer; Mainnet: zwingend ein Multisig-Contract |
| Upgradefähigkeit | keine (kein Proxy); Regeln sind nach Deploy unveränderlich |
| Verwahrung | non-custodial — Yeet hält niemals Wallets/Token für Kunden |
| Netzwerk-Phase | **Testnet (Chain-ID 97)**, bis externes Audit und Multisig-Übergabe abgeschlossen sind; danach Mainnet (Chain-ID 56) mit neuer Contract-Adresse; Test-YEET werden nicht migriert |

### Verteilung der Höchstmenge (21 Mrd.)

| Empfänger | Anteil | Menge | Hinweis |
| --- | --- | --- | --- |
| Developer | 10 % | 2.100.000.000 | **noch kein Vesting** — vor dem Mainnet einzurichten (Vorschlag: 12 Mon. Cliff + linear 24–48 Mon., on-chain) |
| Team | 10 % | 2.100.000.000 | **noch kein Vesting** — wie Developer; Team verzichtet auf alte Note-Coins → kein Team-Swap |
| Reserve | 5 % | 1.050.000.000 | Liquidität, Listings, Notfälle |
| Rewards-/Community-Pool | 75 % | 15.750.000.000 | speist Registrierungs-Bonus, Posting-Rewards, Note-Swap-Pool u. a. |

### Off-Chain-Belohnungssystem (Punkte) — so läuft es ohne Blockchain

Alle Aktivität wird in **Punkten** geführt. Punkte sind ein internes Guthaben der Plattform
(kein Kryptowert, keine Wallet, nicht übertragbar). Jede Bewegung wird in derselben
Datenbanktransaktion in ein **append-only Journal mit Hash-Kette** geschrieben; Saldo und
Journal werden automatisch abgeglichen. Das System benötigt keine Blockchain-Verbindung —
die Chain wird ausschließlich bei der Auszahlung einer Umwandlung berührt (nachgewiesen
in 10-testnet-contract.md §1).

**Punkte entstehen** (Stand 2026-12-30; Werte per Konfiguration anpassbar, Änderungen
werden im Changelog angekündigt):

| Pfad | Punkte | Bedingung |
| --- | --- | --- |
| Artikel veröffentlicht | **10** | Text ≥ 120 Zeichen; Entwürfe/Kurzposts erhalten nichts |
| Kommentar | **1** | sichtbarer Post |
| Reshare | **2** | einmal je Post, nur Live-/öffentliche Posts |
| Tageskappe | **max. 1.000 P/Tag und Nutzer** | für alle Aktivitäts-Rewards zusammen |
| Reward-Taper | ×0,5 | sobald der Auszahlungs-Pool unter 10 % seines Basiswerts fällt |
| Registrierungs-Bonus | **1.000 P**, einmalig | E-Mail-Double-Opt-in **und** abgeschlossene Altersverifikation (18+); nur die ersten 100.000 Nutzer (max. 100.000.000 P); vom Taper ausgenommen |
| Tip erhalten / Pay-per-View-Erlös | 90 % des Betrags | 10 % Plattformgebühr |
| Gutschein (Paper Wallet) eingelöst | gesperrter Betrag | Einlösung per Claim-Code |

(Im Code vorgesehene, derzeit **nicht aktive** Regeln: Like 1 P, täglicher Login 2 P; der
frühere NFT-Mint-Reward ist deaktiviert.)

**Punkte werden verwendet** (in-app, ohne Chain):

| Verwendung | Abbuchung | Gegenbuchung | Gebühr |
| --- | --- | --- | --- |
| Tip an Creator (Post, Profil, DM, Live) | −X | Creator +0,9 X | 0,1 X |
| Pay-per-View-Freischaltung | −Preis, erst nach ausdrücklicher Zustimmung (Consent-Protokoll) | Autor +0,9 Preis | 0,1 Preis |
| Paper-Wallet-Gutschein | Aussteller −Betrag (gesperrt, stornierbar bis zur Einlösung) | Einlöser +Betrag | — |
| Live-Promotion | −Preis | — (Plattformleistung; Erstattung bei Absage) | 100 % |

**Umwandlung Punkte → YEET** (der einzige Weg aus dem Punktesystem):

| Regel | Wert |
| --- | --- |
| Verhältnis | **1 Punkt = 1 YEET** (versioniert; Änderungen nur für künftige Umwandlungen, **≥ 14 Tage** vorab angekündigt, öffentlich unter `GET /api/v1/points/rate`) |
| Richtung | **Einweg** — YEET → Punkte ist nicht möglich |
| Mindestmenge | **100 Punkte** je Umwandlung |
| Zielwallet | ausschließlich eine vom Nutzer **selbst verwahrte**, per Signatur verknüpfte externe Wallet; Sanktionslisten-Prüfung |
| Voraussetzung | abgeschlossene Altersverifikation (18+) |
| Ablauf | Punkte sofort abgebucht → „wartet auf Freigabe" → Admin-Freigabe → Batch-Mint durch die Minter-Rolle (≤ 200 Empfänger je Transaktion, Tageslimit) → Transaktions-Hash im Journal; Ablehnung erstattet die Punkte |
| Transparenz | eigenes Journal (Ansicht/Export), öffentlicher Pool-Status, Explorer-Link je Auszahlung |

### Punkte & Rewards — Kurzfassung

| Regel | Wert |
| --- | --- |
| Anzeige | Alle Guthaben werden als **Punkte** dargestellt; keine Wallet auf der Plattform |
| Punkte → YEET | **1 Punkt = 1 YEET**, Einweg, min. 100 Punkte, Auszahlung nur an selbst verwahrte, verifizierte Wallet; Altersverifikation erforderlich |
| YEET → Punkte | **nicht möglich** |
| Registrierungs-Bonus | **1.000 Punkte** für die **ersten 100.000** Registrierungen nach Double-Opt-in **und** Altersverifikation — **gebührenfrei** (max. 100.000.000 Punkte) |
| Posting-Reward | **10 Punkte** pro Artikel ≥ 120 Zeichen (Kommentar 1, Reshare 2); **Tages-Cap 1.000 Punkte/User** (anpassbar) |
| Tips | implementiert (Punkte); **90/10-Split** zugunsten des Creators |

### Gebühren (Plattform)

| Quelle | Gebühr |
| --- | --- |
| Tips, Pay-per-View | **10 % Plattform-Anteil** (in Punkten erfasst, fließt dem Auszahlungs-Pool zu — Fee-Recycling) |
| Live-Promotion | 100 % Plattformleistung |
| Registrierungs-Bonus, Punkte→YEET-Umwandlung | **0 % (gebührenfrei)**; Netzwerkgebühr des Mints trägt die Plattform (Minter-Wallet) |
| Netzwerk | BNB-Gasgebühren eigener Transaktionen (Swap, Transfers) trägt der Nutzer; ~0,01 BNB (Beispiel) für den Swap |

### Note → YEET Swap (eigene Seite auf justyeet.it)

| Feld | Wert |
| --- | --- |
| Kurs | **100 Note-Coins : 1 YEET** (100 Note → 1 YEET) |
| Umsetzung | **eigene öffentliche Swap-Seite** auf justyeet.it (`/swap.html`), Einweg-Deposit-Bridge über eigenen Note-Fullnode (Design: `docs/swap-note-to-yeet.md`); Swaps gesperrt bis zum Contract-Start, Start wird überall angekündigt. Netzwerkgebühren (NOTE-Tx, BNB-Gas) trägt der User. |
| Team-Coins | Team verzichtet auf zuvor geminte Note-Coins → **kein Swap alter Team-Coins** |
| Note-Menge (Schätzung) | bis zu **50.000.000.000 Note** (⟦exakte swap-berechtigte Menge⟧) |
| Swap-Pool | max. **500.000.000 YEET** (50 Mrd. Note ÷ 100) — ca. **2,4 % der 21 Mrd.**, aus dem Rewards-/Community-Pool. Reicht selbst bei vollständigem Swap aller Note-Coins. |

### Reserve-/Drain-Schutz & Auszahlungsfreigabe

Punkte können nicht „leerlaufen" (sie werden je Reward neu erzeugt) — endlich ist
der **On-Chain-Auszahlungs-Pool** (Rewards-/Community-Anteil). Damit dieser nicht
einseitig entleert wird:

| Mechanismus | Wirkung |
| --- | --- |
| **Manuelle Auszahlungsfreigabe** | Jede Points→YEET-Auszahlung wird zunächst als „wartet auf Freigabe" eingereiht; erst nach Admin-Freigabe zahlt der Minter aus. Ablehnung erstattet die Punkte. (Startphase; später regelbasiert.) |
| **Fee-Recycling** | Die 10 % Plattform-Gebühren fließen als Reserve zurück in den effektiven Pool — ein aktives Ökosystem füllt nach, was Auszahlungen abziehen. |
| **Drain-Guard** | Auszahlungen, die den verbleibenden Pool übersteigen würden, werden abgelehnt (`CONVERSION_POOL_EXHAUSTED`). |
| **Reward-Taper** | Sinkt der Pool unter einen Schwellwert (Standard 10 %), wird die Reward-Ausgabe automatisch reduziert (Standard-Faktor 0,5). |
| **On-Chain-Tageslimit** | Der Contract lässt der Minter-Rolle pro UTC-Tag höchstens `dailyMintCap` zu; was nicht mehr ins Tagesbudget passt, wartet automatisch auf den nächsten Tag. Ein kompromittierter Minter-Schlüssel kann damit höchstens ein Tageslimit minten. |
| **Not-Aus** | Eigentümer oder Guardian können das Minting jederzeit anhalten (`setMintingPaused`), fortsetzen kann nur der Eigentümer; Umwandlungen bleiben dann in der Warteschlange, Punkte gehen nicht verloren. Transfers der Nutzer sind nie betroffen. |
| **Sanktions-Screening** | Jede Zielwallet wird vor der Auszahlung gegen öffentliche Sanktionslisten geprüft (täglich aktualisiert); Treffer werden nicht ausgezahlt. |
| **Transparenz** | Öffentlicher Pool-Status via `GET /api/v1/tokens/pool` (Basis, recycelte Fees, ausgezahlt, Rest); On-Chain `rewardsRemaining()` und `dailyRemaining()`. |

Alle Backend-Parameter sind per Env konfigurierbar (`YEET_CONVERSION_POOL`,
`YEET_REWARD_RESERVE`, `YEET_TAPER_THRESHOLD_PCT`, `YEET_TAPER_FACTOR`); der effektive
Pool ist zusätzlich auf die On-Chain-Reserve gedeckelt, damit Gebühren-Recycling nie mehr
zusagt, als der Contract minten kann.

### Testnet-Phase und Mainnet-Umstellung

| Phase | Chain | Was gilt |
| --- | --- | --- |
| **Testnet** (Deployment steht unmittelbar bevor) | BNB Smart Chain Testnet (97) | Punktesystem produktiv; Umwandlungen zahlen **Test-YEET ohne Wert** aus; Minter = Deployer zulässig; Zweck: Ablauf, Freigabe, Not-Aus und Explorer-Anzeige unter Realbedingungen prüfen |
| **Später: Mainnet** | BNB Smart Chain (56) | Voraussetzungen: externes Audit, Multisig als Eigentümer und Treasury, Minter ≠ Deployer, Eigentümer und Treasury (Deploy-Skript erzwingt es), Tageslimit gesetzt; neue Contract-Adresse; Umwandlungen während der Umstellung pausiert; Test-YEET werden **nicht** migriert |

⟦Entscheidung Gründer: Werden während der Testnet-Phase angesammelte **Punkte** zum Mainnet-Start
anerkannt (Umwandlung 1:1 in Mainnet-YEET) oder zurückgesetzt? Empfehlung: anerkennen — die
Punkte sind der Anspruch, die Test-YEET nur der Testlauf; vor Start in AGB und Changelog festlegen.⟧

### Offene Punkte vor dem Mainnet

- **Externes Audit** des Contracts und **Multisig-Übergabe** stehen aus. `YeetToken` selbst
  ist fertig (Minter-Rolle, Pflicht-Tageslimit mit fester Obergrenze, Not-Aus mit Guardian).
- **Vesting** für Developer- und Team-Anteil fehlt noch: die 25 % liegen nach dem Deploy
  ungesperrt bei der Treasury-Adresse (auf dem Mainnet zwingend ein Multisig). Entschieden
  ist: Rewards werden gemintet, nicht vorgemintet — es gibt keinen Hot-Bestand des Pools in
  einer Wallet.
- **Rechtliche Prüfung** und NCA-Notifizierung; die Einstufung als Utility-Token ist
  **angestrebt, nicht bestätigt** — keine Aussage „MiCA-konform" vor dem Rechtsgutachten.
- Automatisierte Freigaberegeln für Umwandlungen (Betragsgrenzen, Kontoalter) als Ersatz der
  manuellen Freigabe; Höhe des Tageslimits für das Mainnet.
- Umgang mit Testnet-Punkten beim Mainnet-Start (siehe oben).
- Nachhaltigkeitsindikatoren erheben (Teil I).

## Anhang: Interessenkonflikte, anwendbares Recht, Beschwerdeweg

**Interessenkonflikte.**

- Der Anbieter erhält **10 %** jedes Trinkgelds und jeder Pay-per-View-Freischaltung sowie
  100 % der Entgelte für Live-Promotion (in Punkten). Die Gebühren aus Trinkgeldern und
  Pay-per-View fließen dem Auszahlungs-Pool zu.
- Dem Anbieter und seinem Team sind **25 % der Höchstmenge** zugeordnet (10 % Developer,
  10 % Team, 5 % Reserve). Solange kein Vesting eingerichtet ist, kann der Anbieter über
  diesen Bestand frei verfügen.
- Der Anbieter legt die Reward-Regeln, das Umwandlungsverhältnis (mit 14 Tagen Vorlauf) und
  das Tageslimit fest, gibt Umwandlungen frei oder lehnt sie ab und kann das Minting
  anhalten. Er entscheidet damit über Umfang und Zeitpunkt der Ausgabe neuer YEET.
- Das Team verzichtet auf den Swap früher geminter Note-Coins (Teil J).
- Weitere Interessenkonflikte: ⟦Gründer: Beteiligungen, Vergütungen in YEET, Beziehungen zu
  Handelsplätzen oder Dienstleistern — oder „keine"⟧.

**Zuständige Behörde.** Bundesanstalt für Finanzdienstleistungsaufsicht (BaFin),
Deutschland (Herkunftsmitgliedstaat des Anbieters).

**Beschwerden.** Beschwerden zum Token, zu Punkten oder zu einer Umwandlung nimmt der
Anbieter per E-Mail an info@blocksocial.eu oder per Post an die Anschrift in Teil A
entgegen. Der Eingang wird bestätigt; eine Antwort erfolgt innerhalb von ⟦Frist, z. B.
15 Arbeitstagen⟧. Die Europäische Kommission stellt eine Plattform zur
Online-Streitbeilegung bereit (https://ec.europa.eu/consumers/odr). Der Anbieter ist weder
bereit noch verpflichtet, an Streitbeilegungsverfahren vor einer
Verbraucherschlichtungsstelle teilzunehmen.

**Anwendbares Recht und Gerichtsstand.** Es gilt das Recht der Bundesrepublik Deutschland
unter Ausschluss des UN-Kaufrechts. Zwingende verbraucherschützende Bestimmungen des
Staates, in dem der Nutzer seinen gewöhnlichen Aufenthalt hat, bleiben unberührt. Für
Kaufleute, juristische Personen des öffentlichen Rechts und öffentlich-rechtliche
Sondervermögen ist Ingolstadt ausschließlicher Gerichtsstand (AGB §14).

## Verbleibende Platzhalter

Alles, was in diesem Entwurf noch in `⟦…⟧` steht, nach dem, der es liefern muss.

| Wer | Was | Wo |
| --- | --- | --- |
| Gründer | Gründungsdatum, LEI (oder „keine"), Finanzlage seit Gründung | Teil A |
| Gründer | Funktion des zweiten Geschäftsführers, weitere Beteiligte | Teil D |
| Gründer | Termine der geplanten Meilensteine | Teil D |
| Gründer | Multisig: Adresse, Signer, Schwelle | Teil B, Teil J |
| Gründer | Weitere Interessenkonflikte, Antwortfrist für Beschwerden | Anhang |
| Gründer | Entscheidung: Listing angestrebt? | Teil C |
| Gründer | Entscheidung: Testnet-Punkte zum Mainnet-Start anerkennen? | Teil J |
| Gründer | Exakte swap-berechtigte Note-Menge | Teil J |
| Technik (nach Deployment) | Contract-Adressen Testnet und Mainnet | Zusammenfassung, Teil G |
| Technik | Nachhaltigkeitsindikatoren mit Stichtag und Quellen | Teil I |
| Externer Prüfer | Audit-Bericht mit Commit-Hash | Teil G |
| Anwalt | Wording der Rechte, Übergangsregel für Punkte, Rechtsnatur und Verfall der Punkte | Teil F |
| Anwalt | Reicht die Altersverifikation als Auszahlungsvoraussetzung? | Teil F |
| Anwalt | Mitgliedstaaten, Widerrufsrecht | Teil E |
| Anwalt + Gründer | Regelung bei Einstellung der Plattform | Teil H |
| Geschäftsführung | Erklärung des Leitungsorgans unterzeichnen, Datum der Notifizierung | Pflichthinweise |
