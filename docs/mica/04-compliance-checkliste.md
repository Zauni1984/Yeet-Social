# 04 — MiCA-Compliance-Checkliste (Yeet / YEET)

**Status: ENTWURF** · Spalten „Owner"/„Status" bei Bearbeitung pflegen.
Legende: ☐ offen · ◐ in Arbeit · ☑ erledigt

## A. Strategische Vorentscheidungen (blockieren alles Weitere)

| ☐ | Aufgabe | Owner | Status |
| --- | --- | --- | --- |
| ☐ | Tokenisierungsstrategie festlegen: Verkauf? Listing? nur Rewards? | Gründer | offen |
| ☐ | Ledger-Modell entscheiden (non-custodial / Punkte-Modell / CASP) — Assessment §4 | Gründer + Anwalt | offen |
| ☐ | Rechtsträger + Sitzland bestätigen (→ zuständige NCA: BaFin/FMA/…) | Gründer | offen |
| ☐ | Kryptorechtliche Kanzlei mandatieren, Assessment validieren | Gründer | offen |

## B. Sofort umsetzbar (unabhängig von A)

Funktionsanpassungen F1–F8 sind in [06-leitplanken-validierung.md](06-leitplanken-validierung.md) §8 begründet.

| ☐ | Aufgabe | Owner | Status |
| --- | --- | --- | --- |
| ☐ | Status quo einfrieren: kein Token-Verkauf, keine projektseitigen Liquidity-Pools, kein Listing bis Freigabe | Alle | offen |
| ☐ | Token-Marketing-Regeln: fair, klar, nicht irreführend; keine Rendite-Versprechen; Kennzeichnung als Werbung | Marketing | offen |
| ☑ | **F4** — fiktiven YEET-Kurs (hartcodiert) aus dem Header entfernt; „Utility-Token · kein Marktpreis" statt Fake-Preis | Dev | erledigt (dieser PR) |
| ☑ | **F5** — irreführenden Fake-NFT-Mint (Junk-Tx + „NFT Minted!") deaktiviert; „NFT/verkaufen"-Wording entschärft | Dev | erledigt (dieser PR) |
| ☑ | Chain-ID-Inkonsistenz klären (Login/Mint 0x61 Testnet vs. Reward-Minting Chain 56) | Dev | erledigt — Frontend `window.YEET_CHAIN` (0x38) + Backend `YEET_CHAIN_ID` (Default 97 in der Testnet-Phase, [10](10-testnet-contract.md)); `contracts/.env.example` bleibt bewusst auf 97 für Testnet-Deploys |
| ◐ | **F8** — Token-Contract-Härtung: Supply-Cap, Mint nur Multisig, Owner-Funktionen minimiert; Audit | Dev | Dev erledigt: `YeetToken` 21-Mrd.-Cap, 75 %-Reward-Reserve nur per `batchMintRewards` (kumulativer Deckel), **Minter-Rolle** (Backend-Key kann nur minten, Owner mintet nie), **Tages-Cap** `dailyMintCap` (Pflicht, max. 0,5 % der Reserve), **Not-Aus** `setMintingPaused` (auch durch Guardian), `Ownable2Step` ohne `renounceOwnership`, 25 % an getrennte Treasury, Mainnet-Deploy nur mit Multisig, 61 Tests; Deploy nur Token, zuerst Testnet ([10](10-testnet-contract.md)). Offen: Ownership → Multisig, externes Audit
| ☑ | **F6** — Sanktions-Screening der Zieladressen vor jedem Batch-Mint | Dev | erledigt — `services/sanctions.rs`: OFAC-SDN-Kryptoadressen (täglich), Prüfung beim Wallet-Verknüpfen, bei Punkte→YEET und im Batch-Mint (Treffer → `failed` + Grund, Admin-Queue); fail-closed bis Liste geladen. Doku: `docs/sanktions-screening.md` |
| ◐ | Dokumentation Off-Chain-Ledger ↔ On-Chain-Token (Anspruch, Umtausch, Auszahlung) | Dev + Anwalt | Dev erledigt: [09-ledger-und-auszahlung.md](09-ledger-und-auszahlung.md) (Buchungsebenen, Gutschrifts-/Verwendungspfade, Zustandsautomat der Umwandlung, Batch-Mint, Ledger-Abstimmung, Dev-Lücken D1–D7). **Anwalt:** Prüfpunkte A1–A9, A1 (AGB §1/§6 am 2. Okt. 2026 auf das Punkte-Modell umgeschrieben, Wortlaut prüfen) |

## B2. Umsetzung Non-Custodial-Modell (nach Strategie-/Rechtsfreigabe — F1–F3, F7)

| ☐ | Aufgabe | Owner | Status |
| --- | --- | --- | --- |
| ☑ | **Punkte-Modell** — `yeet_token_balance` = Punkte; Rewards gutgeschrieben statt auto-gemintet; Auto-Mint der Engagement-Rewards gestoppt (Migration 0038) | Dev | erledigt (dieser PR) |
| ☑ | **One-way Conversion** — `POST /api/v1/points/convert` (Punkte→YEET an verifizierte externe Wallet, kein Rückweg) | Dev | erledigt (dieser PR) |
| ☑ | **Eigene Wallets raus** — Frontend generiert keine Wallet/Seed mehr bei Registrierung; Backend ignoriert `wallet_address` beim Register; Wallet nur noch via Link-Flow | Dev | erledigt (dieser PR) |
| ☐ | **F1/F2** — On-Chain-YEET-Zahlungen strikt Wallet↔Wallet (nach Contract-Deploy) | Dev + Anwalt | offen |
| ☐ | **F3** — Paper Wallets als On-Chain-Escrow (kein Admin-Sweep, nicht upgradeable) + Betrags-/Rate-Limits; Alt-Ledger einfrieren | Dev | offen |
| ◐ | **F7** — PPV-Verbraucher-Consent (Widerrufsrecht) + AGB (Account-/Punkteübertragungsverbot) | Dev + Anwalt | Dev erledigt: Consent-Dialog vor jedem PPV-Kauf (ausdrückliches Verlangen + Kenntnisnahme Erlöschen, § 356 Abs. 5 BGB; DE/EN wie die AGB), Version/Zeit/Sprache auf `ppv_unlocks` (Migration 0051), Server lehnt ohne Consent ab (`CONSENT_REQUIRED`), Bestätigung auf dauerhaftem Datenträger per E-Mail + Beleg unter „Token Tips → Pay-per-View-Käufe“ (`GET /api/v1/me/ppv-unlocks`); AGB §3 Übertragungsverbot, §6 PPV-Kauf + Widerrufsbelehrung (DE/EN). **Anwalt:** Texte prüfen (Muster-Widerrufsbelehrung, Widerrufsformular) |
| ◐ | `YeetPayments`- und `PaperWalletEscrow`-Contracts entwickeln + externes Audit | Dev | Design + Sourcen + Tests erstellt und **grün** (`contracts/src`, Doc 07); externes Audit offen |
| ☑ | Contracts kompilieren (`forge build`) + Tests grün (`forge test`) | Dev | erledigt — `forge build` + `forge test`: **45/45 Tests grün** (nach Umstellung von `YeetToken` auf 21 Mrd./Reward-Reserve, 15 Token-Tests) (Forge 1.8.4, solc 0.8.24, OpenZeppelin 5.1.0, forge-std). Drei Tests in `PaperWalletEscrow.t.sol` waren fehlerhaft geschrieben (nicht die Contracts), korrigiert. Lint-Befunde für das Audit in Doc 07 §6a. OZ ≥ 5.2 braucht `evm_version = cancun` (`mcopy`) — in `foundry.toml` vermerkt |
| ☑ | `Deploy.s.sol` um `YeetPayments` + `PaperWalletEscrow` erweitern | Dev | erledigt (dieser PR) |
| ☐ | Nach Deploy: Ownership → Multisig übertragen (Ownable2Step, transferOwnership + acceptOwnership) | Dev | offen |
| ☑ | Backend-Indexer geplant + Migration 0037 (idempotente Event-Verarbeitung); Rust-Skeleton in Doc 08 | Dev | Design erledigt; Wiring nach Contract-Deploy |
| ☑ | Chain-ID-Inkonsistenz behoben (Frontend `window.YEET_CHAIN` + Backend `YEET_CHAIN_ID`, Default Mainnet) | Dev | erledigt |
| ☑ | WalletConnect v2 + injected Provider (MetaMask/Trust) für Auszahlung & On-Chain-Tips | Dev | erledigt — Provider-Broker `window.YeetWallet`, WalletConnect-Login (QR/Deep Link), alle Signatur-Pfade (Login, Wallet verknüpfen, E2EE) laufen über den aktiven Provider; Konfiguration per `WALLETCONNECT_PROJECT_ID` (`docs/walletconnect.md`). On-Chain-Tips selbst folgen mit dem Contract-Deploy (F1/F2) |
| ☑ | Conversion-Flow Punkte→YEET über bestehende Batch-Mint-Infrastruktur | Dev | erledigt — `POST /api/v1/points/convert` → `token_rewards` (`kind='conversion'`, `awaiting_approval`) → Admin-Freigabe → stündlicher Batch-Mint mit F6-Screening; Zustandsautomat und Abstimmung in [09-ledger-und-auszahlung.md](09-ledger-und-auszahlung.md) §6–8; Journal-Lücken D1/D6/D7 geschlossen (`/admin/ledger/reconcile`, täglicher Abgleich) |

## C. Bei Angebot/Listing (auslösende Ereignisse: Sale, CEX/DEX-Listing, Pool)

| ☐ | Aufgabe | Owner | Status |
| --- | --- | --- | --- |
| ◐ | Whitepaper finalisieren (Dokument 02, alle ⟦Platzhalter⟧) | Anwalt + Gründer | Dev-Teil erledigt (v0.3, 2026-12-30: alle Teile ausformuliert, Anbieterangaben aus dem Impressum, Risiken, Interessenkonflikte, Beschwerdeweg; Contract-Angaben auf Stand der gehärteten Fassung); offen: die Tabelle „Verbleibende Platzhalter" am Ende von Dokument 02 |
| ◐ | Nachhaltigkeitsindikatoren erheben (CCRI/ESMA-Methodik, gewählte Chain) | Dev | Dev-Teil erledigt (13. Nov.): Methodik, Indikatorliste und Rechner in [11-nachhaltigkeitsindikatoren.md](11-nachhaltigkeitsindikatoren.md) + `tools/`; offen: Werte erheben (CCRI-API-Key oder eigene Erhebung, Anleitung Abschnitt 4) |
| ☐ | iXBRL-Fassung erstellen (ESMA-RTS maschinenlesbares Format) | Anwalt/Dienstleister | offen |
| ☐ | NCA-Notifizierung ≥ 20 Arbeitstage vor Veröffentlichung (Art. 8) | Anwalt | offen |
| ☐ | Whitepaper auf Website veröffentlichen; ESMA-Register | Dev | offen — erst nach Finalisierung und NCA-Notifizierung (Zeilen oben); technisch: statische Seite wie `/api.html`, CD-Kopie in den Docroot (ein PR) |
| ☐ | Widerrufsprozess für Kleinanleger (14 Tage, Art. 13) implementieren | Dev | offen — nur relevant, falls YEET vom Anbieter verkauft wird (`TODO(strategie)`); im Punkte-Modell ohne Verkauf entfällt Art. 13, dann als „n/a“ dokumentieren |
| ☐ | Haftungs-/Interessenkonflikt-Disclosures (10 %-Tip-Cut!) | Anwalt | offen |

## D. Falls CASP-Weg gewählt wird (Ledger bleibt custodial)

| ☐ | Aufgabe | Owner | Status |
| --- | --- | --- | --- |
| ☐ | CASP-Zulassungsantrag Titel V (oder White-Label-Partner) | Anwalt | offen |
| ☐ | Eigenmittel-/Governance-Anforderungen, Verwahrkonzept, Trennung Kundenvermögen | Gründer | offen |
| ☐ | Beschwerdemanagement, Interessenkonflikt-Policy, Auslagerungsregeln | Gründer | offen |
| ☐ | AML/KYC-Programm (Geldtransfer-VO/TFR-Anforderungen bei Transfers) | Anwalt | offen |

## E. Laufend

| ☐ | Aufgabe | Intervall |
| --- | --- | --- |
| ☐ | Whitepaper-Änderungen bei wesentlichen Neuerungen notifizieren (Art. 12) | anlassbezogen |
| ☐ | Nachhaltigkeitsdaten aktualisieren | jährlich |
| ☐ | Level-2/Level-3-Maßnahmen (ESMA/EBA-RTS & Guidelines) beobachten | quartalsweise |
| ☐ | Dieses Dokumenten-Set bei Strategieänderung fortschreiben | anlassbezogen |
| ☑ | Code-Audit (Sicherheit/Korrektheit) — [docs/audit-2026-10-03.md](../audit-2026-10-03.md): Kritische/hohe Befunde behoben, Follow-ups mit Owner; vor Mainnet erneut + externes Audit | halbjährlich / vor Mainnet |
