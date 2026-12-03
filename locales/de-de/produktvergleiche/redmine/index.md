# Project Portfolio Management und Redmine

*Zwei konfigurierbare Issue-Modelle und wo sie sich unterscheiden.*

**Grundlage des Vergleichs.** Die Redmine-Spalte der Tabelle unten wurde am 5. November 2026 anhand der eigenen Dokumentation von Redmine geprüft: [Rollen und Berechtigungen](https://www.redmine.org/projects/redmine/wiki/RedmineRoles), [Einrichtung der Issue-Verfolgung](https://www.redmine.org/projects/redmine/wiki/RedmineIssueTrackingSetup) und [Projekteinstellungen](https://www.redmine.org/projects/redmine/wiki/RedmineProjectSettings). Redmine wurde weder installiert noch ausgeführt, und der Rest dieser Seite ist eine allgemeine Beschreibung. Produkte werden nicht bewertet. Aussagen über dieses Projekt beruhen auf seinem Repository.

## Über Redmine

Ein langjähriger, konfigurierbarer Open-Source-Projekt-Tracker, in dem die Organisation Issue-Typen, Status, benutzerdefinierte Felder und Rollen festlegt.

## Wann Redmine besser passen kann

- Rollen sollen mehr steuern als Aktionen an Issues, etwa Notizen, Beobachter, gespeicherte Abfragen und welche Issues ein Mitglied sehen darf
- Projektmitglieder, nicht nur Administratoren, sollen die Mitglieder und Tracker ihres eigenen Projekts verwalten
- Gruppen sollen Rollen innehaben können, oder Feldregeln sollen benutzerdefinierte Felder einschließen
- Eine lange Praxis im Produktivbetrieb und ein großes Ökosystem an Plugins werden benötigt

## Wann dieses Projekt besser passen kann

- Issue-Typen, Status, Rollen und Feldregeln werden neben einem Portfolio-Register benötigt
- Portfolio-Ansichten, kritischer Pfad, Earned Value und Steuerung werden benötigt
- Eine nachvollziehbare Dublettenerkennung wird benötigt

## Vergleich der Issue-Konfiguration

| Begriff | Redmine | Dieses Projekt |
| --- | --- | --- |
| Issue-Typ | Ein Tracker, von einer Administration festgelegt. Jedes Projekt wählt, welche es verwendet, und berechtigte Projektmitglieder können diese Auswahl treffen | Ein Issue-Typ, von einer Administration für die gesamte Installation festgelegt. Die Administration kann einen Plan auf einige davon beschränken. Ein Typ wird außer Dienst gestellt, nie gelöscht |
| Status | Eine gemeinsame Liste von Status. Mehrere können als geschlossen markiert werden, und jeder kann einen Fertigstellungsgrad setzen | Ein Zustand eines Workflows. Jeder Zustand erklärt seine Bedeutung (nicht begonnen, aktiv, wartend oder fertig), und Summen und Verzugszahlen folgen dieser Bedeutung |
| Rolle | Eine benannte Menge von Berechtigungen für Issues, Notizen, Beobachter, Abfragen und mehr. Eine Rolle kann auch einschränken, welche Issues die Inhaberin oder der Inhaber sieht | Eine benannte Menge von vier Issue-Berechtigungen: hinzufügen, bearbeiten, verschieben und löschen. Berechtigungen können nur einschränken, was die Anmeldung einer Person zulässt, und was sie sehen kann, bestimmt die Privatsphäre des Plans |
| Mitgliedschaft | Eine Nutzerin, ein Nutzer oder eine Gruppe hat in einem Projekt eine oder mehrere Rollen, und die Berechtigungen werden zusammengeführt | Eine Person hat in einem Plan eine oder mehrere Rollen, und die Berechtigungen werden zusammengeführt. Der Plan bleibt unberührt, bis er sein erstes Mitglied hat. Nur Administratoren ändern die Mitgliedschaft, und Gruppen können keine Rollen innehaben |
| Workflow | Die erlaubten Statuswechsel für jede Kombination aus Rolle und Tracker | Die erlaubten Übergänge eines Workflows, jeweils offen für alle oder für eine benannte Rolle. Ein Workflow kann für einen Issue-Typ, einen Plan oder beides gelten |
| Feldregeln | Pro Status kann ein Feld schreibgeschützt oder erforderlich sein, je Rolle und Tracker. Das schließt benutzerdefinierte Felder ein | Pro Status kann eines von sieben Standardfeldern schreibgeschützt oder erforderlich sein, für alle oder für eine benannte Rolle. Benutzerdefinierte Felder sind nicht erfasst. Administratoren sind an Schreibschutz nicht gebunden |
| Übersetzte Namen | Für diesen Vergleich nicht geprüft | Eine Organisation kann jedem Issue-Typ, jeder Rolle und jedem Status einen Namen je Sprache geben |

## Migration

**Es gibt keinen Importer für Redmine**. Dieses Projekt hat Ideen von Redmine übernommen, aber keinen Code: benutzerdefinierte Felder, Module je Plan, Beobachter und Genehmigungen.

## Stand des Projekts

Das Projekt befindet sich in einem frühen Stadium, hat eine Betreuerin oder einen Betreuer und wurde nicht von Dritten geprüft. Was für den Produktivbetrieb nötig ist, Punkt für Punkt mit Schätzungen, steht auf der Seite [Weg in den Produktivbetrieb](../../weg-in-den-produktivbetrieb/index.md). Es gibt keine mobile App und kein gemeinsames Bearbeiten in Echtzeit. Siehe [bekannte Einschränkungen](../../themen/vergleiche/index.md#bekannte-einschränkungen).

Korrekturen können als [Issues](https://github.com/project-portfolio-management/project-portfolio-management/issues) mit Quelle eingereicht werden.

Redmine ist der Produktname seines Inhabers. Dieses Projekt steht in keiner Verbindung zum Inhaber und wird von ihm nicht unterstützt.
