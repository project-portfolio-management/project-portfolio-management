# Gestão de portfólio de projetos e Redmine

*Dois modelos de issues configuráveis e onde eles diferem.*

**Base da comparação.** A coluna do Redmine na tabela abaixo foi conferida em 5 de novembro de 2026 com a própria documentação do Redmine: [funções e permissões](https://www.redmine.org/projects/redmine/wiki/RedmineRoles), [configuração do acompanhamento de issues](https://www.redmine.org/projects/redmine/wiki/RedmineIssueTrackingSetup) e [configurações do projeto](https://www.redmine.org/projects/redmine/wiki/RedmineProjectSettings). O Redmine não foi instalado nem executado, e o restante desta página é uma descrição geral. Os produtos não recebem nota. As afirmações sobre este projeto baseiam-se no repositório dele.

## Sobre o Redmine

Um rastreador de projetos de código aberto, antigo e configurável, em que a organização define tipos de issue, status, campos personalizados e funções.

## Quando o Redmine pode servir melhor

- As funções precisam controlar mais do que ações sobre issues, como notas, observadores, consultas salvas e quais issues um membro pode ver
- Os membros do projeto, e não só os administradores, precisam gerenciar os membros e os rastreadores do próprio projeto
- Grupos precisam poder ter funções, ou as regras de campo precisam incluir campos personalizados
- São necessários um longo histórico em produção e um grande ecossistema de plugins

## Quando este projeto pode servir melhor

- São necessários tipos de issue, status, funções e regras de campo ao lado de um registro de portfólio
- São necessárias visões de portfólio, caminho crítico, valor agregado e governança
- É necessária uma detecção de duplicatas que possa ser explicada

## Comparação da configuração de issues

| Conceito | Redmine | Este projeto |
| --- | --- | --- |
| Tipo de issue | Um rastreador, definido por um administrador. Cada projeto escolhe quais usa, e membros do projeto com permissão podem fazer essa escolha | Um tipo de issue, definido por um administrador para toda a instalação. O administrador pode restringir um plano a alguns deles. Um tipo é aposentado e nunca excluído |
| Status | Uma lista compartilhada de status. Mais de um pode ser marcado como fechado, e cada um pode definir um percentual concluído | Um estado de um fluxo de trabalho. Cada estado declara seu significado (não iniciado, ativo, em espera ou concluído), e os totais e os números de atraso seguem esse significado |
| Função | Um conjunto nomeado de permissões sobre issues, notas, observadores, consultas e mais. Uma função também pode restringir quais issues o titular vê | Um conjunto nomeado de quatro permissões sobre issues: adicionar, editar, mover e excluir. As permissões só podem restringir o que o login da pessoa permite, e o que ela pode ver é determinado pela privacidade do plano |
| Participação | Um usuário ou grupo tem uma ou mais funções em um projeto, e as permissões são somadas | Uma pessoa tem uma ou mais funções em um plano, e as permissões são somadas. O plano não é afetado até ter seu primeiro membro. Só administradores alteram a participação, e grupos não podem ter funções |
| Fluxo de trabalho | As mudanças de status permitidas para cada combinação de função e rastreador | As transições permitidas para um fluxo de trabalho, cada uma aberta a qualquer pessoa ou a uma função nomeada. Um fluxo de trabalho pode valer para um tipo de issue, um plano ou ambos |
| Regras de campo | Por status, um campo pode ser somente leitura ou obrigatório, por função e rastreador. Isso inclui campos personalizados | Por status, um de sete campos padrão pode ser somente leitura ou obrigatório, para todos ou para uma função nomeada. Campos personalizados não são cobertos. Administradores não ficam presos ao somente leitura |
| Nomes traduzidos | Não foi conferido para esta comparação | Uma organização pode dar a cada tipo de issue, função e status um nome por idioma |

## Migração

**Não há importador para o Redmine**. Este projeto adotou ideias do Redmine, mas nenhum código dele: campos personalizados, módulos por plano, observadores e aprovações.

## Situação do projeto

O projeto está em estágio inicial, tem um único mantenedor e não passou por auditoria de terceiros. O que é preciso para usá-lo em produção, item a item e com estimativas, está na página [caminho para a produção](../../caminho-para-a-produção/index.md). Não há aplicativo móvel nem coedição em tempo real. Veja as [limitações conhecidas](../../tópicos/comparações/index.md#limitações-conhecidas).

Correções podem ser enviadas como [issues](https://github.com/project-portfolio-management/project-portfolio-management/issues) com a fonte.

Redmine é o nome de produto de seu proprietário. Este projeto não tem vínculo com o proprietário nem é endossado por ele.
