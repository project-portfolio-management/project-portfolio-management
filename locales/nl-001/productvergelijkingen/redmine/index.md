# Projectportfoliomanagement en Redmine

*Twee configureerbare issuemodellen en waar ze verschillen.*

**Basis van de vergelijking.** De Redmine-kolom in de tabel hieronder is op 5 november 2026 gecontroleerd aan de hand van de eigen documentatie van Redmine: [rollen en rechten](https://www.redmine.org/projects/redmine/wiki/RedmineRoles), [configuratie van issuetracking](https://www.redmine.org/projects/redmine/wiki/RedmineIssueTrackingSetup) en [projectinstellingen](https://www.redmine.org/projects/redmine/wiki/RedmineProjectSettings). Redmine is niet geïnstalleerd of uitgevoerd, en de rest van deze pagina is een algemene beschrijving. Producten krijgen geen score. Uitspraken over dit project zijn gebaseerd op de repository.

## Over Redmine

Een al lang bestaande, configureerbare open-sourceprojecttracker waarin de organisatie issuetypen, statussen, aangepaste velden en rollen definieert.

## Wanneer Redmine beter kan passen

- Rollen moeten meer sturen dan acties op issues, zoals notities, volgers, opgeslagen zoekopdrachten en welke issues een lid kan zien
- Projectleden, niet alleen beheerders, moeten de leden en trackers van hun eigen project beheren
- Groepen moeten rollen kunnen hebben, of veldregels moeten aangepaste velden omvatten
- Een lange productiegeschiedenis en een groot ecosysteem van plug-ins zijn nodig

## Wanneer dit project beter kan passen

- Issuetypen, statussen, rollen en veldregels zijn nodig naast een portfolioregister
- Portfolioweergaven, kritiek pad, verdiende waarde en governance zijn nodig
- Verklaarbare detectie van duplicaten is nodig

## Vergelijking van de issueconfiguratie

| Begrip | Redmine | Dit project |
| --- | --- | --- |
| Issuetype | Een tracker, gedefinieerd door een beheerder. Elk project kiest welke het gebruikt, en gemachtigde projectleden kunnen die keuze maken | Een issuetype, gedefinieerd door een beheerder voor de hele installatie. Een beheerder kan een plan beperken tot een deel ervan. Een type wordt buiten gebruik gesteld en nooit verwijderd |
| Status | Een gedeelde lijst met statussen. Meer dan één kan als gesloten worden gemarkeerd, en elk kan een percentage gereed instellen | Een toestand in een workflow. Elke toestand verklaart zijn betekenis (niet gestart, actief, wachtend of klaar), en totalen en achterstandscijfers volgen die betekenis |
| Rol | Een benoemde set rechten op issues, notities, volgers, zoekopdrachten en meer. Een rol kan ook beperken welke issues de houder ziet | Een benoemde set van vier issuerechten: toevoegen, bewerken, verplaatsen en verwijderen. Rechten kunnen alleen beperken wat de aanmelding van iemand toestaat, en wat iemand kan zien wordt bepaald door de privacy van het plan |
| Lidmaatschap | Een gebruiker of groep heeft een of meer rollen in een project, en de rechten worden samengevoegd | Een persoon heeft een of meer rollen in een plan, en de rechten worden samengevoegd. Het plan wordt niet beïnvloed totdat het zijn eerste lid heeft. Alleen beheerders wijzigen het lidmaatschap, en groepen kunnen geen rollen hebben |
| Workflow | De statuswijzigingen die zijn toegestaan voor elke combinatie van rol en tracker | De verplaatsingen die zijn toegestaan voor een workflow, elk open voor iedereen of voor een benoemde rol. Een workflow kan gelden voor één issuetype, één plan of beide |
| Veldregels | Per status kan een veld alleen-lezen of verplicht zijn, per rol en tracker. Dit omvat aangepaste velden | Per status kan een van zeven standaardvelden alleen-lezen of verplicht zijn, voor iedereen of voor een benoemde rol. Aangepaste velden vallen er niet onder. Beheerders zijn niet gebonden aan alleen-lezen |
| Vertaalde namen | Niet gecontroleerd voor deze vergelijking | Een organisatie kan elk issuetype, elke rol en elke status een naam per taal geven |

## Migratie

**Er is geen importeur voor Redmine**. Dit project heeft ideeën van Redmine overgenomen, maar geen code: aangepaste velden, modules per plan, volgers en goedkeuringen.

## Status van het project

Het project bevindt zich in een vroeg stadium, heeft één beheerder en is niet door derden geaudit. Wat er nodig is om het in productie te gebruiken, punt voor punt met schattingen, staat op de pagina [weg naar productie](../../weg-naar-productie/index.md). Er is geen mobiele app en geen realtime gezamenlijk bewerken. Zie [bekende beperkingen](../../onderwerpen/vergelijkingen/index.md#bekende-beperkingen).

Correcties kunnen worden ingediend als [issues](https://github.com/project-portfolio-management/project-portfolio-management/issues) met een bron.

Redmine is de productnaam van de eigenaar. Dit project is niet gelieerd aan die eigenaar en niet door die eigenaar goedgekeurd.
