# Gestión de portafolio de proyectos y Redmine

*Dos modelos de problemas configurables, y en qué se diferencian.*

**Base de esta comparación.** La columna de Redmine de la tabla siguiente se comprobó el 5 de noviembre de 2026 con la documentación propia de Redmine: [roles y permisos](https://www.redmine.org/projects/redmine/wiki/RedmineRoles), [configuración del seguimiento de problemas](https://www.redmine.org/projects/redmine/wiki/RedmineIssueTrackingSetup) y [configuración de proyectos](https://www.redmine.org/projects/redmine/wiki/RedmineProjectSettings). Redmine no se instaló ni se ejecutó, y el resto de esta página es una descripción general. Los productos no se puntúan. Las afirmaciones sobre este proyecto proceden de su repositorio.

## Acerca de Redmine

Un gestor de proyectos de código abierto, configurable y de larga trayectoria, en el que la organización define los tipos de problema, los estados, los campos personalizados y los roles.

## Cuándo Redmine puede ser la mejor opción

- Los roles deben regir más que las acciones sobre los problemas, como las notas, los observadores, las consultas guardadas y qué problemas puede ver un miembro
- Los miembros del proyecto, y no solo las personas administradoras, deben gestionar los miembros y los trackers de su propio proyecto
- Los grupos deben poder tener roles, o las reglas de campo deben abarcar los campos personalizados
- Se requieren un largo historial en producción y un amplio ecosistema de complementos

## Cuándo este proyecto puede ser la mejor opción

- Se necesitan tipos de problema, estados, roles y reglas de campo junto con un registro de portafolio
- Se requieren vistas de portafolio, ruta crítica, valor ganado y gobernanza
- Se requiere detección de duplicados que se pueda explicar

## Comparación de la configuración de problemas

| Concepto | Redmine | Este proyecto |
| --- | --- | --- |
| Tipos de problema | Trackers, definidos por una persona administradora. Cada proyecto elige los que usa, y los miembros del proyecto con el permiso pueden hacer esa elección | Tipos de problema, definidos por una persona administradora para toda la instalación. Una persona administradora puede limitar un plan a algunos de ellos. Un tipo se retira, nunca se elimina |
| Estados | Una lista compartida de estados. Se puede marcar más de uno como cerrado, y cada uno puede fijar un porcentaje de avance | Los estados de un flujo de trabajo. Cada estado declara lo que significa (sin empezar, activo, en espera o hecho), y los totales y las cifras de retraso usan ese significado |
| Roles | Un conjunto con nombre de permisos sobre problemas, notas, observadores, consultas y más. Un rol también puede limitar qué problemas ve quien lo tiene | Un conjunto con nombre de cuatro permisos sobre problemas: añadir, editar, mover y quitar. Los permisos solo pueden restringir lo que permite el inicio de sesión de la persona, y lo que puede ver lo decide la privacidad del plan |
| Miembros | Un usuario o un grupo tiene uno o más roles en un proyecto, y los permisos se suman | Una persona tiene uno o más roles en un plan, y los permisos se suman. Un plan no se ve afectado hasta que tiene su primer miembro. Solo una persona administradora cambia la pertenencia, y los grupos no pueden tener un rol |
| Flujo de trabajo | Los cambios de estado permitidos para cada combinación de rol y tracker | Los movimientos permitidos para un flujo de trabajo, cada uno abierto a cualquiera o a roles con nombre. Un flujo de trabajo puede aplicarse a un tipo de problema, a un plan o a ambos |
| Reglas de campo | Por estado, un campo puede ser de solo lectura u obligatorio para cada rol y tracker. Esto incluye los campos personalizados | Por estado, uno de siete campos estándar puede ser de solo lectura u obligatorio, para todos o para roles con nombre. No abarca los campos personalizados. Una persona administradora no está sujeta a la solo lectura |
| Nombres traducidos | No se comprobó para esta comparación | Una organización puede dar a cada tipo de problema, rol y estado un nombre por idioma |

## Migración

**No hay importador de Redmine**. Este proyecto adoptó ideas de Redmine, pero ningún código: los campos personalizados, los módulos por plan, los observadores y las aprobaciones.

## Estado del proyecto

Este proyecto está en una etapa temprana, con una sola persona a cargo del mantenimiento y sin auditoría de terceros. Lo que haría falta para usarlo en producción, punto por punto y con una estimación para cada uno, está en la página [camino a producción](../../camino-a-producción/index.md). No tiene aplicación móvil ni coedición en tiempo real. Véase [limitaciones conocidas](../../temas/comparaciones/index.md#limitaciones-conocidas).

Las correcciones pueden enviarse como un [problema](https://github.com/project-portfolio-management/project-portfolio-management/issues) con una fuente.

Redmine es el nombre del producto de su propietario. Este proyecto no está afiliado a su propietario ni cuenta con su aval.
