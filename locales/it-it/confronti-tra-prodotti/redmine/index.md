# Project Portfolio Management e Redmine

*Due modelli di segnalazioni configurabili e dove differiscono.*

**Base del confronto.** La colonna di Redmine nella tabella qui sotto è stata verificata il 5 novembre 2026 rispetto alla documentazione di Redmine stesso: [ruoli e permessi](https://www.redmine.org/projects/redmine/wiki/RedmineRoles), [configurazione del tracciamento delle segnalazioni](https://www.redmine.org/projects/redmine/wiki/RedmineIssueTrackingSetup) e [impostazioni del progetto](https://www.redmine.org/projects/redmine/wiki/RedmineProjectSettings). Redmine non è stato installato né eseguito, e il resto di questa pagina è una descrizione generale. I prodotti non ricevono un punteggio. Le affermazioni su questo progetto si basano sul suo repository.

## Informazioni su Redmine

Un tracker di progetti open source, di lunga data e configurabile, in cui l'organizzazione definisce tipi di segnalazione, stati, campi personalizzati e ruoli.

## Quando Redmine può essere più adatto

- I ruoli devono controllare più delle azioni sulle segnalazioni, come note, osservatori, query salvate e quali segnalazioni un membro può vedere
- I membri del progetto, non solo gli amministratori, devono gestire i membri e i tracker del proprio progetto
- I gruppi devono poter avere ruoli, oppure le regole dei campi devono includere i campi personalizzati
- Servono un lungo storico di produzione e un ampio ecosistema di plugin

## Quando questo progetto può essere più adatto

- Servono tipi di segnalazione, stati, ruoli e regole dei campi accanto a un registro di portafoglio
- Servono viste di portafoglio, percorso critico, valore guadagnato e governance
- Serve un rilevamento dei duplicati spiegabile

## Confronto della configurazione delle segnalazioni

| Concetto | Redmine | Questo progetto |
| --- | --- | --- |
| Tipo di segnalazione | Un tracker, definito da un amministratore. Ogni progetto sceglie quali usare, e i membri del progetto autorizzati possono fare questa scelta | Un tipo di segnalazione, definito da un amministratore per l'intera installazione. Un amministratore può limitare un piano ad alcuni di essi. Un tipo viene ritirato e mai eliminato |
| Stato | Un elenco condiviso di stati. Più di uno può essere contrassegnato come chiuso, e ciascuno può impostare una percentuale di completamento | Uno stato di un flusso di lavoro. Ogni stato dichiara il proprio significato (non iniziato, attivo, in attesa o finito), e i totali e i numeri dei ritardi seguono quel significato |
| Ruolo | Un insieme denominato di permessi su segnalazioni, note, osservatori, query e altro. Un ruolo può anche limitare le segnalazioni che il titolare vede | Un insieme denominato di quattro permessi sulle segnalazioni: aggiungere, modificare, spostare ed eliminare. I permessi possono solo restringere ciò che l'accesso di una persona consente, e ciò che può vedere è deciso dalla riservatezza del piano |
| Appartenenza | Un utente o un gruppo ha uno o più ruoli in un progetto, e i permessi si sommano | Una persona ha uno o più ruoli in un piano, e i permessi si sommano. Il piano non è toccato finché non ha il primo membro. Solo gli amministratori cambiano l'appartenenza, e i gruppi non possono avere ruoli |
| Flusso di lavoro | I cambi di stato consentiti per ogni combinazione di ruolo e tracker | I passaggi consentiti per un flusso di lavoro, ciascuno aperto a chiunque o a un ruolo denominato. Un flusso di lavoro può valere per un tipo di segnalazione, per un piano o per entrambi |
| Regole dei campi | Per stato, un campo può essere di sola lettura od obbligatorio, per ruolo e tracker. Questo comprende i campi personalizzati | Per stato, uno dei sette campi standard può essere di sola lettura od obbligatorio, per tutti o per un ruolo denominato. I campi personalizzati non sono compresi. Gli amministratori non sono vincolati dalla sola lettura |
| Nomi tradotti | Non verificato per questo confronto | Un'organizzazione può dare a ogni tipo di segnalazione, ruolo e stato un nome per lingua |

## Migrazione

**Non esiste un importatore per Redmine**. Questo progetto ha preso idee da Redmine, ma nessun codice: campi personalizzati, moduli per piano, osservatori e approvazioni.

## Stato del progetto

Il progetto è in una fase iniziale, ha un solo manutentore e non è stato sottoposto ad audit di terzi. Ciò che serve per usarlo in produzione, voce per voce e con stime, è nella pagina [percorso verso la produzione](../../percorso-verso-la-produzione/index.md). Non esiste un'app mobile e non c'è modifica collaborativa in tempo reale. Vedere i [limiti noti](../../argomenti/confronti/index.md#limiti-noti).

Le correzioni possono essere inviate come [segnalazioni](https://github.com/project-portfolio-management/project-portfolio-management/issues) con la fonte.

Redmine è il nome di prodotto del suo titolare. Questo progetto non è affiliato al titolare né da questi approvato.
