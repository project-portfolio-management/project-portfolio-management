# Project Portfolio Management og Redmine

*To konfigurerbare sagsmodeller, og hvor de adskiller sig.*

**Grundlag for sammenligningen.** Redmine-kolonnen i tabellen nedenfor blev kontrolleret den 5. november 2026 mod Redmines egen dokumentation: [roller og tilladelser](https://www.redmine.org/projects/redmine/wiki/RedmineRoles), [opsætning af sagssporing](https://www.redmine.org/projects/redmine/wiki/RedmineIssueTrackingSetup) og [projektindstillinger](https://www.redmine.org/projects/redmine/wiki/RedmineProjectSettings). Redmine er hverken installeret eller kørt, og resten af denne side er en generel beskrivelse. Produkterne får ingen karakter. Udsagn om dette projekt bygger på dets repositorium.

## Om Redmine

En mangeårig, konfigurerbar open source-projektsporing, hvor organisationen definerer sagstyper, statusser, brugerdefinerede felter og roller.

## Hvornår Redmine kan passe bedre

- Roller skal styre mere end handlinger på sager, for eksempel noter, observatører, gemte forespørgsler og hvilke sager et medlem kan se
- Projektmedlemmer, ikke kun administratorer, skal administrere deres eget projekts medlemmer og sporinger
- Grupper skal kunne have roller, eller feltregler skal omfatte brugerdefinerede felter
- Der er brug for en lang produktionshistorik og et stort økosystem af plugins

## Hvornår dette projekt kan passe bedre

- Der er brug for sagstyper, statusser, roller og feltregler ved siden af et porteføljeregister
- Der er brug for porteføljevisninger, kritisk vej, earned value og styring
- Der er brug for forklarlig dubletgenkendelse

## Sammenligning af sagskonfiguration

| Begreb | Redmine | Dette projekt |
| --- | --- | --- |
| Sagstype | En sporing, defineret af en administrator. Hvert projekt vælger, hvilke det bruger, og projektmedlemmer med tilladelse kan foretage det valg | En sagstype, defineret af en administrator for hele installationen. En administrator kan begrænse en plan til nogle af dem. En type udgår og slettes aldrig |
| Status | En fælles liste over statusser. Flere kan markeres som lukket, og hver kan angive en færdigprocent | En tilstand i en arbejdsgang. Hver tilstand erklærer sin betydning (ikke startet, aktiv, venter eller færdig), og totaler og forsinkelsestal følger den betydning |
| Rolle | Et navngivet sæt tilladelser til sager, noter, observatører, forespørgsler og mere. En rolle kan også begrænse, hvilke sager indehaveren ser | Et navngivet sæt af fire sagstilladelser: tilføje, redigere, flytte og slette. Tilladelser kan kun begrænse det, en persons login tillader, og hvad personen kan se, afgøres af planens fortrolighed |
| Medlemskab | En bruger eller gruppe har en eller flere roller i et projekt, og tilladelserne lægges sammen | En person har en eller flere roller i en plan, og tilladelserne lægges sammen. Planen berøres ikke, før den har sit første medlem. Kun administratorer ændrer medlemskab, og grupper kan ikke have roller |
| Arbejdsgang | De statusskift, der er tilladt for hver kombination af rolle og sporing | De overgange, der er tilladt for en arbejdsgang, hver åben for alle eller for en navngiven rolle. En arbejdsgang kan gælde for én sagstype, én plan eller begge |
| Feltregler | Pr. status kan et felt være skrivebeskyttet eller obligatorisk, pr. rolle og sporing. Det omfatter brugerdefinerede felter | Pr. status kan et af syv standardfelter være skrivebeskyttet eller obligatorisk, for alle eller for en navngiven rolle. Brugerdefinerede felter er ikke omfattet. Administratorer er ikke bundet af skrivebeskyttelse |
| Oversatte navne | Ikke kontrolleret til denne sammenligning | En organisation kan give hver sagstype, rolle og status et navn pr. sprog |

## Migrering

**Der er ingen importør til Redmine**. Dette projekt har hentet idéer fra Redmine, men ingen kode: brugerdefinerede felter, moduler pr. plan, observatører og godkendelser.

## Projektets status

Projektet er i en tidlig fase, har én vedligeholder og er ikke revideret af tredjepart. Hvad der skal til for at bruge det i produktion, punkt for punkt med overslag, står på siden [vejen til produktion](../../vejen-til-produktion/index.md). Der er ingen mobilapp og ingen samtidig redigering i realtid. Se [kendte begrænsninger](../../emner/sammenligninger/index.md#kendte-begrænsninger).

Rettelser kan indsendes som [sager](https://github.com/project-portfolio-management/project-portfolio-management/issues) med kilde.

Redmine er ejerens produktnavn. Projektet har ingen tilknytning til ejeren og er ikke godkendt af ejeren.
