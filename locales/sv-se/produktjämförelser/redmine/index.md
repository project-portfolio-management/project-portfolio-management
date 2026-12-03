# Projektportföljhantering och Redmine

*Två konfigurerbara ärendemodeller och var de skiljer sig åt.*

**Underlag för jämförelsen.** Redmine-kolumnen i tabellen nedan kontrollerades den 5 november 2026 mot Redmines egen dokumentation: [roller och behörigheter](https://www.redmine.org/projects/redmine/wiki/RedmineRoles), [inställning av ärendespårning](https://www.redmine.org/projects/redmine/wiki/RedmineIssueTrackingSetup) och [projektinställningar](https://www.redmine.org/projects/redmine/wiki/RedmineProjectSettings). Redmine installerades eller kördes inte, och resten av sidan är en allmän beskrivning. Produkterna får inga betyg. Påståenden om det här projektet bygger på dess arkiv.

## Om Redmine

En mångårig, konfigurerbar projektspårare med öppen källkod där organisationen definierar ärendetyper, statusar, anpassade fält och roller.

## När Redmine kan passa bättre

- Roller ska styra mer än åtgärder på ärenden, till exempel anteckningar, bevakare, sparade frågor och vilka ärenden en medlem kan se
- Projektmedlemmar, inte bara administratörer, behöver hantera sitt eget projekts medlemmar och spårare
- Grupper ska kunna ha roller, eller fältregler ska omfatta anpassade fält
- Lång produktionshistorik och ett stort ekosystem av tillägg behövs

## När det här projektet kan passa bättre

- Ärendetyper, statusar, roller och fältregler behövs vid sidan av ett portföljregister
- Portföljvyer, kritisk linje, intjänat värde och styrning behövs
- Förklarbar matchning av dubbletter behövs

## Jämförelse av ärendekonfiguration

| Begrepp | Redmine | Det här projektet |
| --- | --- | --- |
| Ärendetyp | En spårare, definierad av en administratör. Varje projekt väljer vilka det använder, och behöriga projektmedlemmar kan göra det valet | En ärendetyp, definierad av en administratör för hela installationen. En administratör kan begränsa en plan till några av dem. En typ tas ur bruk men raderas aldrig |
| Status | En delad lista över statusar. Fler än en kan markeras som stängda, och var och en kan ange en procent klart | Ett tillstånd i ett arbetsflöde. Varje tillstånd anger sin betydelse (ej påbörjat, aktivt, väntar eller klart), och summor och förseningssiffror följer den betydelsen |
| Roll | En namngiven uppsättning behörigheter för ärenden, anteckningar, bevakare, frågor med mera. En roll kan också begränsa vilka ärenden innehavaren ser | En namngiven uppsättning av fyra ärendebehörigheter: lägga till, redigera, flytta och radera. Behörigheterna kan bara begränsa det personens inloggning tillåter, och vad de kan se styrs av planens sekretess |
| Medlemskap | En användare eller grupp har en eller flera roller i ett projekt, och behörigheterna läggs ihop | En person har en eller flera roller i en plan, och behörigheterna läggs ihop. Planen påverkas inte förrän den har sin första medlem. Bara administratörer ändrar medlemskap, och grupper kan inte ha roller |
| Arbetsflöde | De statusändringar som tillåts för varje kombination av roll och spårare | De förflyttningar som tillåts för ett arbetsflöde, var och en öppen för vem som helst eller för en namngiven roll. Ett arbetsflöde kan gälla en ärendetyp, en plan eller båda |
| Fältregler | Per status kan ett fält vara skrivskyddat eller obligatoriskt, per roll och spårare. Det omfattar anpassade fält | Per status kan ett av sju standardfält vara skrivskyddat eller obligatoriskt, för alla eller för en namngiven roll. Anpassade fält omfattas inte. Administratörer binds inte av skrivskydd |
| Översatta namn | Kontrollerades inte för den här jämförelsen | En organisation kan ge varje ärendetyp, roll och status ett namn per språk |

## Migrering

**Det finns ingen importör för Redmine**. Projektet har hämtat idéer från Redmine men ingen kod: anpassade fält, moduler per plan, bevakare och godkännanden.

## Projektets status

Projektet är i ett tidigt skede, har en underhållare och har inte granskats av någon tredje part. Vad som krävs för att använda det i produktion, punkt för punkt med uppskattningar, finns på sidan [vägen till produktion](../../vägen-till-produktion/index.md). Det har ingen mobilapp och ingen samredigering i realtid. Se [kända begränsningar](../../ämnen/jämförelser/index.md#kända-begränsningar).

Rättelser kan lämnas som [ärenden](https://github.com/project-portfolio-management/project-portfolio-management/issues) med källa.

Redmine är ägarens produktnamn. Projektet har ingen koppling till ägaren och är inte godkänt av ägaren.
