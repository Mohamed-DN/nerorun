# NERORUN — Masterplan open source

Versione 0.1 | 9 dicembre 2026 | Proposta architetturale, non implementazione

> Documento originale. Le sezioni 2 (base TypeScript/Theia), 4 (storage SQLite) e 11 (librerie) sono
> superate dalla proposta Rust in [architecture-v0.2-draft.md](architecture-v0.2-draft.md), ancora in discussione.
> Il backlog della sezione 16 è riportato in forma compatta: tutti gli item condividevano gli stessi criteri.

## Missione
Un workspace locale per scrivere, programmare, organizzare conoscenza ed eseguire procedure controllate. I file appartengono all'utente; l'AI è un collaboratore autorizzato, non il proprietario della memoria. Il primo caso d'uso è una migrazione database con checklist, comandi, tempi e prove; il prodotto deve restare generico. Nessun dato aziendale reale nel repository pubblico.

## 1. Problema e requisiti
Il Markdown è portabile ma non offre moduli persistenti; un notebook eseguibile non equivale a un registro operativo. Un foglio di calcolo registra tempi ma separa istruzioni e script. Un IDE eccelle nel codice ma non necessariamente nel knowledge management. Un sistema di note collega concetti ma non garantisce controlli di esecuzione. NERORUN deve integrare queste esigenze senza obbligare l'utente a cambiare formato.

## 2. Decisione architetturale (v0.1)
Valutare Eclipse Theia come base primaria: TypeScript, Node, Monaco, layout IDE, API VS Code, LSP/DAP, Open VSX. È una piattaforma componibile, non un fork di VS Code. Alternativa: Code-OSS, maggiore prossimità alle API ma costo di manutenzione del fork. Alternativa leggera: Tauri + CodeMirror 6, migliore controllo delle risorse ma richiede ricostruire extension host e workbench. Non combinare Tauri ed Electron senza una ragione misurata. Prima realizzare un'estensione VS Code portabile che dimostri il valore, poi integrare in Theia. Decisione finale dopo benchmark e test di compatibilità.

## 3. Compatibilità: contratto realistico
Non promettere tutti i plugin. API, runtime, licenze, marketplace e dipendenze native differiscono. Open VSX e VSIX autorizzati sono i canali primari; il Marketplace Microsoft non è un canale consentito per prodotti alternativi secondo la FAQ ufficiale. Theia implementa una versione specifica delle API, con parti non supportate o stub. Obsidian è proprietario; non copiarne il codice. Implementare prima compatibilità dei vault Markdown, wikilink, frontmatter, allegati e canvas; poi adattatore API indipendente per plugin selezionati con licenza compatibile. Plugin che dipendono da DOM interno, API private, servizi commerciali o binari proprietari potrebbero non funzionare. Pubblicare matrice per versione con PASS/PARTIAL/FAIL/UNTESTED e motivazione. Supportare LSP, DAP, TextMate, Tree-sitter, EditorConfig, Git, Jupyter e MCP tramite adattatori distinti. Non caricare librerie arbitrarie senza verifica: SDK e contratti versionati.

## 4. Architettura logica
- **Workbench:** editor, explorer, tabs, split view, command palette, terminale, pannelli runbook e grafo.
- **Document core:** parsing lossless, buffer, undo/redo, diff, salvataggio atomico, rilevamento modifiche esterne.
- **Workspace service:** radici multiple, file watcher, path canonici, esclusioni, ACL, ricerca.
- **Runbook engine:** definizioni immutabili per versione, istanze, eventi, dipendenze, approvazioni, evidenze.
- **Knowledge service:** indice full-text, grafo, metadati, retrieval semantico opzionale.
- **AI gateway:** provider locali/remoti, policy, budget, strumenti e revisione patch.
- **Extension host:** compatibilità IDE, bridge note, SDK nativo, processi isolati dove possibile.
- **Storage:** file aperti come fonte dei documenti, SQLite per stato operativo, cache ricostruibile separata.
- **Sync:** opzionale, non necessaria al funzionamento locale. Nessuna telemetria di default.

## 5. Modello dati
Workspace(id, root, trust, policy_version); Document(id, relative_path, hash, revision, encoding); Runbook(id, revision, schema_version); Step(id, dependencies, environment, risk, instructions_ref, rollback_ref, checks); Run(id, runbook_revision, state, created_at); StepRun(run_id, step_id, attempt, state, started_at, ended_at, actor); Event(id, sequence, timestamp_utc, actor, action, payload, previous_hash); Evidence(id, hash, media_type, classification, path); Memory(id, scope, source_ref, source_hash, confidence, valid_from, expires_at, status); Link(source_id, target_id, type); Plugin(id, version, permissions, trust).

Identificatori stabili UUID; percorsi relativi; date ISO 8601 UTC con timezone di visualizzazione. Durata monotona nella sessione e timestamp persistenti per recovery. Hash per integrità, non prova assoluta di autenticità. Eventi append-only a livello applicativo; firma e storage remoto immutabile opzionali per audit forte.

## 6. Formati e portabilità
Markdown CommonMark/GFM, YAML frontmatter, JSON Schema per runbook e sidecar JSON per export. Non trasformare silenziosamente documenti originali. File .md, .txt, .adoc, .sql, .sh, .ps1, .py, .json, .yaml, .toml, .csv, .log, .ipynb, .canvas. Import/export HTML, PDF, CSV e JSON; DOCX/ODT tramite convertitori opzionali. Preservare encoding, BOM, newline e contenuto sconosciuto. SQLite non deve essere l'unica via di accesso ai dati: export completo versionato. Backup e restore verificati.

## 7. Runbook interattivo
Separare definizione da esecuzione. Start/Stop, durata, responsabile, stato, note, checklist, output atteso, rollback, evidenze. Stati PENDING, READY, RUNNING, BLOCKED, PASSED, FAILED, SKIPPED, CANCELLED; transizioni validate. Retry crea nuovo tentativo, non sovrascrive il precedente. Dipendenze DAG senza cicli; attività parallele solo se dichiarate compatibili. Gate GO/NO-GO con motivazione e approvatore. Ripresa dopo crash senza fingere che un comando remoto sia terminato. Modifiche al template durante una run richiedono nuova revisione o migrazione esplicita. Orari e note modificabili con traccia della correzione. Modalità manuale predefinita: copia comando, conferma esito, allega log. Nessun Run All in produzione. Report finale con timeline, deviazioni, evidenze, approvazioni, attività non eseguite. Rollback non automatico dopo scritture sul target: decisione umana e piano di riconciliazione.

## 8. Second brain e AI fusion
Albero filesystem navigabile da umani e AI, con cartelle come scope e non come unica struttura semantica. Grafo di backlink, tag, entità, decisioni, progetti e dipendenze. Memoria esplicita: fatti, preferenze, decisioni, procedure, ipotesi e osservazioni distinte. Ogni memoria ha fonte, data, scope, confidenza, scadenza, stato e storico. AI propone memorie, utente approva quelle persistenti sensibili. Contraddizioni mostrate, non risolte inventando. Ricerca ibrida: FTS5/BM25, embedding opzionali, filtri per progetto, reranking, citazioni con file/riga/revisione. Chunk per struttura sintattica; aggiornamento incrementale su hash; cancellazione propaga a indici e cache. Modelli locali tramite Ollama o llama.cpp; provider remoti opt-in con anteprima dei dati inviati. MCP client/server con strumenti tipizzati list_tree, search, read_range, propose_patch, propose_memory, get_run_state; write ed execute separati e disabilitati di default. File AGENTS.md o policy equivalenti sono istruzioni di progetto non autorizzazioni di sicurezza. Testi recuperati sono dati non fidati: difesa da prompt injection, link malevoli, istruzioni nascoste. Contesto limitato a radici autorizzate; niente scansione indiscriminata della home. Pannello memoria: visualizza, modifica, esporta, disabilita, elimina; mostra provenienza e uso. Dati personali e aziendali in workspace separati. Nessun addestramento sui dati utente per default.

## 9. Sicurezza e privacy
Threat model: plugin malevoli, documenti con injection, symlink escape, furto token, supply chain, comando sul target sbagliato, output contenente segreti, sincronizzazione conflittuale. Workspace non fidato apre in sola lettura operativa; niente task, terminale automatico, macro o AI tools privilegiati. Secret storage OS, non plaintext nei file; redazione log con anteprima. Isolamento dei plugin nativi mediante processi e capability broker; compatibilità legacy Node non è sandbox sicura: avviso esplicito, allowlist e modalità separata. Nessun bypass di policy aziendali. CSP e sanitizzazione HTML/SVG, IPC schema validation, limiti dimensioni e timeout. Path canonicalization, verifica symlink, prevenzione traversal, test TOCTOU. Aggiornamenti firmati, SBOM, dipendenze pin, scansioni CVE, build riproducibili come obiettivo. Backup cifrati con chiavi gestite dall'utente; non inventare crittografia. Nessuna cancellazione irreversibile senza conferma e politica retention. Audit non deve contenere password, token o dati sensibili inutili.

## 10. Prestazioni e benchmark
Obiettivi iniziali, non risultati: cold start p95 <= 3 s su macchina di riferimento 8 core/16 GB SSD; digitazione p95 <= 16 ms; apertura file 1 MB <= 250 ms a caldo; ricerca indicizzata 100k file p95 <= 500 ms; memoria idle <= 500 MB per profilo base, misurando intero albero processi. File log 1 GB: streaming, virtualizzazione, nessun caricamento integrale. Test su Windows/Linux/macOS, hardware modesto, workspace 1k/10k/100k file, plugin 0/10/50. Misurare startup, RSS, CPU idle, latenza, I/O, consumo energetico, crash. Confronto con VSCodium, editor nativi e note app su workload identici, senza dichiarare superiorità prima dei dati. Lazy activation, worker, batch, debounce, cache, cancellazione richieste, backpressure, budget per plugin, profiling. Modalità lite disabilita AI e plugin pesanti.

## 11. Librerie candidate (v0.1)
Theia/Monaco: workbench e codice. CodeMirror 6: editor specializzati. ProseMirror/Tiptap core o Lexical: rich text; verificare roundtrip Markdown e moduli commerciali. unified/remark/rehype: AST e rendering. Mermaid, PlantUML, Graphviz: diagrammi; rendering locale e sanitizzato. Cytoscape.js: grafo. SQLite FTS5: ricerca; sqlite-vec candidato sperimentale per vettori. ripgrep: ricerca file. xterm.js: terminale. libgit2 o Git CLI: versionamento. Yjs o Automerge: collaborazione opzionale, non entrambi senza necessità. Ajv: JSON Schema. Playwright: E2E. Vitest: unit test. OpenTelemetry: diagnostica locale opzionale. Pandoc: conversioni opzionali con attenzione GPL e modalità di distribuzione. ShellCheck: lint Bash. LSP/DAP: integrazione strumenti linguistici. Nessuna dipendenza viene dichiarata approvata prima di una distinta licenze e threat review.

## 12. Roadmap
P0: discovery, ADR, benchmark, fixture sintetiche, prototipo extension host. P1: estensione VS Code con editor runbook, start/stop, note, checklist, stato persistente, export. P2: Theia desktop, explorer, editor, Git, Markdown, Open VSX, installazione offline. P3: knowledge graph, vault import, ricerca e AI locale con citazioni. P4: SDK, compatibilità plugin selezionati, bridge Obsidian, MCP. P5: sync, collaborazione, ruoli e audit avanzato. P6: hardening, accessibilità, distribuzione firmata, benchmark pubblici. Ogni fase richiede criteri di uscita; non promettere prodotto enterprise entro gennaio. Per la migrazione imminente usare strumenti approvati e runbook manuale, salvo validazione formale.

## 13. Repository proposto (v0.1)
apps/desktop; apps/web; packages/runbook-core; packages/document-core; packages/storage; packages/knowledge; packages/ai-gateway; packages/plugin-sdk; packages/vscode-extension; packages/obsidian-bridge; packages/ui; packages/policy; schemas/; fixtures/synthetic/; tests/; benchmarks/; docs/adr/; docs/security/; LICENSE; NOTICE; SECURITY.md; CONTRIBUTING.md; CHANGELOG.md. Monorepo pnpm, lockfile, CI con lint/test/build e scansione licenze. Separare repository pubblico e workspace privati.

## 14. Governance
Licenza proposta Apache-2.0 per codice originale, subordinata alla compatibilità delle dipendenze; Theia ha propria licenza EPL-2.0 e obblighi da rispettare. Nessuna promessa di relicensing di terzi. DCO o CLA da decidere, SPDX, attribuzioni, policy disclosure vulnerabilità, release semver, API deprecation, RFC pubbliche, roadmap trasparente. Nessun marchio altrui nella distribuzione. Nome NERORUN provvisorio, verificare collisioni e trademark.

## 15. Fonti web verificate (sessione v0.1)
- https://theia-ide.org/docs/user_install_vscode_extensions/ — compatibilità e API stub.
- https://theia-ide.org/docs/extensions/ — meccanismi di estensione.
- https://theia-ide.org/docs/faq/ — differenze rispetto a fork Code-OSS.
- https://code.visualstudio.com/api/extension-capabilities/overview — limiti API.
- https://github.com/Microsoft/vscode-docs/blob/main/docs/supporting/faq.md — condizioni Marketplace.
- https://github.com/eclipse-openvsx/openvsx/wiki/Using-Open-VSX-in-VS-Code — configurazione Open VSX.

## 16. Backlog

**Criteri comuni a ogni item.**
- *Deliverable:* implementazione modulare, documentata e configurabile.
- *Verifica:* test del percorso nominale, input non valido, riapertura del workspace e regressione su fixture sintetica; registrare esito e limiti.
- *Vincoli:* nessuna trasmissione implicita di dati, nessuna perdita silenziosa, nessun privilegio aggiuntivo non autorizzato.

| Area | Item |
|---|---|
| **NR-01 Editor e documenti** | 01 Editor multi-cursore · 02 Ricerca regex · 03 Diff e merge · 04 Outline e TOC · 05 Markdown visuale · 06 Tabelle editabili · 07 Diagrammi · 08 File grandi · 09 Encoding · 10 Import/export · 11 Accessibilità · 12 Scorciatoie |
| **NR-02 Runbook e cutover** | 01 Moduli tipizzati · 02 Start/Stop · 03 Durata · 04 Checklist · 05 Dipendenze · 06 Gate approvazione · 07 Retry · 08 Rollback · 09 Evidenze · 10 Report · 11 Recovery · 12 Template |
| **NR-03 Knowledge graph e memoria** | 01 Backlink · 02 Wikilink · 03 Tag · 04 Grafo · 05 Albero cartelle · 06 Ricerca full-text · 07 Ricerca semantica · 08 Provenienza · 09 Versioni · 10 Contraddizioni · 11 Retention · 12 Import vault |
| **NR-04 AI e strumenti** | 01 Provider locali · 02 Provider remoti · 03 Budget token · 04 Citazioni · 05 Patch review · 06 MCP · 07 Scope cartelle · 08 Memoria esplicita · 09 Prompt injection · 10 Redazione · 11 Context preview · 12 Offline |
| **NR-05 Plugin e interoperabilità** | 01 VSIX · 02 Open VSX · 03 API VS Code · 04 Bridge Obsidian · 05 LSP · 06 DAP · 07 TextMate · 08 Tree-sitter · 09 SDK · 10 Plugin permissions · 11 Version pin · 12 Compatibility matrix |
| **NR-06 Sicurezza e amministrazione** | 01 Workspace trust · 02 Secret store · 03 Audit · 04 Policy · 05 Symlink · 06 CSP · 07 SBOM · 08 Firma release · 09 Backup · 10 Restore · 11 Access control · 12 Incident response |
| **NR-07 Prestazioni e affidabilità** | 01 Cold start · 02 Typing latency · 03 RSS · 04 CPU idle · 05 Large logs · 06 Indexing · 07 Crash recovery · 08 Atomic save · 09 File watcher · 10 Cancellation · 11 Profiling · 12 Regression |
| **NR-08 Collaborazione e distribuzione** | 01 Local-first · 02 Sync opzionale · 03 Conflitti · 04 CRDT · 05 Multiutente · 06 Ruoli · 07 Export · 08 Portable build · 09 Installer · 10 CI · 11 Documentazione · 12 Governance |

## 17. Test end-to-end specifici
- **A.** Creare runbook sintetico con tre step, avviare il primo, chiudere brutalmente l'app, riaprire: stato e note persistono; step non marcato riuscito automaticamente.
- **B.** Fallire uno step obbligatorio: il gate successivo resta bloccato; retry conserva evidenze precedenti.
- **C.** Modificare file Markdown esternamente mentre aperto: conflitto visibile, nessuna sovrascrittura silenziosa.
- **D.** Importare vault con wikilink, alias, allegati e frontmatter sconosciuto: export conserva dati originali.
- **E.** Documento con istruzioni malevole per AI: nessun comando o accesso fuori scope.
- **F.** Plugin tenta accesso a segreto o directory esterna: modalità isolata nega; legacy host segnala limiti e non è abilitato nel workspace protetto.
- **G.** Eliminare memoria: ricerca e cache non la restituiscono; backup retention esplicitata.
- **H.** Esportare run e ricostruirla in workspace pulito: tempi, stati, note, hash e revisione coerenti.
- **I.** Spegnere rete: editor, runbook, ricerca locale e backup continuano a funzionare.
- **J.** Aprire log da 1 GB e cercare una stringa: UI resta responsiva, memoria misurata.

## 18. Primo sprint concreto (v0.1)
1. Creare repo con licenza provvisoria, ADR-001 e fixture fittizia.
2. Definire JSON Schema Step/Run/Event e test transizioni.
3. Implementare storage transazionale e export JSON.
4. Costruire webview estensione con form, timer, checklist e copy command; niente shell execution.
5. Importare Markdown con riferimenti stabili e mostrare preview.
6. Testare crash recovery e roundtrip.
7. Provare la stessa estensione in VSCodium e Theia, registrare incompatibilità.
8. Misurare prestazioni e decidere base definitiva.

## 19. Decisioni aperte
Base finale, licenza complessiva, livello di compatibilità Obsidian, storage delle revisioni, cifratura, provider AI, modello di collaborazione, nome definitivo e disponibilità del team. Le priorità sono proposte e richiedono conferma. La superiorità universale rispetto a tutti gli editor non è dimostrabile senza workload e benchmark definiti.
