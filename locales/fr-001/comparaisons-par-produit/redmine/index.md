# Gestion de portefeuille de projets et Redmine

*Deux modèles de problèmes configurables, et ce qui les distingue.*

**Base de cette comparaison.** La colonne Redmine du tableau ci-dessous a été vérifiée le 5 novembre 2026 d'après la documentation propre à Redmine : [rôles et permissions](https://www.redmine.org/projects/redmine/wiki/RedmineRoles), [configuration du suivi des problèmes](https://www.redmine.org/projects/redmine/wiki/RedmineIssueTrackingSetup) et [paramètres de projet](https://www.redmine.org/projects/redmine/wiki/RedmineProjectSettings). Redmine n'a été ni installé ni exécuté, et le reste de cette page est une description générale. Les produits ne sont pas notés. Les affirmations sur ce projet proviennent de son dépôt.

## À propos de Redmine

Un outil de suivi de projet libre, configurable et éprouvé, dans lequel l'organisation définit les types de problèmes, les statuts, les champs personnalisés et les rôles.

## Quand Redmine peut être le meilleur choix

- Les rôles doivent régir plus que les actions sur les problèmes, comme les notes, les observateurs, les requêtes enregistrées et les problèmes qu'un membre peut voir
- Les membres d'un projet, et pas seulement les administrateurs, doivent gérer les membres et les trackers de leur propre projet
- Des groupes doivent pouvoir détenir des rôles, ou les règles de champ doivent couvrir les champs personnalisés
- Il faut un long historique en production et un vaste écosystème de modules d'extension

## Quand ce projet peut être le meilleur choix

- Il faut des types de problèmes, des statuts, des rôles et des règles de champ en plus d'un registre de portefeuille
- Il faut des vues de portefeuille, le chemin critique, la valeur acquise et la gouvernance
- Il faut une détection des doublons explicable

## Comparaison de la configuration des problèmes

| Concept | Redmine | Ce projet |
| --- | --- | --- |
| Types de problèmes | Des trackers, définis par un administrateur. Chaque projet choisit ceux qu'il utilise, et les membres du projet qui en ont le droit peuvent faire ce choix | Des types de problèmes, définis par un administrateur pour tout le déploiement. Un administrateur peut limiter un plan à certains d'entre eux. Un type est retiré, jamais supprimé |
| Statuts | Une liste de statuts partagée. Plusieurs peuvent être marqués comme clos, et chacun peut fixer un pourcentage d'avancement | Les états d'un circuit. Chaque état déclare ce qu'il signifie (non commencé, actif, en attente ou terminé), et les totaux et les chiffres de retard reposent sur ce sens |
| Rôles | Un ensemble nommé de droits portant sur les problèmes, les notes, les observateurs, les requêtes et plus encore. Un rôle peut aussi restreindre les problèmes que son titulaire voit | Un ensemble nommé de quatre droits sur les problèmes : ajouter, modifier, déplacer et supprimer. Les droits ne peuvent que restreindre ce que permet la connexion de la personne, et ce qu'elle peut voir est décidé par la confidentialité du plan |
| Membres | Un utilisateur ou un groupe détient un ou plusieurs rôles sur un projet, et les droits se cumulent | Une personne détient un ou plusieurs rôles sur un plan, et les droits se cumulent. Un plan n'est pas touché tant qu'il n'a pas son premier membre. Seul un administrateur modifie l'appartenance, et les groupes ne peuvent pas détenir de rôle |
| Circuit | Les changements de statut autorisés pour chaque combinaison de rôle et de tracker | Les déplacements autorisés pour un circuit, chacun ouvert à tous ou à des rôles nommés. Un circuit peut s'appliquer à un type de problème, à un plan, ou aux deux |
| Règles de champ | Par statut, un champ peut être en lecture seule ou obligatoire, pour chaque rôle et chaque tracker. Cela inclut les champs personnalisés | Par statut, l'un des sept champs standard peut être en lecture seule ou obligatoire, pour tous ou pour des rôles nommés. Les champs personnalisés ne sont pas couverts. Un administrateur n'est pas lié par la lecture seule |
| Noms traduits | Non vérifié pour cette comparaison | Une organisation peut donner à chaque type de problème, rôle et statut un nom par langue |

## Migration

**Il n'existe pas d'outil d'import pour Redmine**. Ce projet a repris des idées de Redmine, mais aucun code : les champs personnalisés, les modules par plan, les observateurs et les approbations.

## État du projet

Ce projet en est à un stade précoce, avec un seul mainteneur et sans audit par un tiers. Ce qu'il faudrait pour l'utiliser en production, point par point et avec une estimation pour chacun, figure sur la page [chemin vers la production](../../chemin-vers-la-production/index.md). Il n'a ni application mobile ni co-édition en temps réel. Voir les [limites connues](../../thèmes/comparaisons/index.md#limites-connues).

Les corrections peuvent être proposées sous forme de [signalement](https://github.com/project-portfolio-management/project-portfolio-management/issues) accompagné d'une source.

Redmine est le nom du produit de son propriétaire. Ce projet n'est ni affilié à son propriétaire ni approuvé par lui.
