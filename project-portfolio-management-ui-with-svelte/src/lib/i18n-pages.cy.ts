// Welsh (cy-001) for the page and component catalogue (HD-13). Typed as a complete record of the
// English keys, so a missing Welsh string is a compile error.
//
// STATUS: DRAFT. These translations were drafted and have NOT yet been reviewed by a professional
// Welsh translator. The review and its result are recorded in
// `governance/welsh-translation-review.md`; update the status there, not here.

import type { PageKey } from "./i18n-pages";

/** Welsh's own forms of each plural group: English has none of them, so they are not `PageKey`s (AU-60). */
type Own<K> = K extends `${infer Base}_other`
  ? `${Base}_${"two" | "few" | "many"}`
  : never;

export const PAGES_CY: Record<PageKey, string> &
  Partial<Record<Own<PageKey>, string>> = {
  "c.CalendarMonth.next_month": "Mis nesaf",
  "p.calendar.day": "Diwrnod",
  "p.calendar.agenda": "Agenda",
  "p.calendar.status": "Statws",
  "p.calendar.status_done": "wedi'i gwblhau",
  "p.calendar.status_open": "ar agor",
  "p.calendar.item": "Eitem waith",
  "p.calendar.showing": "Yn dangos {view}, {start} i {end}",
  "p.calendar.more": "+{n} arall",
  "p.calendar.milestone": "Carreg filltir",
  "p.calendar.due": "Dyddiad cyflawni",
  "p.plans.pid.board.assignee": "Aseinai",
  "p.plans.pid.board.moving": "Symud {title} i {column}…",
  "p.plans.pid.board.move_failed":
    "Methu symud {title} i {column}; mae wedi dychwelyd i'w le.",
  "p.plans.pid.board.empty_column": "Dim tasgau",
  "p.plans.pid.board.search": "Chwilio'r bwrdd",
  "p.plans.pid.board.task": "Tasg",
  "p.plans.pid.board.status": "Statws",
  "c.GanttView.holiday": "Gwyliau",
  "c.GanttView.shaded":
    "Mae'r colofnau cysgodol yn ddiwrnodau i ffwrdd: penwythnosau a gwyliau yng nghalendr gwaith y cynllun hwn.",
  "c.GanttView.kind": "Math",
  "c.GanttView.stage": "Cam",
  "c.GanttView.task": "Tasg",
  "c.GanttView.start": "Dechrau",
  "c.GanttView.end": "Diwedd",
  "c.GanttView.predecessors": "Yn dibynnu ar",
  "c.GanttView.depends_on": "Yn dibynnu ar: {names}",
  "c.GanttView.critical": "{name} (llwybr critigol)",
  "c.GanttView.zoom_in": "Graddfa amser fanylach",
  "c.GanttView.zoom_out": "Graddfa amser fras",
  "c.GanttView.zoomed": "Graddfa amser: {unit}",
  "c.GanttView.unit_day": "diwrnod",
  "c.GanttView.unit_week": "wythnos",
  "c.GanttView.unit_month": "mis",
  "c.GanttView.export": "Allforio'r amserlen",
  "c.GanttView.csv": "CSV",
  "c.GanttView.excel": "Excel",
  "c.GanttView.exported": "Allforiwyd {n} tasg i {file}",
  "c.CalendarMonth.week": "Wythnos",
  "c.CalendarMonth.four_weeks": "4 wythnos",
  "c.CalendarMonth.month": "Mis",
  "c.CalendarMonth.today": "Heddiw",
  "c.CalendarMonth.previous": "{view} blaenorol",
  "c.CalendarMonth.next": "{view} nesaf",
  "c.CalendarMonth.working_calendar": "Calendr gwaith",
  "c.CalendarMonth.previous_month": "Mis blaenorol",
  "c.CapacityMeter.days_over_capacity": "Diwrnodau dros y capasiti",
  "c.CostRiskView.adds": "{risk}: yn ychwanegu {money} — {eventHitText}",
  "c.CostRiskView.already_spent": "Wedi'i wario eisoes",
  "c.CostRiskView.assumptions": "Tybiaethau",
  "c.CostRiskView.budget": "cyllideb",
  "c.CostRiskView.budget_2": "Cyllideb",
  "c.CostRiskView.budget_sum_of_planned_amounts":
    "Cyllideb (cyfanswm y symiau cynlluniedig)",
  "c.CostRiskView.by_plan": "Fesul cynllun",
  "c.CostRiskView.cost": "Cost",
  "c.CostRiskView.cost_at_each_percentile": "Cost {currency} ar bob canraneg",
  "c.CostRiskView.cost_from": "Cost o",
  "c.CostRiskView.each_bar_is_a_cost":
    "Mae pob bar yn amrediad cost; mae talach yn golygu bod mwy o efelychiadau wedi gorffen yno. Llinellau solet yw P50, P80 a P90 (wedi'u labelu); y llinell doredig yw'r gyllideb.",
  "c.CostRiskView.each_plan_s_budget_and":
    "Cyllideb pob cynllun a chost efelychiedig cymedrig yn {currency}",
  "c.CostRiskView.estimate": "Amcangyfrif",
  "c.CostRiskView.independence": "Annibyniaeth.",
  "c.CostRiskView.left_out": "Wedi'u gadael allan:",
  "c.CostRiskView.line": "Llinell",
  "c.CostRiskView.low_planned_high": "Isel / cynlluniedig / uchel",
  "c.CostRiskView.mean_simulated_cost": "Cost efelychiedig gymedrig",
  "c.CostRiskView.no_register_risk_was_used":
    "Ni ddefnyddiwyd unrhyw risg cofrestr fel digwyddiad cost.",
  "c.CostRiskView.outcome": "Canlyniad",
  "c.CostRiskView.per_line_estimate_and_sensitivity":
    "Amcangyfrif fesul llinell a sensitifrwydd yn {currency}",
  "c.CostRiskView.plan": "Cynllun",
  "c.CostRiskView.risks_that_added_cost": "Risgiau a ychwanegodd gost",
  "c.CostRiskView.seed_the_same_seed_gives":
    "Hedyn {seed}: mae'r un hedyn yn rhoi'r un canlyniad. Hyd at {max_iterations} ailadroddiad.",
  "c.CostRiskView.sensitivity": "Sensitifrwydd",
  "c.CostRiskView.simulations": "Efelychiadau",
  "c.CostRiskView.spent": "Gwariwyd",
  "c.CostRiskView.the_same_figures_as_a": "Yr un ffigurau fel tabl",
  "c.CostRiskView.to": "i",
  "c.CostRiskView.to_of": "{money} i {money2}: {count} o {iterations}",
  "c.CostRiskView.what_drives_it": "Beth sy'n ei yrru",
  "c.CpmGantt.cannot_meet_a_constraint_or":
    "ni all fodloni cyfyngiad na therfyn amser (mae'r llinell yn nodi'r terfyn)",
  "c.CpmGantt.critical_any_slip_moves_the":
    "critigol: mae unrhyw lithriad yn symud y diwedd",
  "c.CpmGantt.has_float_the_hatched_tail":
    "mae ganddi lac (y gynffon â llinellau)",
  "c.CpmGantt.legend": "Allwedd",
  "c.CpmGantt.near_critical": "bron yn gritigol",
  "c.CpmGantt.no_scheduled_tasks_to_draw":
    "Dim tasgau wedi'u hamserlennu i'w tynnu eto. Rhowch hyd i dasg (a dyddiad dechrau neu ragflaenydd).",
  "c.CpmGantt.the_outline_under_a_bar":
    "y amlinell o dan far yw lle'r oedd ar y llinell sylfaen",
  "c.CpmGantt.to_float_is_counted_in":
    "{from} i {to}. Cyfrifir llac yn niwrnodau gwaith y cynllun; tynnir bariau mewn diwrnodau calendr.",
  "c.CpmTable.calendar": "Calendr",
  "c.CpmTable.constraint": "Cyfyngiad",
  "c.CpmTable.deadline": "Terfyn amser",
  "c.CpmTable.finishes": "Yn gorffen",
  "c.CpmTable.free_float": "Llac rhydd",
  "c.CpmTable.hard_conflict":
    "(mae ei dyddiad penodol yn gwrthdaro â’r cynllun neu’r calendr)",
  "c.CpmTable.plan": "cynllun",
  "c.CpmTable.plan_assignee": "cynllun + neilltuwyd i",
  "c.CpmTable.starts": "Yn dechrau",
  "c.CpmTable.state": "Cyflwr",
  "c.CpmTable.task": "Tasg",
  "c.CpmTable.task_schedule_with_float_in":
    "Amserlen tasgau gyda llac, yn niwrnodau gwaith y cynllun",
  "c.CpmTable.total_float": "Llac cyfan",
  "c.CpmTable.untitled": "(dienw)",
  "c.CumulativeFlow.cumulative_flow": "Llif cronnus",
  "c.CumulativeFlow.day": "Diwrnod",
  "c.CumulativeFlow.every_value_in_the_chart": "Pob gwerth yn y siart. {note}",
  "c.CumulativeFlow.no_samples_in_this_window":
    "Dim samplau yn y ffenestr hon.",
  "c.CumulativeFlow.the_vertical_gap_above_done":
    "y bwlch fertigol uwchlaw “Wedi'i wneud” yw gwaith ar y gweill; y bwlch llorweddol iddo yw'r amser beicio fwy neu lai",
  "c.CumulativeFlow.total": "Cyfanswm",
  "c.CumulativeFlow.total_in_progress_done":
    "{total} cyfanswm · {work_in_progress} ar y gweill · {done} wedi'u gwneud",
  "c.EvBars.the_double_line_is_the":
    "Y llinell ddwbl yw'r gyllideb ar gwblhau: {money}.",
  "c.EvBars.unknown": "anhysbys",
  "c.KpiCard.add_a_reading": "Ychwanegu darlleniad",
  "c.KpiCard.cadence": "Amlder",
  "c.KpiCard.daily": "Dyddiol",
  "c.KpiCard.delete": "Dileu",
  "c.KpiCard.edit_or_delete": "Golygu neu ddileu",
  "c.KpiCard.history": "Hanes ({readings})",
  "c.KpiCard.loading": "Yn llwytho…",
  "c.KpiCard.monthly": "Misol",
  "c.KpiCard.name": "Enw",
  "c.KpiCard.no_reading_yet": "Dim darlleniad eto.",
  "c.KpiCard.no_readings": "Dim darlleniadau.",
  "c.KpiCard.none": "Dim",
  "c.KpiCard.note": "Nodyn",
  "c.KpiCard.observed": "Arsylwyd",
  "c.KpiCard.observed_on": "Arsylwyd ar",
  "c.KpiCard.on": "{valueText} ar {observed_on}",
  "c.KpiCard.quarterly": "Chwarterol",
  "c.KpiCard.read": "· darllen {cadence}",
  "c.KpiCard.record": "Cofnodi",
  "c.KpiCard.red_line": "Llinell goch",
  "c.KpiCard.save": "Cadw",
  "c.KpiCard.target": "Targed",
  "c.KpiCard.unit": "Uned",
  "c.KpiCard.value": "Gwerth",
  "c.KpiCard.weekly": "Wythnosol",
  "c.KpiCard.which_way_is_good_cannot":
    "Ni ellir newid pa ffordd sy'n dda ({v}): byddai'n ail-liwio pob darlleniad yn y gorffennol.",
  "c.LilyGanttTable.critical_path": "llwybr critigol",
  "c.LilyGanttTable.day": "Diwrnod",
  "c.LilyGanttTable.month": "Mis",
  "c.LilyGanttTable.no_dated_tasks_to_show":
    "Dim tasgau â dyddiadau i'w dangos.",
  "c.LilyGanttTable.no_usable_dates": "Dim dyddiadau defnyddiadwy:",
  "c.LilyGanttTable.task": "Tasg",
  "c.LilyGanttTable.that_range_is_too_long":
    "Mae'r amrediad hwnnw'n rhy hir ar gyfer un golofn fesul {unit}; dangosir un fesul {unit2}.",
  "c.LilyGanttTable.time_scale": "Graddfa amser",
  "c.LilyGanttTable.week": "Wythnos",
  "c.LilyKanbanTable.move_to": "Symud {title} i",
  "c.LilyKanbanTable.no_tasks_yet": "Dim tasgau eto.",
  "c.LilyKanbanTable.unknown_status": "Statws anhysbys:",
  "c.LineRange.high": "Uchel",
  "c.LineRange.low": "Isel",
  "c.LineRange.planned_is_the_likely_cost":
    "Y gost debygol yw'r swm cynlluniedig, {money}. Gadewch faes yn wag i'w glirio.",
  "c.LineRange.save_range": "Cadw'r amrediad",
  "c.MilestoneCard.by": "Gan",
  "c.MilestoneCard.by_hand_only": "Â llaw yn unig",
  "c.MilestoneCard.complete": "Cwblhau",
  "c.MilestoneCard.completes": "Yn cwblhau",
  "c.MilestoneCard.done": "Wedi'i wneud",
  "c.MilestoneCard.due": "Dyledus {due} · {kind}",
  "c.MilestoneCard.every_move_is_kept_in":
    "Cedwir pob symudiad yn yr hanes: yr hen ddyddiad, yr un newydd, pam, a phwy.",
  "c.MilestoneCard.forecast": "· rhagolwg {early_finish}",
  "c.MilestoneCard.from": "O",
  "c.MilestoneCard.loading": "Yn llwytho…",
  "c.MilestoneCard.mark_done": "Marcio'n gyflawn",
  "c.MilestoneCard.move": "Symud",
  "c.MilestoneCard.never_rescheduled": "Erioed wedi'i aildrefnu.",
  "c.MilestoneCard.new_due_date": "Dyddiad dyledus newydd",
  "c.MilestoneCard.no_reason_given": "ni roddwyd rheswm",
  "c.MilestoneCard.open": "Agored",
  "c.MilestoneCard.pick_the_tasks_that_must":
    "Dewiswch y tasgau y mae'n rhaid eu gwneud",
  "c.MilestoneCard.reason_required": "Rheswm (gofynnol)",
  "c.MilestoneCard.reopen": "Ailagor",
  "c.MilestoneCard.reschedule": "Aildrefnu",
  "c.MilestoneCard.save": "Cadw",
  "c.MilestoneCard.slip_history": "Hanes llithriad ({reschedules})",
  "c.MilestoneCard.tasks_it_waits_for": "Tasgau y mae'n aros amdanynt",
  "c.MilestoneCard.tasks_this_milestone_waits_for":
    "Tasgau y mae'r garreg filltir hon yn aros amdanynt",
  "c.MilestoneCard.this_plan_has_no_tasks":
    "Nid oes tasgau gan y cynllun hwn eto.",
  "c.MilestoneCard.to": "I",
  "c.MilestoneCard.view_plan": "Gweld y cynllun",
  "c.MilestoneCard.when_all_those_tasks_are":
    "Pan fydd yr holl dasgau hynny wedi'u gwneud",
  "c.MilestoneCard.why": "Pam",
  "c.NetworkDiagram.float": "{slice} → {slice2} · llac {total_float}",
  "c.NetworkDiagram.no_dependencies": "Dim dibyniaethau.",
  "c.NetworkDiagram.no_scheduled_tasks_to_draw":
    "Dim tasgau wedi'u hamserlennu i'w tynnu eto.",
  "c.NetworkDiagram.task_network_boxes_are_tasks":
    "Rhwydwaith tasgau: blychau yw tasgau, saethau yw dibyniaethau",
  "c.NetworkDiagram.the_same_network_as_a": "Yr un rhwydwaith fel rhestr",
  "c.ObjectiveCard.add_a_key_result": "Ychwanegu canlyniad allweddol",
  "c.ObjectiveCard.add_key_result": "Ychwanegu canlyniad allweddol",
  "c.ObjectiveCard.check_in": "Cofrestru",
  "c.ObjectiveCard.confidence_0_100": "Hyder (0–100)",
  "c.ObjectiveCard.currency": "Arian cyfred",
  "c.ObjectiveCard.currency_e_g_gbp":
    "Arian cyfred (er enghraifft EUR, JPY neu GBP)",
  "c.ObjectiveCard.decrease": "Lleihau",
  "c.CommandPalette.cmd_dashboard": "Dangosfwrdd",
  "c.CommandPalette.cmd_escalations": "Uwchgyfeiriadau",
  "c.CommandPalette.cmd_my_work": "Fy ngwaith",
  "c.CommandPalette.cmd_new_plan": "Cynllun newydd",
  "c.CommandPalette.count_one": "{n} canlyniad",
  "c.CommandPalette.count_two": "{n} ganlyniad",
  "c.CommandPalette.count_few": "{n} chanlyniad",
  "c.CommandPalette.count_many": "{n} chanlyniad",
  "c.CommandPalette.count_other": "{n} canlyniad",
  "c.CommandPalette.failed":
    "Nid yw chwilio cynlluniau ar gael ar hyn o bryd. Mae gorchmynion yn dal i weithio.",
  "c.CommandPalette.kind_command": "Gorchymyn",
  "c.CommandPalette.kind_plan": "Cynllun",
  "c.CommandPalette.kind_recent": "Diweddar",
  "c.CommandPalette.label": "Chwilio cynlluniau a gorchmynion",
  "c.CommandPalette.none": "Dim yn cyfateb",
  "c.CommandPalette.open": "Chwilio a gorchmynion",
  "c.CommandPalette.placeholder": "Teipiwch enw cynllun neu orchymyn",
  "c.CommandPalette.title": "Chwilio a gorchmynion",
  "c.NavItems.portfolios": "Portffolios",
  "c.NavItems.projects": "Prosiectau",
  "c.NavItems.products": "Cynhyrchion",
  "c.NavItems.programs": "Rhaglenni",
  "c.NavItems.practices": "Arferion",
  "c.NavItems.processes": "Prosesau",
  "c.NavItems.purposes": "Dibenion",
  "c.NavItems.pathways": "Llwybrau",
  "c.PasteTasks.check": "Gwirio gyda'r gwasanaeth",
  "c.PasteTasks.clear": "Clirio",
  "c.PasteTasks.col_due": "Terfyn amser",
  "c.PasteTasks.col_line": "Llinell",
  "c.PasteTasks.col_notes": "Nodiadau",
  "c.PasteTasks.col_status": "Statws",
  "c.PasteTasks.col_title": "Teitl",
  "c.PasteTasks.create_one": "Creu {n} dasg",
  "c.PasteTasks.create_two": "Creu {n} dasg",
  "c.PasteTasks.create_many": "Creu {n} thasg",
  "c.PasteTasks.create_other": "Creu {n} tasg",
  "c.PasteTasks.done": "Wedi'i wneud",
  "c.PasteTasks.failed": "Ni weithiodd y gludo.",
  "c.PasteTasks.help":
    "Copïwch gelloedd o daenlen a'u gludo yma: un dasg ar bob llinell, gyda'r colofnau Teitl, Terfyn amser (bbbb-mm-dd) a Nodiadau, yn y drefn honno. Daw'r dyddiad yn derfyn amser y dasg. Mae llinell gyntaf sy'n enwi'r colofnau yn cael ei hepgor. Dangosir rhes â phroblem gyda'r rheswm a chaiff ei gadael allan.",
  "c.PasteTasks.label": "Rhesi wedi'u gludo",
  "c.PasteTasks.left_out": "Wedi'i adael allan: {why}",
  "c.PasteTasks.problem_beyond_limit": "mwy na {max} rhes",
  "c.PasteTasks.problem_date_bad":
    "nid yw “{value}” yn ddyddiad; ysgrifennwch ef fel bbbb-mm-dd",
  "c.PasteTasks.problem_no_title": "dim teitl",
  "c.PasteTasks.problem_notes_long": "mae'r nodiadau yn hirach na {max} nod",
  "c.PasteTasks.problem_same_as": "yr un peth â llinell {line}",
  "c.PasteTasks.problem_title_long": "mae'r teitl yn hirach na {max} nod",
  "c.PasteTasks.ready": "Yn barod",
  "c.PasteTasks.tally": "{good} yn barod, {left} wedi'u gadael allan",
  "c.PasteTasks.title": "Gludo rhesi o daenlen",
  "c.PasteTasks.would": "Beth fyddai'n digwydd",
  "c.ConfirmHost.cancel": "Diddymu",
  "c.ConfirmHost.ok": "Iawn",
  "c.ConfirmHost.title": "Cadarnhewch",
  "c.ObjectiveCard.delete": "Dileu",
  "c.ObjectiveCard.direction": "Cyfeiriad",
  "c.ObjectiveCard.edit_or_delete": "Golygu neu ddileu",
  "c.ObjectiveCard.edit_or_delete_this_objective":
    "Golygu neu ddileu'r amcan hwn",
  "c.ObjectiveCard.from": "{valueText} (o {start_value})",
  "c.ObjectiveCard.increase": "Cynyddu",
  "c.ObjectiveCard.it_has_no_measurable_key":
    "— nid oes ganddo ganlyniad allweddol mesuradwy eto, felly nid oes ganddo sgôr (nid sero).",
  "c.ObjectiveCard.key_results_in_more_than":
    "Caiff canlyniadau allweddol mewn mwy nag un arian cyfred eu sgorio ar wahân; ni chaiff arian cyfred byth ei drosi.",
  "c.ObjectiveCard.last_check_in": "· cofrestriad diwethaf {slice}",
  "c.ObjectiveCard.maintain": "Cynnal",
  "c.ObjectiveCard.metric": "Metrig",
  "c.ObjectiveCard.no_key_results_yet": "Dim canlyniadau allweddol eto.",
  "c.ObjectiveCard.note": "Nodyn",
  "c.ObjectiveCard.number": "Rhif",
  "c.ObjectiveCard.percent": "Canran",
  "c.ObjectiveCard.period": "Cyfnod",
  "c.ObjectiveCard.record": "Cofnodi",
  "c.ObjectiveCard.save": "Cadw",
  "c.ObjectiveCard.start": "Dechrau",
  "c.ObjectiveCard.target": "Targed",
  "c.ObjectiveCard.the_baseline_metric_and_direction":
    "Ni ellir newid y llinell sylfaen, y metrig na'r cyfeiriad: nid yw cynnydd o linell sylfaen sy'n symud yn gynnydd.",
  "c.ObjectiveCard.title": "Teitl",
  "c.ObjectiveCard.tolerance": "· goddefiant ±{tolerance}",
  "c.ObjectiveCard.tolerance_2": "Goddefiant",
  "c.ObjectiveCard.unit": "Uned",
  "c.ObjectiveCard.value": "Gwerth",
  "c.ObjectiveCard.yes_no": "Ie / na",
  "c.PlanForm.organization": "sefydliad:…",
  "c.PlanForm.parent_plan_pid_uuid": "pid y cynllun rhiant (UUID)",
  "c.PlanForm.start": "Dyddiad dechrau",
  "c.PlanForm.target": "Dyddiad targed",
  "c.PlanForm.date_hint":
    "Gall dyddiad fod yn flwyddyn (2026), yn fis (2026-09) neu yn ddiwrnod (2026-09-15).",
  "c.PlanForm.date_bad":
    "{field}: rhowch flwyddyn (2026), mis (2026-09) neu ddiwrnod (2026-09-15).",
  "c.PlanForm.lead": "Arweinydd (person:… neu worker:…)",
  "c.PlanForm.lead_bad": "{field}: rhowch person: neu worker: ac yna UUID.",
  "c.PlanForm.relation_n": "Perthynas {n}",
  "c.PlanForm.relationships": "Perthnasoedd â chynlluniau eraill",
  "c.PlanForm.relation": "Perthynas",
  "c.PlanForm.relation_plan": "Id y cynllun arall",
  "c.PlanForm.add_relation": "Ychwanegu perthynas",
  "l.enum.relation.ParentOf": "Rhiant i",
  "l.enum.relation.ChildOf": "Plentyn i",
  "l.enum.relation.DependsOn": "Yn dibynnu ar",
  "l.enum.relation.BlockedBy": "Wedi'i rwystro gan",
  "l.enum.relation.Supersedes": "Yn disodli",
  "l.enum.relation.SupersededBy": "Wedi'i ddisodli gan",
  "l.enum.relation.SimilarTo": "Tebyg i",
  "l.enum.relation.RelatedTo": "Yn gysylltiedig â",
  "c.PlanForm.proj_2026": "PROJ-2026",
  "c.RaciMatrix.complete": "cyflawn",
  "c.RaciMatrix.gaps": "Bylchau",
  "c.RaciMatrix.task": "Tasg",
  "c.RaciMatrix.who_does_what_raci_matrix":
    "Pwy sy'n gwneud beth (matrics RACI): pwy sy'n Gyfrifol, yn Atebol, wedi Ymgynghori ac wedi'i Hysbysu ar bob tasg",
  "c.RiskInputs.adds_cost": "Yn ychwanegu cost",
  "c.RiskInputs.by_business_days": "erbyn (diwrnodau gwaith)",
  "c.RiskInputs.currency": "Arian cyfred",
  "c.RiskInputs.delays_task": "Yn gohirio tasg",
  "c.RiskInputs.gbp": "EUR",
  "c.RiskInputs.none": "Dim",
  "c.RiskInputs.one_probability_covers_both_effects":
    "Mae un tebygolrwydd yn cwmpasu'r ddau effaith: mae risg sy'n gohirio tasg ac yn ychwanegu cost yn taro unwaith ac yn gwneud y ddau. Gadewch ran yn wag i'w gadael allan.",
  "c.RiskInputs.probability": "Tebygolrwydd (%)",
  "c.RiskInputs.save": "Cadw",
  "c.RiskInputs.saving": "Yn cadw…",
  "c.RiskInputs.simulation_inputs": "Mewnbynnau efelychu",
  "c.SCurve.actual": "Gwirioneddol",
  "c.SCurve.date": "Dyddiad",
  "c.SCurve.earned": "Enillwyd",
  "c.SCurve.line_planned_value_to_earned":
    "Llinell: gwerth cynlluniedig ({from} i {to}). ● gwerth enilledig a ■ cost gwirioneddol, dim ond ar ddiwrnodau a gofnodwyd ({snapshots} hyd yma). Toredig: cyllideb ar gwblhau, {money}.",
  "c.SCurve.no_curve_to_draw": "Dim cromlin i'w thynnu.",
  "c.SCurve.not_recorded": "heb ei gofnodi",
  "c.SCurve.planned": "Cynlluniedig",
  "c.SCurve.s_curve_planned_value_over":
    "Cromlin-S: gwerth cynlluniedig dros amser, gyda gwerth enilledig a chost gwirioneddol a gofnodwyd",
  "c.SCurve.the_same_figures_as_a": "Yr un ffigurau fel tabl",
  "c.VarianceTable.baselined": "Llinell sylfaen",
  "c.VarianceTable.duration": "Hyd Δ",
  "c.VarianceTable.finish": "Gorffen Δ",
  "c.VarianceTable.now": "Nawr",
  "c.VarianceTable.schedule_variance_against_the_baseli":
    "Amrywiant amserlen yn erbyn y llinell sylfaen, mewn diwrnodau gwaith",
  "c.VarianceTable.standing": "Safle",
  "c.VarianceTable.start": "Dechrau Δ",
  "c.VarianceTable.task": "Tasg",
  "c.VarianceTable.the_plan_s_finish_is": "Nid yw diwedd y cynllun wedi newid.",
  "c.VarianceTable.the_plan_s_own_finish":
    "Ni ellir cymharu diwedd y cynllun ei hun.",
  "p.announcements.announcements": "Cyhoeddiadau",
  "p.announcements.announcements_ppm": "Cyhoeddiadau — PPM",
  "p.announcements.expires_optional": "Daw i ben (dewisol)",
  "p.announcements.important": "Pwysig",
  "p.announcements.info": "Gwybodaeth",
  "p.announcements.loading": "Yn llwytho…",
  "p.announcements.message": "Neges",
  "p.announcements.nothing_has_been_announced": "Ni chyhoeddwyd dim.",
  "p.announcements.pin_to_the_top": "Pinio i'r brig",
  "p.announcements.pinned": "· Wedi'i binio",
  "p.announcements.publish": "Cyhoeddi",
  "p.announcements.publish_an_announcement": "Cyhoeddi cyhoeddiad",
  "p.announcements.publishing_needs_the_announcements_p":
    "Mae cyhoeddi angen y caniatâd cyhoeddiadau.",
  "p.announcements.retract": "Tynnu'n ôl",
  "p.announcements.severity": "Difrifoldeb",
  "p.announcements.title": "Teitl",
  "p.announcements.urgent": "Brys",
  "p.auditor.action": "Gweithred",
  "p.auditor.actor": "Gweithredwr",
  "p.auditor.actor_less_recorded_actions":
    "Gweithredoedd a gofnodwyd heb weithredwr:",
  "p.auditor.audit_trail": "Llwybr archwilio",
  "p.auditor.bearer_sub": "is y daliwr",
  "p.auditor.detail": "Manylion",
  "p.auditor.entity": "Endid",
  "p.auditor.evidence_pack_csv": "Pecyn tystiolaeth (CSV)",
  "p.auditor.filter": "Hidlo",
  "p.auditor.findings": "Canfyddiadau",
  "p.auditor.no_audit_rows_match": "Nid oes unrhyw resi archwilio'n cyfateb.",
  "p.auditor.no_findings": "Dim canfyddiadau.",
  "p.findings.proposal": "cynnig {id}",
  "p.findings.decision": "penderfyniad: {decision}",
  "p.findings.merged": "cyfunwyd {duplicate} i mewn i {main}",
  "p.findings.gate": "giât: {gate}",
  "p.findings.review": "adolygiad giât {id}",
  "p.findings.review_date": "dyddiad adolygu: {date}",
  "p.auditor.ppm": "{t} — PPM",
  "p.auditor.rows_distinct_actors_actor_less":
    "{returned} rhes · {distinct_actors} gweithredwr gwahanol · {actorless} heb weithredwr",
  "p.auditor.rule": "Rheol",
  "p.auditor.submitted_without_a_verified_token":
    "(cyflwynwyd heb docyn wedi'i ddilysu)",
  "p.auditor.when": "Pryd",
  "p.automations.action": "gweithred",
  "p.automations.action_2": "Gweithred",
  "p.automations.add_label": "ychwanegu label",
  "p.automations.any": "unrhyw un",
  "p.automations.assign": "neilltuo",
  "p.automations.assignee": "neilltuwyd i",
  "p.automations.automation": "awtomeiddio",
  "p.automations.automations_ppm": "Awtomeiddio — PPM",
  "p.automations.blank_every_plan": "gwag = pob cynllun",
  "p.automations.cancel": "Canslo",
  "p.automations.claim_based_so_a_deadline":
    "Yn seiliedig ar hawlio, felly mae terfyn amser yn tanio unwaith yn unig hyd yn oed os bydd y tician a sgubo â llaw yn rasio.",
  "p.automations.configure_a_rule_once_as":
    "Ffurfweddwch reol unwaith; wrth i eitemau symud ar draws y bwrdd mae'r platfform yn ei chymhwyso. Nid yw rheolau byth yn rhwystro'r symudiad a'u sbardunodd — cofnodir methiant fel rhediad a fethodd, nid dadwneud.",
  "p.automations.delete": "Dileu",
  "p.automations.detail": "Manylion",
  "p.automations.disable": "Analluogi",
  "p.automations.due": "Dyledus",
  "p.automations.enable": "Galluogi",
  "p.automations.every_plan": "pob cynllun",
  "p.automations.expire_review": "dod â'r adolygiad i ben",
  "p.automations.from": "o",
  "p.automations.in_calendar_days": "mewn diwrnodau calendr",
  "p.automations.label": "label",
  "p.automations.message": "neges",
  "p.automations.name": "enw",
  "p.automations.name_2": "Enw",
  "p.automations.no_rules_configured": "Dim rheolau wedi'u ffurfweddu.",
  "p.automations.nothing_has_fired_yet": "Nid oes dim wedi tanio eto.",
  "p.automations.nothing_pending": "Dim yn aros.",
  "p.automations.notify": "hysbysu",
  "p.automations.off": "i ffwrdd",
  "p.automations.on": "ymlaen",
  "p.automations.operator": "gweithredwr",
  "p.automations.outcome": "Canlyniad",
  "p.automations.person_uuid": "person:<uuid>",
  "p.automations.plan_pid": "pid y cynllun",
  "p.automations.plan_stage_changed": "newidiodd cam y cynllun",
  "p.automations.recipient": "derbynnydd",
  "p.automations.review_submitted": "cyflwynwyd adolygiad",
  "p.automations.rules": "Rheolau",
  "p.automations.runs": "Rhediadau",
  "p.automations.save_rule": "Cadw'r rheol",
  "p.automations.schedule_action": "gweithred amserlen",
  "p.automations.scope": "Cwmpas",
  "p.automations.set_and_forget": "Gosod ac anghofio",
  "p.automations.set_task_status": "gosod statws tasg",
  "p.automations.source": "Ffynhonnell",
  "p.automations.state": "Cyflwr",
  "p.automations.status": "statws",
  "p.automations.subject": "Pwnc",
  "p.automations.sweep_due_actions": "Sgubo gweithredoedd sy'n ddyledus",
  "p.automations.task_moved": "symudwyd tasg",
  "p.automations.then": "yna",
  "p.automations.to": "i",
  "p.automations.trigger": "sbardun",
  "p.automations.trigger_2": "Sbardun",
  "p.automations.when": "Pryd",
  "p.automations.workflow_automation": "Awtomeiddio llif gwaith",
  "p.board.amber": "ambr",
  "p.board.amount": "Swm",
  "p.board.benefit_realizations": "gwireddu buddion",
  "p.board.board_pack": "Pecyn bwrdd",
  "p.board.decision": "Penderfyniad",
  "p.board.decisions_in_window": "Penderfyniadau yn y ffenestr",
  "p.board.green": "gwyrdd",
  "p.board.investment_decisions": "Penderfyniadau buddsoddi",
  "p.board.kind": "Math",
  "p.board.milestones_completed": "cerrig milltir wedi'u cwblhau",
  "p.board.no_decisions_in_the_window": "Dim penderfyniadau yn y ffenestr.",
  "p.board.no_investment_decisions_recorded":
    "Dim penderfyniadau buddsoddi wedi'u cofnodi.",
  "p.board.no_snapshots_captured_yet": "Dim cipluniau wedi'u cipio eto.",
  "p.board.open_exposure": "Amlygiad agored",
  "p.board.portfolios": "Portffolios",
  "p.board.ppm": "{t} — PPM",
  "p.board.realized_in_window": "Gwireddwyd yn y ffenestr:",
  "p.board.red_portfolios": "portffolios coch",
  "p.board.subject": "Pwnc",
  "p.board.older_left_out":
    "Dim ond y cipluniau diweddaraf a ddangosir. Mae rhai hŷn wedi'u gadael allan.",
  "p.board.take_snapshot_now": "Cymryd ciplun nawr",
  "p.board.taken": "Cymerwyd",
  "p.board.tranches_released": "cyfrannau a ryddhawyd",
  "p.board.trends": "Tueddiadau",
  "p.board.unattributed_events":
    "({unattributed_events} digwyddiad heb ei briodoli)",
  "p.board.what": "Beth",
  "p.board.when": "Pryd",
  "p.board.window": "ffenestr {from} → {to}",
  "p.board.work_items": "Eitemau gwaith",
  "p.calendar.all": "(pob un)",
  "p.calendar.done": "· wedi'i wneud",
  "p.calendar.kind": "Math",
  "p.calendar.no_milestones_match": "Dim cerrig milltir yn cyfateb.",
  "p.calendar.ppm": "{t} — PPM",
  "p.capacity.capacity_ppm": "Capasiti — PPM",
  "p.capacity.from": "o",
  "p.capacity.hatched_extension_proposed_not_count":
    "estyniad â llinellau: arfaethedig, heb ei gyfrif",
  "p.capacity.legend": "Allwedd",
  "p.capacity.over": "dros",
  "p.capacity.over_capacity_solid_bar_firm":
    "dros y capasiti (bar solet: archebion cadarn; llinell: capasiti mewn grym)",
  "p.capacity.proposed": "Cynigiwyd",
  "p.capacity.to": "i",
  "p.capacity.window": "ffenestr: {from} → {to}",
  "p.capacity.within_capacity": "o fewn y capasiti",
  "p.capacity.within_capacity_but_committing_the":
    "o fewn y capasiti, ond byddai ymrwymo i'r archebion arfaethedig yn ei ragori",
  "p.ceo.all_announcements": "Pob cyhoeddiad",
  "p.ceo.all_key_measures": "Pob mesur allweddol",
  "p.ceo.all_milestones": "Pob carreg filltir",
  "p.ceo.and_more": "ac {more} yn rhagor",
  "p.ceo.announcements": "Cyhoeddiadau",
  "p.ceo.ceo_dashboard": "Dangosfwrdd y Prif Weithredwr",
  "p.ceo.ceo_dashboard_ppm": "Dangosfwrdd y Prif Weithredwr — PPM",
  "p.ceo.decision_log": "Log penderfyniadau",
  "p.ceo.escalated_risks": "risgiau a uwchgyfeiriwyd",
  "p.ceo.every_kpi_is_on_target": "● Mae pob KPI ar y targed.",
  "p.ceo.executive_detail": "Manylion gweithredol",
  "p.ceo.key_measures_needing_a_look": "Mesurau allweddol sydd angen golwg",
  "p.ceo.loading": "Yn llwytho…",
  "p.ceo.milestones_to_watch": "Cerrig milltir i'w gwylio",
  "p.ceo.no_data_yet": "Dim data eto",
  "p.ceo.no_decisions_recorded_yet": "Dim penderfyniadau wedi'u cofnodi eto.",
  "p.ceo.no_kpis_defined_yet": "Dim KPIau wedi'u diffinio eto.",
  "p.ceo.no_open_milestones": "Dim cerrig milltir agored.",
  "p.ceo.no_portfolio_is_over_budget": "● Nid oes portffolio dros y gyllideb",
  "p.ceo.nothing_has_been_announced": "Ni chyhoeddwyd dim.",
  "p.ceo.over_budget": "▲ Dros y gyllideb: {join}",
  "p.ceo.overdue_milestones":
    "{overdueMilestones} carreg filltir sydd wedi mynd heibio'r dyddiad",
  "p.ceo.portfolio_health": "Iechyd portffolio",
  "p.ceo.recent_decisions": "Penderfyniadau diweddar",
  "p.ceo.red_amber_green": "■ {red} coch · ▲ {amber} ambr · ● {green} gwyrdd",
  "p.ceo.risk_and_money": "Risg ac arian",
  "p.ceo.risk_register": "Cofrestr risgiau",
  "p.compliance.compliance_risk_register": "Cofrestr risgiau cydymffurfiaeth",
  "p.compliance.conformance_findings": "Canfyddiadau cydymffurfio",
  "p.compliance.detail": "Manylion",
  "p.compliance.exposure": "Amlygiad",
  "p.compliance.gate_review_recency_threshold_calend":
    "trothwy diweddarwch adolygiad porth: {review_days} diwrnod calendr",
  "p.compliance.item": "Eitem",
  "p.compliance.no_compliance_risks_recorded":
    "Dim risgiau cydymffurfiaeth wedi'u cofnodi.",
  "p.compliance.no_conformance_findings": "Dim canfyddiadau cydymffurfio.",
  "p.compliance.open_exposure": "amlygiad agored {open_exposure}",
  "p.compliance.owner": "Perchennog",
  "p.compliance.ppm": "{t} — PPM",
  "p.compliance.risk": "Risg",
  "p.compliance.rule": "Rheol",
  "p.compliance.status": "Statws",
  "p.cost_rates.a_person": "Person",
  "p.cost_rates.a_role": "Rôl",
  "p.cost_rates.add_a_rate_table": "Ychwanegu tabl cyfraddau",
  "p.cost_rates.add_rate": "Ychwanegu cyfradd",
  "p.cost_rates.add_table": "Ychwanegu tabl",
  "p.cost_rates.cost_rates": "Cyfraddau cost",
  "p.cost_rates.cost_rates_are_finance_data":
    "Data cyllid yw cyfraddau cost. Nid oes gennych fynediad atynt.",
  "p.cost_rates.cost_rates_ppm": "Cyfraddau cost — PPM",
  "p.cost_rates.currency": "Arian cyfred",
  "p.cost_rates.effective_from": "Yn effeithiol o",
  "p.cost_rates.for": "Ar gyfer",
  "p.cost_rates.from": "O",
  "p.cost_rates.name": "Enw",
  "p.cost_rates.no_rate_tables_yet": "Dim tablau cyfraddau eto.",
  "p.cost_rates.no_rate_yet_work_by":
    "Dim cyfradd eto: nid yw gwaith gan y {v} hwn yn cael ei gostio.",
  "p.cost_rates.per_hour": "Fesul awr",
  "p.cost_rates.person_person_reference": "Person (cyfeirnod person:…)",
  "p.cost_rates.role": "Rôl",
  "p.cost_risk.band_for_lines_with_no":
    "Band ar gyfer llinellau heb amcangyfrif (± %)",
  "p.cost_risk.distribution": "Dosbarthiad",
  "p.cost_risk.iterations": "Ailadroddiadau",
  "p.cost_risk.pert": "PERT",
  "p.cost_risk.portfolio_cost_risk": "Risg cost portffolio",
  "p.cost_risk.portfolio_cost_risk_ppm": "Risg cost portffolio — PPM",
  "p.cost_risk.resources": "Adnoddau",
  "p.cost_risk.run": "Rhedeg",
  "p.cost_risk.running": "Yn rhedeg…",
  "p.cost_risk.seed": "Hedyn",
  "p.cost_risk.shows_people_instead": "yn dangos pobl yn lle hynny.",
  "p.cost_risk.triangular": "Trionglog",
  "p.cost_risk.what_all_your_plans_together":
    "Beth allai eich holl gynlluniau gyda'i gilydd gostio, o ystyried amrediad pob llinell gyllideb a'r risgiau sy'n ychwanegu cost. Mae pob arian cyfred ar ei ben ei hun; ni chânt byth eu hadio.",
  "p.dashboard.dashboard_ppm": "Dangosfwrdd — PPM",
  "p.display.display": "Arddangos",
  "p.display.display_ppm": "Arddangos — PPM",
  "p.display.dyslexia_friendly_font": "Ffont cyfeillgar i ddyslecsia",
  "p.display.go_back_to_the_default":
    "Dychwelyd i'r rhagosodiad ar gyfer fy rôl",
  "p.display.how_the_app_looks_and":
    "Sut mae'r ap yn edrych ac yn darllen. Nid yw'r rhain byth yn newid yr hyn y gallwch ei wneud.",
  "p.display.keeps_the_everyday_pages_in":
    "Yn cadw'r tudalennau bob dydd o'ch blaen (Fy ngwaith, Cynlluniau, Bwrdd, Calendr, Taith) ac yn rhoi'r gweddill y tu ôl i ddolen “Rhagor”. Mae pob tudalen yno o hyd ac yn dal i weithio.",
  "p.display.sign_in_to_keep_these":
    "Mewngofnodwch i gadw'r rhain ar eich cyfrif yn ogystal ag ar y ddyfais hon.",
  "p.display.simple_view": "Golwg syml",
  "p.display.this_is_the_default_for":
    "Dyma'r rhagosodiad ar gyfer eich rôl: {v}.",
  "p.display.use_simple_view": "Defnyddio golwg syml",
  "p.display.sections_title": "Adrannau yn y bar uchaf",
  "p.display.sections_help":
    "Dad-diciwch adran i'w chuddio o'r bar uchaf. Mae'n dal i fod un cam i ffwrdd yn ei chyfeiriad, a gallwch ei dangos eto yma. Ni chaiff dim ei gadw nes i chi guddio un, felly bydd adrannau a ychwanegir yn nes ymlaen yn eich cyrraedd.",
  "p.display.sections_legend": "Dangos yr adrannau hyn",
  "p.display.sections_hidden_count_one": "{n} adran wedi'i chuddio",
  "p.display.sections_hidden_count_other": "{n} adran wedi'u cuddio",
  "p.display.sections_none_hidden": "Nid oes adran wedi'i chuddio.",
  "p.display.sections_show_all": "Dangos pob adran",
  "p.display.week_start_title": "Diwrnod cyntaf yr wythnos",
  "p.display.week_start_help":
    "Lle mae calendrau'n dechrau pob wythnos. Yn ddiofyn mae'n dilyn yr iaith a ddewisoch; mae rhifau'r wythnosau'n aros yn wythnosau ISO, sy'n dechrau ddydd Llun.",
  "p.display.week_start_label": "Mae wythnosau'n dechrau ar",
  "p.display.week_start_locale": "Diwrnod arferol yr iaith",
  "p.display.week_start_mon": "Dydd Llun",
  "p.display.week_start_sun": "Dydd Sul",
  "p.display.week_start_sat": "Dydd Sadwrn",
  "p.display.use_the_dyslexia_friendly_font":
    "Defnyddio'r ffont cyfeillgar i ddyslecsia",
  "p.display.uses_the_opendyslexic_typeface_with":
    "Yn defnyddio'r wynebfath OpenDyslexic, gyda bylchau ehangach rhwng llythrennau, geiriau a llinellau.",
  "p.display.you_chose_this": "Chi a ddewisodd hyn.",
  "p.documents.controlled_documents": "Dogfennau a reolir",
  "p.documents.create_document": "Creu dogfen",
  "p.documents.document": "Dogfen",
  "p.documents.documents": "Dogfennau",
  "p.documents.documents_ppm": "Dogfennau — PPM",
  "p.documents.first_draft": "Drafft cyntaf",
  "p.documents.in_force": "Mewn grym",
  "p.documents.loading": "Yn llwytho…",
  "p.documents.new_document": "Dogfen newydd",
  "p.documents.no_documents_yet": "Dim dogfennau eto.",
  "p.documents.pid.approver_s_id": "ID y cymeradwywr",
  "p.documents.pid.date": "Dyddiad",
  "p.documents.pid.document": "Dogfen",
  "p.documents.pid.documents": "← Dogfennau",
  "p.documents.pid.look_up": "Edrych i fyny",
  "p.documents.pid.nothing_was_in_force_on": "Nid oedd dim mewn grym ar {on}.",
  "p.documents.pid.person_id": "ID person",
  "p.documents.pid.save_draft": "Cadw'r drafft",
  "p.documents.pid.send_back": "Anfon yn ôl",
  "p.documents.pid.switch_unsaved":
    "Nid yw eich newidiadau i'r fersiwn hon wedi'u cadw. Agor y fersiwn arall a'u colli?",
  "p.documents.pid.text": "Testun",
  "p.documents.pid.this_version_s_text_is":
    "Mae testun y fersiwn hon yn derfynol. Mae newid yn mynd i'r drafft nesaf.",
  "p.documents.pid.version": "Fersiwn {version}",
  "p.documents.pid.version_was_in_force_on":
    "Roedd fersiwn {version} mewn grym ar {on}.",
  "p.documents.pid.versions": "Fersiynau",
  "p.documents.pid.what_changed": "Beth a newidiodd",
  "p.documents.pid.what_was_in_force_on": "Beth oedd mewn grym ar ddyddiad",
  "p.documents.policies_and_procedures_a_new":
    "Polisïau a gweithdrefnau. Caiff fersiwn newydd ei hadolygu a'i chymeradwyo cyn iddi ddod i rym, ac nid yw fersiwn mewn grym byth yn newid.",
  "p.documents.title": "Teitl",
  "p.documents.versions": "Fersiynau",
  "p.engineering.assignee": "Neilltuwyd i",
  "p.engineering.blocked_calendar_days": "Wedi'i rwystro (diwrnodau calendr)",
  "p.engineering.blocked_work": "Gwaith wedi'i rwystro",
  "p.engineering.declared_cause_failure_rate": "cyfradd methu achos datganedig",
  "p.engineering.delivery_links": "Dolenni darparu",
  "p.engineering.deploys_mo": "defnyddiadau ({window_months} mis)",
  "p.engineering.devops_metrics": "Metrigau DevOps",
  "p.engineering.environment": "Amgylchedd",
  "p.engineering.incidents": "digwyddiadau",
  "p.engineering.incidents_unresolved_counted_never_t":
    "{unresolved_incidents} digwyddiad heb eu datrys (wedi'u cyfrif, byth wedi'u hamseru).",
  "p.engineering.item": "Eitem",
  "p.engineering.items_carry_no_moscow_tag":
    "Nid oes tag moscow gan {untagged} eitem.",
  "p.engineering.median_recovery_h": "adferiad canolrifol (awr)",
  "p.engineering.moscow_scope": "Cwmpas MoSCoW",
  "p.engineering.no_deploy_events_ingested_yet":
    "Dim digwyddiadau defnyddio wedi'u hamlyncu eto.",
  "p.engineering.no_externally_tracked_items":
    "Dim eitemau a olrheinir yn allanol.",
  "p.engineering.nothing_blocked_ship_it": "Dim wedi'i rwystro. Ewch ati.",
  "p.engineering.ppm": "{t} — PPM",
  "p.engineering.releases": "Fersiynau rhyddhau",
  "p.engineering.task": "Tasg",
  "p.engineering.trackers": "Tracwyr",
  "p.engineering.untracked": "Heb eu holrhain:",
  "p.engineering.version": "Fersiwn",
  "p.engineering.when": "Pryd",
  "p.executive.actor": "Gweithredwr",
  "p.executive.aligned": "Wedi'i alinio",
  "p.executive.as_of": "ar {as_of}",
  "p.executive.benefits": "Buddion",
  "p.executive.benefits_realization": "Gwireddu buddion",
  "p.executive.calendar_days_since_update":
    "Diwrnodau calendr ers y diweddariad",
  "p.executive.collection": "Casgliad",
  "p.executive.currency": "Arian cyfred",
  "p.executive.decision": "Penderfyniad",
  "p.executive.decision_log": "Log penderfyniadau",
  "p.executive.escalated_risks": "Risgiau a uwchgyfeiriwyd",
  "p.executive.kind": "Math",
  "p.executive.largest_unaligned_items": "Yr eitemau mwyaf heb eu halinio",
  "p.executive.members": "Aelodau",
  "p.executive.no_decisions_recorded_yet":
    "Dim penderfyniadau wedi'u cofnodi eto.",
  "p.executive.no_target": "dim targed",
  "p.executive.non_financial_only": "anariannol yn unig ({non_financial})",
  "p.executive.open_exposure": "Amlygiad agored",
  "p.executive.overdue_milestones":
    "Cerrig milltir sydd wedi mynd heibio'r dyddiad",
  "p.executive.overrun_currencies": "Arian cyfred â gorwariant",
  "p.executive.planned_with_no_objective": "cynlluniedig heb amcan",
  "p.executive.portfolio": "Portffolio",
  "p.executive.portfolio_health": "Iechyd portffolio",
  "p.executive.ppm": "{t} — PPM",
  "p.executive.realization": "Gwireddu",
  "p.executive.realized": "Gwireddwyd",
  "p.executive.status": "Statws",
  "p.executive.strategic_alignment": "Aliniad strategol",
  "p.executive.subject": "Pwnc",
  "p.executive.target": "Targed",
  "p.executive.total": "Cyfanswm",
  "p.executive.unaligned": "Heb eu halinio",
  "p.executive.unaligned_spend": "Gwariant heb ei alinio",
  "p.executive.when": "Pryd",
  "p.financials.actual": "Gwirioneddol",
  "p.financials.as_of": "ar {as_of}",
  "p.financials.currency": "Arian cyfred",
  "p.financials.currency_exposure": "Amlygiad i arian cyfred",
  "p.financials.by_category": "Yn ôl categori",
  "p.financials.by_collection": "Yn ôl math o gynllun",
  "p.financials.by_portfolio": "Yn ôl portffolio",
  "p.financials.lines": "Llinellau",
  "p.financials.no_budget_lines_recorded_yet":
    "Dim llinellau cyllideb wedi'u cofnodi eto.",
  "p.financials.planned": "Cynlluniedig",
  "p.financials.ppm": "{t} — PPM",
  "p.financials.remaining": "Yn weddill",
  "p.financials.work_items": "Eitemau gwaith",
  "p.gantt.main_x": "{t} — Main X",
  "p.ideas.convert_target": "Trosi'r targed",
  "p.ideas.ideas_ppm": "Syniadau — PPM",
  "p.kpis.all": "Pob un",
  "p.kpis.blank_for_the_whole_portfolio": "gwag ar gyfer y portffolio cyfan",
  "p.kpis.daily": "Dyddiol",
  "p.kpis.define": "Diffinio",
  "p.kpis.define_a_key_measure_kpi": "Diffinio mesur allweddol (KPI)",
  "p.kpis.higher_is_better": "Uwch sydd orau",
  "p.kpis.key_measures_kpis": "Mesurau allweddol (KPIau)",
  "p.kpis.kpis_by_status": "KPIau yn ôl statws",
  "p.kpis.kpis_ppm": "KPIau — PPM",
  "p.kpis.loading": "Yn llwytho…",
  "p.kpis.lower_is_better": "Is sydd orau",
  "p.kpis.monthly": "Misol",
  "p.kpis.name": "Enw",
  "p.kpis.no_data_yet": "Dim data eto",
  "p.kpis.not_set": "Heb ei osod",
  "p.kpis.off_target": "Oddi ar y targed",
  "p.kpis.on_target": "Ar y targed",
  "p.kpis.percent_defects_gbp": "canran, diffygion, EUR…",
  "p.kpis.plan_optional_pid": "Cynllun (pid dewisol)",
  "p.kpis.quarterly": "Chwarterol",
  "p.kpis.read_how_often": "Darllen pa mor aml",
  "p.kpis.red_line": "Llinell goch",
  "p.kpis.show": "Dangos",
  "p.kpis.something_you_track_over_time":
    "Rhywbeth rydych yn ei olrhain dros amser yn erbyn targed, fel y gallwch weld yn gynnar a ydych ar y trywydd iawn.",
  "p.kpis.standing_measures_green_is_at":
    "Mesurau parhaol. Mae gwyrdd ar y targed neu'n well; mae coch ar y llinell goch neu'n waeth; mae ambr rhyngddynt. Mae KPI nad oes neb wedi'i ddarllen eto yn dangos “Dim data eto”.",
  "p.kpis.target": "Targed",
  "p.kpis.the_red_line_must_be":
    "Rhaid i'r llinell goch fod ar ochr waeth y targed. Graddiwch werthoedd i rifau cyfan (pwyntiau sail, ceiniogau).",
  "p.kpis.unit": "Uned",
  "p.kpis.watch": "Gwylio",
  "p.kpis.weekly": "Wythnosol",
  "p.kpis.which_way_is_good": "Pa ffordd sy'n dda",
  "p.layout.display": "Arddangos",
  "p.layout.more": "Rhagor",
  "p.layout.simple_view": "Golwg syml: {v}",
  "p.lifecycle.as_of": "ar {as_of}",
  "p.lifecycle.in_an_unrecognized_phase": "mewn cam anabyddedig",
  "p.lifecycle.lifecycle": "Cylch bywyd",
  "p.lifecycle.lifecycle_ppm": "Cylch bywyd — PPM",
  "p.lifecycle.live": "Byw",
  "p.lifecycle.live_items_one":
    "{total} eitem fyw · trothwy aros yn ei unfan {stall}",
  "p.lifecycle.live_items_other":
    "{total} eitem fyw · trothwy aros yn ei unfan {stall}",
  "p.lifecycle.phase": "Cam",
  "p.lifecycle.share": "Rhannu",
  "p.lifecycle.stalled": "Wedi aros yn ei unfan",
  "p.lifecycle.where_everything_sits_across_the":
    "Lle mae popeth yn eistedd ar draws cylch bywyd yr her, fel nad yw'r cam nesaf byth yn syndod. Mae Wedi aros yn ei unfan yn cyfrif eitemau sydd wedi aros mewn cam yn hirach na'r trothwy.",
  "p.me.calendar.add": "Ychwanegu",
  "p.me.calendar.at_least_one_weekday_must":
    "Rhaid i o leiaf un diwrnod yr wythnos weithio.",
  "p.me.calendar.from": "O",
  "p.me.calendar.loading": "Yn llwytho…",
  "p.me.calendar.most_i_can_commit": "Y mwyaf y gallaf ymrwymo iddo (%)",
  "p.me.calendar.my_calendar": "Fy nghalendr",
  "p.me.calendar.my_calendar_ppm": "Fy nghalendr — PPM",
  "p.me.calendar.my_days_off": "Fy niwrnodau i ffwrdd",
  "p.me.calendar.my_work": "← Fy ngwaith",
  "p.me.calendar.none_set": "Dim wedi'i osod.",
  "p.me.calendar.note": "Nodyn",
  "p.me.calendar.part_time_spells_and_leave": "Cyfnodau rhan-amser a gwyliau",
  "p.me.calendar.remove": "Tynnu",
  "p.me.calendar.save": "Cadw",
  "p.me.calendar.saved": "Cadwyd.",
  "p.me.calendar.the_days_i_work": "Y diwrnodau rwy'n gweithio",
  "p.me.calendar.the_most_of_your_time":
    "Y mwyaf o'ch amser y gallwch ymrwymo iddo rhwng dau ddyddiad: 60 ar gyfer cyfnod rhan-amser, 0 ar gyfer gwyliau. Y tu allan i'r dyddiadau hyn mae'n 100. Darllenir capasiti ddiwrnod wrth ddiwrnod, felly ni chaiff cyfnod byr byth ei gyfartaleddu i ffwrdd.",
  "p.me.calendar.to": "{from} i {to}: {max_percent}%{v}",
  "p.me.calendar.to_2": "I",
  "p.me.due": "· dyledus {due_date}",
  "p.me.in_plans_you_cannot_read":
    "· {omitted_unreadable} mewn cynlluniau na allwch eu darllen",
  "p.me.loading": "Yn llwytho…",
  "p.me.my_calendar": "Fy nghalendr",
  "p.me.my_work": "Fy ngwaith",
  "p.me.my_work_ppm": "Fy ngwaith — PPM",
  "p.me.nothing_assigned_to_you_enjoy": "Dim wedi'i neilltuo i chi. Mwynhewch.",
  "p.me.open": "{today} ({tz}) · {total} ar agor",
  "p.me.showing_the_first_500": "· yn dangos y 500 cyntaf",
  "p.me.the_days_you_work_so":
    "— y diwrnodau rydych yn gweithio, fel bod eich dyddiadau yn onest.",
  "p.me.your_sign_in_identity_cannot":
    "Ni ellir paru eich hunaniaeth mewngofnodi â neilltuo tasgau, felly ni ellir rhestru dim yma eto.",
  "p.milestones.a_milestone_is_a_dated":
    "Addewid â dyddiad yw carreg filltir. Cysylltwch hi â'r tasgau y mae'n aros amdanynt a chyflawnir hi pan fyddant wedi'u gwneud, gyda rhagolwg o'r amserlen; gadewch hi heb ei chysylltu ac mae person yn ei marcio'n gyflawn.",
  "p.milestones.achieved": "Cyflawnwyd",
  "p.milestones.all": "Pob un",
  "p.milestones.due_soon": "Dyledus yn fuan",
  "p.milestones.forecast": "Rhagolwg:",
  "p.milestones.late": "Hwyr",
  "p.milestones.loading": "Yn llwytho…",
  "p.milestones.milestones": "Cerrig milltir",
  "p.milestones.milestones_by_status": "Cerrig milltir yn ôl statws",
  "p.milestones.milestones_ppm": "Cerrig milltir — PPM",
  "p.milestones.show": "Dangos",
  "p.milestones.upcoming": "I ddod",
  "p.objectives.objectives_ppm": "Amcanion — PPM",
  "p.objectives.period_e_g_2026_h2": "Cyfnod (e.e. 2026-H2)",
  "p.okrs.2026_q4_blank_for_all": "2026-Q4 (gwag ar gyfer pob un)",
  "p.okrs.a_goal_with_a_few":
    "Nod, gydag ychydig o ganlyniadau mesuradwy sy'n dangos a gyrhaeddoch chi ef.",
  "p.okrs.create": "Creu",
  "p.okrs.goals_and_key_results_okrs": "Nodau a chanlyniadau allweddol (OKRau)",
  "p.okrs.loading": "Yn llwytho…",
  "p.okrs.new_objective": "Amcan newydd",
  "p.okrs.objectives_and_key_results_scores":
    "Amcanion a chanlyniadau allweddol. Cyfrifir y sgorau o'r cofrestriadau bob tro y byddwch yn edrych; ni chaiff dim ei storio a allai ddyddio.",
  "p.okrs.okrs_ppm": "OKRau — PPM",
  "p.okrs.period": "Cyfnod",
  "p.okrs.show": "Dangos",
  "p.okrs.title": "Teitl",
  "p.onboarding.a_role_by_role_first":
    "Taith gerdded awr gyntaf, rôl wrth rôl. Mae pob cam yn enwi'r dudalen y mae'n glanio arni. Trefn awgrymedig yw hon, nid hawliad wedi'i fesur o \"byddwch yn gynhyrchiol mewn N munud\" — nid oes neb wedi'i amseru.",
  "p.onboarding.onboarding_ppm": "Ymsefydlu — PPM",
  "p.onboarding.operator_onboarding": "Ymsefydlu gweithredwyr",
  "p.plans.main_x": "{t} — Main X",
  "p.plans.merge.ppm": "{t} — PPM",
  "p.plans.new.main_x": "{t} — Main X",
  "p.plans.pid.board.action": "gweithred",
  "p.plans.pid.board.add_note": "Ychwanegu nodyn",
  "p.plans.pid.board.add_sprint": "Ychwanegu sbrint",
  "p.plans.pid.board.add_task": "Ychwanegu tasg",
  "p.plans.pid.board.board": "Bwrdd",
  "p.plans.pid.board.burndown": "Llosgi i lawr — {name}",
  "p.plans.pid.board.convert_to_task": "Trosi'n dasg",
  "p.plans.pid.board.created_moves_blocked_now":
    "{length} wedi'u creu · {length2} symudiad · {length3} wedi'u rhwystro nawr",
  "p.plans.pid.board.date": "Dyddiad",
  "p.plans.pid.board.feedback": "adborth",
  "p.plans.pid.board.improve": "gwella",
  "p.plans.pid.board.new_task_title": "Teitl tasg newydd",
  "p.plans.pid.board.no_notes_for_this_sprint":
    "Dim nodiadau ar gyfer y sbrint hwn eto.",
  "p.plans.pid.board.none": "(dim)",
  "p.plans.pid.board.note": "Nodyn",
  "p.plans.pid.board.note_body": "Corff y nodyn",
  "p.plans.pid.board.note_category": "Categori'r nodyn",
  "p.plans.pid.board.points_done": "Pwyntiau wedi'u gwneud",
  "p.plans.pid.board.ppm": "{t} — PPM",
  "p.plans.pid.board.pts": "pwyntiau",
  "p.plans.pid.board.remaining_of": "Yn weddill o {total_tasks}",
  "p.plans.pid.board.retro_feedback_notes": "Nodiadau ôl-weithredol / adborth",
  "p.plans.pid.board.sprint": "Sbrint",
  "p.plans.pid.board.sprint_end": "Diwedd y sbrint",
  "p.plans.pid.board.sprint_name": "Enw'r sbrint",
  "p.plans.pid.board.sprint_start": "Dechrau'r sbrint",
  "p.plans.pid.board.sprints": "Sbrintiau",
  "p.plans.pid.board.standup_last_24h": "Cyfarfod sefyll (24 awr ddiwethaf)",
  "p.plans.pid.board.story_points": "Pwyntiau stori",
  "p.plans.pid.board.task_created": "→ crëwyd tasg",
  "p.plans.pid.board.tasks_done": "Tasgau wedi'u gwneud",
  "p.plans.pid.board.unpointed": "Heb bwyntiau",
  "p.plans.pid.board.velocity": "Cyflymder",
  "p.plans.pid.board.went_well": "aeth yn dda",
  "p.plans.pid.calendar.at_least_one_weekday_must":
    "Rhaid i o leiaf un diwrnod yr wythnos weithio.",
  "p.plans.pid.calendar.critical_path": "← Llwybr critigol",
  "p.plans.pid.calendar.holidays": "Gwyliau",
  "p.plans.pid.calendar.loading": "Yn llwytho…",
  "p.plans.pid.calendar.my_calendar": "Fy nghalendr",
  "p.plans.pid.calendar.save_calendar": "Cadw'r calendr",
  "p.plans.pid.calendar.saved": "Cadwyd.",
  "p.plans.pid.calendar.their_work_then_happens_only":
    "); yna dim ond ar ddiwrnodau pan fo'r ddau galendr yn gweithio y bydd eu gwaith yn digwydd.",
  "p.plans.pid.calendar.working_calendar": "Calendr gwaith",
  "p.plans.pid.calendar.working_calendar_ppm": "Calendr gwaith — PPM",
  "p.plans.pid.calendar.working_weekdays": "Diwrnodau'r wythnos sy'n gweithio",
  "p.plans.pid.cost_risk.band_for_lines_with_no":
    "Band ar gyfer llinellau heb amcangyfrif (± %)",
  "p.plans.pid.cost_risk.cost_and_schedule_together":
    "Cost ac amserlen gyda'i gilydd",
  "p.plans.pid.cost_risk.cost_risk": "Risg cost",
  "p.plans.pid.cost_risk.cost_risk_ppm": "Risg cost — PPM",
  "p.plans.pid.cost_risk.distribution": "Dosbarthiad",
  "p.plans.pid.cost_risk.iterations": "Ailadroddiadau",
  "p.plans.pid.cost_risk.many_what_if_runs_of":
    "Mae llawer o redeg-os y gyllideb yn dangos amrediad y costau terfynol a pha mor debygol yw pob un.",
  "p.plans.pid.cost_risk.pert": "PERT",
  "p.plans.pid.cost_risk.plan": "← Cynllun",
  "p.plans.pid.cost_risk.run": "Rhedeg",
  "p.plans.pid.cost_risk.running": "Yn rhedeg…",
  "p.plans.pid.cost_risk.seed": "Hedyn",
  "p.plans.pid.cost_risk.triangular": "Trionglog",
  "p.plans.pid.cost_risk.whole_portfolio": "Y portffolio cyfan",
  "p.plans.pid.costs.a_recorded_cost_keeps_the":
    "Mae cost a gofnodwyd yn cadw'r gyfradd y'i prisiwyd arni; nid yw newid cyfradd diweddarach byth yn ei hailysgrifennu.",
  "p.plans.pid.costs.add_an_expense": "Ychwanegu cost",
  "p.plans.pid.costs.add_expense": "Ychwanegu cost",
  "p.plans.pid.costs.all_at_the_end": "Y cyfan ar y diwedd",
  "p.plans.pid.costs.all_at_the_start": "Y cyfan ar y dechrau",
  "p.plans.pid.costs.amount": "Swm",
  "p.plans.pid.costs.an_expense_of_so_it":
    "▲ Mae cost o {money} {reason}, felly nid yw yn y cyfnodau.",
  "p.plans.pid.costs.choose": "Dewiswch…",
  "p.plans.pid.costs.cost_rates": "Cyfraddau cost",
  "p.plans.pid.costs.costs": "Costau",
  "p.plans.pid.costs.costs_and_rates_are_finance":
    "Data cyllid yw costau a chyfraddau. Nid oes gennych fynediad atynt.",
  "p.plans.pid.costs.tasks_off":
    "Mae'r offeryn tasgau wedi'i ddiffodd ar gyfer y cynllun hwn, felly ni ellir ychwanegu cost at dasg.",
  "p.plans.pid.costs.costs_ppm": "Costau — PPM",
  "p.plans.pid.costs.currency": "Arian cyfred",
  "p.plans.pid.costs.description": "Disgrifiad",
  "p.plans.pid.costs.evenly_across_the_task": "Yn gyfartal ar draws y dasg",
  "p.plans.pid.costs.falls": "Yn disgyn",
  "p.plans.pid.costs.fixed_cost": "Cost sefydlog",
  "p.plans.pid.costs.kind": "Math",
  "p.plans.pid.costs.material": "Sylweddol",
  "p.plans.pid.costs.no_time_has_been_costed":
    "Nid oes amser wedi'i gostio eto.",
  "p.plans.pid.costs.nothing_could_be_costed_yet":
    "Ni ellid costio dim eto: ychwanegwch gyfraddau ar gyfer y bobl sy'n gwneud y gwaith, neu ychwanegwch gost.",
  "p.plans.pid.costs.per_period": "{currency}, fesul cyfnod",
  "p.plans.pid.costs.plan": "← Cynllun",
  "p.plans.pid.costs.planned_cost": "Cost gynlluniedig",
  "p.plans.pid.costs.record_labour_costs": "Cofnodi costau llafur",
  "p.plans.pid.costs.recorded_labour_cost": "Cost llafur a gofnodwyd",
  "p.plans.pid.costs.so_its_labour_is_not":
    "▲ {title} ({hoursText}): {reason}, felly nid yw ei lafur wedi'i gostio.",
  "p.plans.pid.costs.task": "Tasg",
  "p.plans.pid.costs.time_entries_are_not_costed":
    "▲ Nid yw {entries} cofnod amser ({hoursText}) wedi'u costio: heb eu cofnodi eto, neu heb gyfradd. Mae eu cost yn anhysbys, nid sero.",
  "p.plans.pid.costs.total": "Cyfanswm",
  "p.plans.pid.costs.work": "Gwaith",
  "p.plans.pid.critical_path.a_baseline_is_a_numbered":
    "Cipolwg wedi'i rifo o'r amserlen yw llinell sylfaen, a gedwir am byth: mae ailosod y llinell sylfaen yn creu'r fersiwn nesaf ac nid yw byth yn disodli un.",
  "p.plans.pid.critical_path.baselines": "Llinellau sylfaen",
  "p.plans.pid.critical_path.business_days": "diwrnodau gwaith",
  "p.plans.pid.critical_path.compare_with": "Cymharu â",
  "p.plans.pid.critical_path.constraint": "Cyfyngiad",
  "p.plans.pid.critical_path.constraint_date": "Dyddiad y cyfyngiad",
  "p.plans.pid.critical_path.critical_chains": "{count} cadwyn gritigol{more}.",
  "p.plans.pid.critical_path.chains_heading": "Cadwyni critigol",
  "p.plans.pid.critical_path.critical_path": "Llwybr critigol",
  "p.plans.pid.critical_path.critical_path_ppm": "Llwybr critigol — PPM",
  "p.plans.pid.critical_path.deadline_a_goal_it_shows":
    "Terfyn amser (nod: mae'n ymddangos fel llithriad negyddol, nid yw byth yn symud y dasg)",
  "p.plans.pid.critical_path.duration_business_days_0_is":
    "Hyd (diwrnodau gwaith; mae 0 yn garreg filltir)",
  "p.plans.pid.critical_path.external_task":
    "Mae'r dasg hon yn perthyn i gynllun arall, felly ni ellir ei newid yma. Agorwch y cynllun hwnnw i'w newid.",
  "p.plans.pid.critical_path.fields_unknown":
    "Ni ddywedodd y gwasanaeth beth sydd wedi'i gadw ar gyfer y dasg hon. Gallai cadw yma ddileu ei dechrau, ei hyd, ei chyfyngiad neu ei therfyn amser, felly mae'r ffurflen hon wedi'i diffodd. Gofynnwch i weinyddwr ddiweddaru'r gwasanaeth.",
  "p.plans.pid.critical_path.finish_no_earlier_than":
    "Gorffen dim cynharach na",
  "p.plans.pid.critical_path.finish_no_later_than": "Gorffen dim hwyrach na",
  "p.plans.pid.critical_path.gantt": "Gantt",
  "p.plans.pid.critical_path.loading": "Yn llwytho…",
  "p.plans.pid.critical_path.must_finish_on_overrides_logic":
    "Rhaid gorffen ar (yn diystyru rhesymeg)",
  "p.plans.pid.critical_path.must_start_on_overrides_logic":
    "Rhaid dechrau ar (yn diystyru rhesymeg)",
  "p.plans.pid.critical_path.near_critical_within": "Bron yn gritigol o fewn",
  "p.plans.pid.critical_path.network": "Rhwydwaith",
  "p.plans.pid.critical_path.no_baseline_yet_so_nothing":
    "Dim llinell sylfaen eto, felly ni ellir dweud dim am lithriad.",
  "p.plans.pid.critical_path.none_as_soon_as_possible":
    "Dim (cyn gynted â phosibl)",
  "p.plans.pid.critical_path.not_scheduled": "Heb ei amserlennu",
  "p.plans.pid.critical_path.optimistic_business_days":
    "Optimistaidd (diwrnodau gwaith)",
  "p.plans.pid.critical_path.pessimistic_business_days":
    "Pesimistaidd (diwrnodau gwaith)",
  "p.plans.pid.critical_path.plan": "← Cynllun",
  "p.plans.pid.critical_path.planned_start": "Dechrau cynlluniedig",
  "p.plans.pid.critical_path.range_for_schedule_risk":
    "Amrediad ar gyfer risg amserlen",
  "p.plans.pid.critical_path.range_saved": "Cadwyd yr amrediad.",
  "p.plans.pid.critical_path.reason_required_this_overrides_the":
    "Rheswm (gofynnol: mae hyn yn diystyru rhesymeg yr amserlen)",
  "p.plans.pid.critical_path.save_range": "Cadw'r amrediad",
  "p.plans.pid.critical_path.save_schedule": "Cadw'r amserlen",
  "p.plans.pid.critical_path.saved_moved": "Cadwyd. Symudodd:",
  "p.plans.pid.critical_path.saved_nothing_else_moved":
    "Cadwyd. Ni symudodd dim arall.",
  "p.plans.pid.critical_path.saving": "Yn cadw…",
  "p.plans.pid.critical_path.show_the_baseline_under_each":
    "Dangos y llinell sylfaen o dan bob bar",
  "p.plans.pid.critical_path.start_no_earlier_than": "Dechrau dim cynharach na",
  "p.plans.pid.critical_path.start_no_later_than": "Dechrau dim hwyrach na",
  "p.plans.pid.critical_path.table": "Tabl",
  "p.plans.pid.critical_path.take_baseline": "Cymryd llinell sylfaen",
  "p.plans.pid.critical_path.task": "Tasg",
  "p.plans.pid.critical_path.the_duration_above_is_the":
    "{taskRangeText}. Y hyd uchod yw'r gwerth tebygol.",
  "p.plans.pid.critical_path.the_longest_chain_of_tasks":
    "Y gadwyn hiraf o dasgau, sy'n gosod y dyddiad gorffen. Mae oedi i unrhyw dasg arni yn gohirio'r cynllun cyfan.",
  "p.plans.pid.critical_path.these_assignees_share_no_business":
    "Nid yw'r neilltuwyr hyn yn rhannu unrhyw ddiwrnod gwaith â chalendr y cynllun, felly defnyddiwyd calendr y cynllun ar eu cyfer: {join}.",
  "p.plans.pid.critical_path.this_network_has_tasks_too":
    "Mae gan y rhwydwaith hwn {length} tasg, gormod i'w tynnu'n ddefnyddiol. Mae'r tabl isod yn dweud yr un peth.",
  "p.plans.pid.critical_path.untitled": "(dienw)",
  "p.plans.pid.critical_path.version": "Fersiwn {version}: {reason} ({slice})",
  "p.plans.pid.critical_path.view": "Gweld",
  "p.plans.pid.critical_path.why_a_baseline_now": "Pam llinell sylfaen nawr?",
  "p.plans.pid.critical_path.working_calendar": "Calendr gwaith",
  "p.plans.pid.earned_value.a_percent_i_enter_flagged":
    "Canran a roddaf i (wedi'i nodi)",
  "p.plans.pid.earned_value.actual_cost": "Cost gwirioneddol",
  "p.plans.pid.earned_value.against_the_budget_vac":
    "O'i gymharu â'r gyllideb (VAC)",
  "p.plans.pid.earned_value.baseline_version":
    "fersiwn llinell sylfaen {baseline_version}",
  "p.plans.pid.earned_value.budget_at_completion": "Cyllideb ar gwblhau",
  "p.plans.pid.earned_value.unreadable":
    "Ni ellid cyfrifo ffigurau ar gyfer {join}, felly nid yw’n rhan o unrhyw ffigur uchod.",
  "p.plans.pid.earned_value.rollup_left_out":
    "Cynlluniau ag arian cyfred wedi’i adael allan o’r cyfansymiau hyn: {n}.",
  "p.plans.pid.earned_value.rollup_not_counted":
    "Cynlluniau y tu hwnt i derfyn un crynhoad, nad ydynt yn y cyfansymiau hyn: {n}.",
  "p.plans.pid.earned_value.budget_lines_in_have_no":
    "Nid oes llinell sylfaen gan linellau cyllideb yn {join}, felly nid ydynt yn rhan o unrhyw ffigur uchod ac ni chânt byth eu hadio at arian cyfred arall.",
  "p.plans.pid.earned_value.by_story_points_when_finished":
    "yn ôl pwyntiau stori, pan fyddant wedi gorffen",
  "p.plans.pid.earned_value.cancel": "Canslo",
  "p.plans.pid.earned_value.change": "Newid",
  "p.plans.pid.earned_value.complete": "{round}% wedi'i gwblhau",
  "p.plans.pid.earned_value.cost_index": "Mynegai cost (",
  "p.plans.pid.earned_value.cost_is": "Mae'r gost {word}.",
  "p.plans.pid.earned_value.cost_variance_ev_ac": "Amrywiant cost (EV − AC)",
  "p.plans.pid.earned_value.count_a_task_another_way":
    "Cyfrif tasg mewn ffordd arall",
  "p.plans.pid.earned_value.count_tasks": "Cyfrif tasgau",
  "p.plans.pid.earned_value.critical_path": "Llwybr critigol",
  "p.plans.pid.earned_value.earned_value": "Gwerth enilledig",
  "p.plans.pid.earned_value.earned_value_figures":
    "Ffigurau gwerth enilledig {currency}",
  "p.plans.pid.earned_value.earned_value_ppm": "Gwerth enilledig — PPM",
  "p.plans.pid.earned_value.final_cost_eac": "Cost derfynol (EAC)",
  "p.plans.pid.earned_value.finished_only": "wedi gorffen yn unig",
  "p.plans.pid.earned_value.forecast": "Rhagolwg",
  "p.plans.pid.earned_value.forecast_final_cost":
    "· cost derfynol ragolygedig {money}",
  "p.plans.pid.earned_value.forecasts_of_the_final_cost":
    "Rhagolygon {currency} o'r gost derfynol, pob un yn ôl ei fformiwla ei hun",
  "p.plans.pid.earned_value.governance": "← Llywodraethu",
  "p.plans.pid.earned_value.half_for_started":
    "hanner ar gyfer rhai a ddechreuwyd",
  "p.plans.pid.earned_value.is_the_work_finished_worth":
    "A yw'r gwaith a orffennwyd yn werth yr hyn a gynlluniwyd erbyn hyn, a beth gostiodd? Mae mynegai uwchlaw 1.00 yn well na'r cynllun.",
  "p.plans.pid.earned_value.leading_with_that_one_because":
    "Dechrau gyda'r un honno oherwydd {why}. Dangosir y lleill wrth ei hochr: mae pa un sy'n gywir yn dibynnu a fydd gorwariant y gorffennol yn parhau.",
  "p.plans.pid.earned_value.loading": "Yn llwytho…",
  "p.plans.pid.earned_value.manual": "â llaw",
  "p.plans.pid.earned_value.measured_as_of_percent_complete":
    "Mesurwyd ar {as_of}. Mae canran gyflawn yn waith a orffennwyd, nid amser a aeth heibio.",
  "p.plans.pid.earned_value.method": "Dull",
  "p.plans.pid.earned_value.only_when_finished":
    "dim ond pan fydd wedi gorffen",
  "p.plans.pid.earned_value.only_when_finished_2":
    "Dim ond pan fydd wedi gorffen",
  "p.plans.pid.earned_value.over_time": "Dros amser",
  "p.plans.pid.earned_value.percent_complete": "Canran gyflawn",
  "p.plans.pid.earned_value.planned_value": "Gwerth cynlluniedig",
  "p.plans.pid.earned_value.plans": "{plans} cynllun",
  "p.plans.pid.earned_value.progress_against_budget_earned_value":
    "Cynnydd yn erbyn y gyllideb (gwerth enilledig)",
  "p.plans.pid.earned_value.record_today_s_figures_now":
    "Cofnodi ffigurau heddiw nawr",
  "p.plans.pid.earned_value.recorded": "Cofnodwyd.",
  "p.plans.pid.earned_value.save": "Cadw",
  "p.plans.pid.earned_value.schedule_index": "Mynegai amserlen (",
  "p.plans.pid.earned_value.schedule_index_by_time":
    "Mynegai amserlen yn ôl amser (",
  "p.plans.pid.earned_value.schedule_is": "Mae'r amserlen {word}.",
  "p.plans.pid.earned_value.schedule_variance_ev_pv":
    "Amrywiant amserlen (EV − PV)",
  "p.plans.pid.earned_value.spi": "SPI {ratioOrReason} ·",
  "p.plans.pid.earned_value.started_work_counts_half":
    "mae gwaith a ddechreuwyd yn cyfrif hanner",
  "p.plans.pid.earned_value.started_work_counts_half_2":
    "Mae gwaith a ddechreuwyd yn cyfrif hanner",
  "p.plans.pid.earned_value.still_to_spend_etc": "Eto i'w wario (ETC)",
  "p.plans.pid.earned_value.task": "(tasg)",
  "p.plans.pid.earned_value.task_2": "Tasg",
  "p.plans.pid.earned_value.the_one_to_lead_with": "— yr un i arwain gyda hi",
  "p.plans.pid.earned_value.the_scheduler_also_records_them":
    "Mae'r trefnydd hefyd yn eu cofnodi bob dydd.",
  "p.plans.pid.earned_value.this_plan_and_everything_beneath":
    "Y cynllun hwn a phopeth oddi tano",
  "p.plans.pid.earned_value.unknown": "anhysbys",
  "p.plans.pid.earned_value.use_the_plan_s_method": "Defnyddio dull y cynllun",
  "p.plans.pid.earned_value.where_it_is_heading": "I ble mae'n mynd",
  "p.plans.pid.earned_value.why_required": "Pam (gofynnol)",
  "p.plans.pid.edit.main_x": "{t} — Main X",
  "p.plans.pid.flow.180_calendar_days": "180 diwrnod calendr",
  "p.plans.pid.flow.30_calendar_days": "30 diwrnod calendr",
  "p.plans.pid.flow.60_calendar_days": "60 diwrnod calendr",
  "p.plans.pid.flow.90_calendar_days": "90 diwrnod calendr",
  "p.plans.pid.flow.age": "Oed",
  "p.plans.pid.flow.aging_work_in_progress":
    "Gwaith ar y gweill sy'n heneiddio",
  "p.plans.pid.flow.arrival_rate": "Cyfradd cyrraedd (λ)",
  "p.plans.pid.flow.assignee": "Neilltuwyd i",
  "p.plans.pid.flow.blocked": "Wedi'i rwystro",
  "p.plans.pid.flow.calendar_day": "{v} / diwrnod calendr",
  "p.plans.pid.flow.column": "Colofn",
  "p.plans.pid.flow.columns": "Colofnau",
  "p.plans.pid.flow.concentrated": "crynodedig",
  "p.plans.pid.flow.constraints": "Cyfyngiadau",
  "p.plans.pid.flow.count": "Cyfrif",
  "p.plans.pid.flow.cumulative_flow": "Llif cronnus",
  "p.plans.pid.flow.cycle_time_is_work_in":
    "Amser beicio yw gwaith ar y gweill wedi'i rannu â'r trwybwn, felly mae gostwng cap yn ei fyrhau heb i neb weithio'n gyflymach.",
  "p.plans.pid.flow.detail": "Manylion",
  "p.plans.pid.flow.distributions": "Dosbarthiadau",
  "p.plans.pid.flow.first_pass_yield": "Cynnyrch pasio cyntaf",
  "p.plans.pid.flow.flow": "Llif",
  "p.plans.pid.flow.flow_efficiency": "Effeithlonrwydd llif",
  "p.plans.pid.flow.flow_ppm": "Llif — PPM",
  "p.plans.pid.flow.how_long_work_takes":
    "Pa mor hir y mae gwaith yn ei gymryd",
  "p.plans.pid.flow.how_long_work_takes_to":
    "Pa mor hir y mae gwaith yn ei gymryd i'w gwblhau, a faint sydd ar y gweill ar unwaith.",
  "p.plans.pid.flow.implied_cycle_time": "Amser beicio ymhlyg",
  "p.plans.pid.flow.item": "Eitem",
  "p.plans.pid.flow.limit": "Terfyn",
  "p.plans.pid.flow.max": "uchaf",
  "p.plans.pid.flow.mean": "cymedr",
  "p.plans.pid.flow.measure": "Mesur",
  "p.plans.pid.flow.min": "isaf",
  "p.plans.pid.flow.no_cap": "dim cap",
  "p.plans.pid.flow.no_expectation_yet": "dim disgwyliad eto",
  "p.plans.pid.flow.no_findings_yet": "Dim canfyddiadau eto.",
  "p.plans.pid.flow.no_finished_work_to_measure":
    "Dim gwaith gorffenedig i'w fesur eto.",
  "p.plans.pid.flow.not_enough_finished_items_yet":
    "Dim digon o eitemau gorffenedig eto.",
  "p.plans.pid.flow.not_started_finished_of":
    "{not_started} heb ddechrau · {finished} wedi gorffen o {tasks}",
  "p.plans.pid.flow.nothing_in_progress": "Dim ar y gweill.",
  "p.plans.pid.flow.observed_median": "Canolrif a arsylwyd",
  "p.plans.pid.flow.of_the_calendar_time_these":
    "O'r amser calendr a gymerodd yr eitemau hyn, faint ohono oedd rhywun yn gweithio arnynt? Mae effeithlonrwydd llif mewn gwaith gwybodaeth fel arfer yn mesur 5–15%, felly mae ffigur isel yn normal — y ciw yw'r canfyddiad, nid yr ymdrech.",
  "p.plans.pid.flow.of_the_transitions_behind_these":
    "Cafodd {percent} o'r trawsnewidiadau y tu ôl i'r ffigurau hyn eu syntheseiddio pan gyflwynwyd y log, nid eu harsylwi. Maent yn cadarnhau wrth i symudiadau bwrdd go iawn gronni.",
  "p.plans.pid.flow.percentiles_are_nearest_rank_so":
    "Mae canraneg yn agosaf-ei-safle, felly mae pob un yn eitem go iawn. Amser beicio yw'r hyn y mae'r tîm yn ei reoli; amser arweiniol yw'r hyn y mae'r gofynnwr yn aros amdano, a'r gwahaniaeth rhyngddynt yw pa mor hir y bu gwaith yn y ôl-groniad.",
  "p.plans.pid.flow.recoverable": "Adferadwy",
  "p.plans.pid.flow.rework": "Ailwneud",
  "p.plans.pid.flow.rule": "Rheol",
  "p.plans.pid.flow.service_level_expectation": "Disgwyliad lefel gwasanaeth",
  "p.plans.pid.flow.status": "Statws",
  "p.plans.pid.flow.strong_against_the_5_15": "Cryf yn erbyn y norm o 5–15%.",
  "p.plans.pid.flow.subject": "Pwnc",
  "p.plans.pid.flow.the_mean_is_shown_for":
    "Dangosir y cymedr er cyflawnrwydd ac nid yw'n disgrifio unrhyw eitem wirioneddol — dyfynnwch y p85.",
  "p.plans.pid.flow.the_plan_s_overall_ratio":
    ": mae cymhareb gyffredinol y cynllun ({percent}) ymhell o un yr eitem arferol ({percent2}). Mae'r rhan fwyaf o'r eitemau'n llifo; mae lleiafrif yn sownd. Mae hynny'n ateb gwahanol i ddarpariaeth sy'n araf yn unffurf — dewch o hyd i'r eitemau hynny yn hytrach nag ailwampio'r broses.",
  "p.plans.pid.flow.the_waste_is": "Y gwastraff yw",
  "p.plans.pid.flow.throughput": "Trwybwn (μ)",
  "p.plans.pid.flow.typical_median_item":
    "Nodweddiadol. Eitem ganolrifol: {percent}.",
  "p.plans.pid.flow.unassigned": "heb ei neilltuo",
  "p.plans.pid.flow.unusually_high_this_usually_means":
    "Anarferol o uchel — fel arfer mae hyn yn golygu nad yw'r bwrdd yn cael ei gadw'n gyfredol yn hytrach na bod y ciw wedi diflannu.",
  "p.plans.pid.flow.utilization": "Defnydd (ρ)",
  "p.plans.pid.flow.vs_expectation": "o'i gymharu â'r disgwyliad",
  "p.plans.pid.flow.window": "Ffenestr",
  "p.plans.pid.flow.work_in_progress": "Gwaith ar y gweill",
  "p.plans.pid.flow.work_in_progress_2": "Gwaith ar y gweill (κ)",
  "p.plans.pid.governance.actual": "Gwirioneddol",
  "p.plans.pid.governance.approved": "cymeradwywyd",
  "p.plans.pid.governance.approved_with_conditions":
    "cymeradwywyd gydag amodau",
  "p.plans.pid.governance.benefit": "Budd",
  "p.plans.pid.governance.benefit_category": "Categori budd",
  "p.plans.pid.governance.category": "Categori",
  "p.plans.pid.governance.choose_objective": "dewis amcan…",
  "p.plans.pid.governance.commit": "Ymrwymo",
  "p.plans.pid.governance.commit_anyway": "Ymrwymo beth bynnag",
  "p.plans.pid.governance.committing_this_puts_them_over":
    "Mae ymrwymo i hyn yn eu rhoi dros eu capasiti.",
  "p.plans.pid.governance.compliance": "cydymffurfiaeth",
  "p.plans.pid.governance.cost_saving": "arbed costau",
  "p.plans.pid.governance.currency": "Arian cyfred",
  "p.plans.pid.governance.decision": "Penderfyniad",
  "p.plans.pid.governance.governance_ppm": "Llywodraethu — PPM",
  "p.plans.pid.governance.hold": "dal",
  "p.plans.pid.governance.line": "Llinell",
  "p.plans.pid.governance.materialized": "wedi digwydd: {materialized}",
  "p.plans.pid.governance.max_exposure": "amlygiad mwyaf: {max_exposure}",
  "p.plans.pid.governance.new_benefit": "Budd newydd",
  "p.plans.pid.governance.new_budget_line": "Llinell gyllideb newydd",
  "p.plans.pid.governance.new_milestone": "Carreg filltir newydd",
  "p.plans.pid.governance.new_milestone_due":
    "Dyddiad dyledus y garreg filltir newydd",
  "p.plans.pid.governance.new_risk": "Risg newydd",
  "p.plans.pid.governance.next": "nesaf: {next_gate}",
  "p.plans.pid.governance.objective": "Amcan",
  "p.plans.pid.governance.open_risks": "risgiau agored: {open}",
  "p.plans.pid.governance.other": "arall",
  "p.plans.pid.governance.planned": "Cynlluniedig",
  "p.plans.pid.governance.planned_actual_variance":
    ": cynlluniedig {money} · gwirioneddol {money2} · amrywiant {money3}",
  "p.plans.pid.governance.planned_major": "Cynlluniedig (unedau mawr)",
  "p.plans.pid.governance.proposed_does_not_count_until":
    "arfaethedig (nid yw'n cyfrif nes ymrwymo)",
  "p.plans.pid.governance.quality": "ansawdd",
  "p.plans.pid.governance.range_for_cost_risk": "Amrediad ar gyfer risg cost",
  "p.plans.pid.governance.realized": "Gwireddwyd",
  "p.plans.pid.governance.record_actual": "Cofnodi gwirioneddol",
  "p.plans.pid.governance.rejected": "gwrthodwyd",
  "p.plans.pid.governance.revenue": "refeniw",
  "p.plans.pid.governance.review": "Adolygu",
  "p.plans.pid.governance.risk": "Risg",
  "p.plans.pid.governance.risk_reduction": "lleihau risg",
  "p.plans.pid.governance.roi": "· ROI {toFixed}%",
  "p.plans.pid.governance.stage": "cam: {v}",
  "p.plans.pid.governance.status": "Statws",
  "p.plans.pid.governance.target": "Targed",
  "p.plans.pid.governance.target_major": "Targed (unedau mawr)",
  "p.plans.pid.governance.target_realized_spend":
    ": targed {money} · gwireddwyd {money2} · gwariant {money3}",
  "p.plans.pid.governance.weight": "pwysau",
  "p.plans.pid.governance.worker_uuid": "worker:<uuid>",
  "p.plans.pid.governance.alloc_person":
    "Person i'w ddyrannu (cyfeirnod worker:…)",
  "p.plans.pid.governance.add_spent":
    "Swm i'w ychwanegu at y gwariant ar {name}",
  "p.plans.pid.governance.add_spent_button":
    "Ychwanegu at y gwariant ar {name}",
  "p.plans.pid.governance.add_realized":
    "Swm i'w ychwanegu at yr hyn y mae {name} wedi'i wireddu",
  "p.plan_form.identifier_scheme": "Dynodydd {n}: system",
  "p.plan_form.identifier_value": "Dynodydd {n}: gwerth",
  "p.plan_form.remove_identifier": "Tynnu dynodydd {n}",
  "p.plans.pid.handover.already_held_row":
    "i'w thynnu, nid ei symud: mae gan y person newydd y rôl hon ar y dasg eisoes",
  "p.plans.pid.handover.already_held_done":
    "Tynnwyd y rolau a oedd gan y person newydd eisoes ar yr un dasg.",
  "p.plans.pid.handover.discard": "Taflu",
  "p.plans.pid.handover.from": "O",
  "p.plans.pid.handover.hand_over": "Trosglwyddo",
  "p.plans.pid.handover.handover": "Trosglwyddiad",
  "p.plans.pid.handover.handover_ppm": "Trosglwyddiad — PPM",
  "p.plans.pid.handover.kind": "Math",
  "p.plans.pid.handover.onboarding_and_offboarding": "Ymsefydlu a gadael",
  "p.plans.pid.handover.person": "person:…",
  "p.plans.pid.handover.person_empty_releases_the_work":
    "person:… (mae gwag yn rhyddhau'r gwaith)",
  "p.plans.pid.handover.plan": "← Cynllun",
  "p.plans.pid.handover.preview": "Rhagolwg",
  "p.plans.pid.handover.reason_recorded_with_each_item":
    "Rheswm (wedi'i gofnodi gyda phob eitem)",
  "p.plans.pid.handover.release": "Rhyddhau",
  "p.plans.pid.handover.the_new_person_s_capacity":
    "Ni wirir capasiti'r person newydd yma.",
  "p.plans.pid.handover.to": "I",
  "p.plans.pid.handover.what": "Beth",
  "p.plans.pid.handover.what_holds_that_is_still":
    "Yr hyn y mae {from_person} yn ei ddal sy'n dal yn fyw",
  "p.plans.pid.handover.who_is_handing_over": "Pwy sy'n trosglwyddo?",
  "p.plans.pid.import.bring_tasks_in_from_jira":
    "Dewch â thasgau i mewn o Jira, Asana neu Microsoft Project. Rydych yn gweld beth fyddai'n digwydd yn gyntaf; ni ysgrifennir dim nes i chi gadarnhau.",
  "p.plans.pid.import.choose_another_file": "Dewis ffeil arall",
  "p.plans.pid.import.file": "Ffeil",
  "p.plans.pid.import.import": "Mewnforio",
  "p.plans.pid.import.import_ppm": "Mewnforio — PPM",
  "p.plans.pid.import.imported": "Mewnforiwyd",
  "p.plans.pid.import.plan": "← Cynllun",
  "p.plans.pid.import.preview": "Rhagolwg",
  "p.plans.pid.import.tracker": "Tracwr",
  "p.plans.pid.import.where_from": "O ble",
  "p.plans.pid.joint_risk.a_late_project_usually_costs":
    "Mae prosiect hwyr fel arfer yn costio mwy hefyd, felly mae hyn yn rhedeg cost ac amserlen gyda'i gilydd.",
  "p.plans.pid.joint_risk.assumptions": "Tybiaethau",
  "p.plans.pid.joint_risk.band_when_there_is_no":
    "Band pan nad oes amcangyfrif (± %)",
  "p.plans.pid.joint_risk.both_at_once": "Y ddau ar unwaith",
  "p.plans.pid.joint_risk.budget": "cyllideb",
  "p.plans.pid.joint_risk.budget_2": "Cyllideb",
  "p.plans.pid.joint_risk.budget_lines_in_are_not":
    "Nid yw llinellau cyllideb yn {join} yn rhan o'r rhediad hwn; ni chaiff arian cyfred byth ei adio.",
  "p.plans.pid.joint_risk.business_days_late":
    "{days} diwrnod gwaith yn hwyr, {money}",
  "p.plans.pid.joint_risk.business_days_late_2": "diwrnodau gwaith yn hwyr →",
  "p.plans.pid.joint_risk.cost": "Cost",
  "p.plans.pid.joint_risk.cost_2": "Cost — {title}: {costSkippedText}",
  "p.plans.pid.joint_risk.cost_and_schedule_risk_ppm":
    "Risg cost ac amserlen — PPM",
  "p.plans.pid.joint_risk.cost_and_schedule_together":
    "Cost ac amserlen gyda'i gilydd",
  "p.plans.pid.joint_risk.cost_lines": "Llinellau cost",
  "p.plans.pid.joint_risk.cost_of_each_business_day":
    "Cost pob diwrnod gwaith yn hwyr (unedau mawr)",
  "p.plans.pid.joint_risk.cost_risk": "Risg cost",
  "p.plans.pid.joint_risk.critical_path_finish_the_plan":
    "Diwedd y llwybr critigol (dyddiad y cynllun ei hun)",
  "p.plans.pid.joint_risk.currency_if_the_plan_has":
    "Arian cyfred (os oes sawl un yn y cynllun)",
  "p.plans.pid.joint_risk.distribution": "Dosbarthiad",
  "p.plans.pid.joint_risk.each_dot_is_one_simulation":
    "Mae pob dot yn un efelychiad (sampl wedi'i theneuo). I'r dde o'r llinell ar amser mae'n hwyr; uwchlaw'r llinell gyllideb mae dros y gyllideb. Mae'r tabl uchod yn dangos y cyfrifon llawn.",
  "p.plans.pid.joint_risk.estimate": "Amcangyfrif",
  "p.plans.pid.joint_risk.finish": "Gorffen",
  "p.plans.pid.joint_risk.finish_date_at_each_percentile":
    "Dyddiad gorffen ar bob canraneg",
  "p.plans.pid.joint_risk.how_the_simulated_outcomes_fall":
    "Sut mae'r canlyniadau efelychiedig yn disgyn o gwmpas y gyllideb a diwedd y llwybr critigol",
  "p.plans.pid.joint_risk.independence": "Annibyniaeth.",
  "p.plans.pid.joint_risk.iterations": "Ailadroddiadau",
  "p.plans.pid.joint_risk.line": "Llinell",
  "p.plans.pid.joint_risk.low_planned_high": "Isel / cynlluniedig / uchel",
  "p.plans.pid.joint_risk.mean_delay_cost_included":
    "Cymedr (gan gynnwys cost oedi)",
  "p.plans.pid.joint_risk.no_register_risk_was_used":
    "Ni ddefnyddiwyd unrhyw risg cofrestr yn y rhediad hwn.",
  "p.plans.pid.joint_risk.not_enough_data": "dim digon o ddata",
  "p.plans.pid.joint_risk.of_which_delay_cost_on":
    "Ac o hynny cost oedi, ar gyfartaledd",
  "p.plans.pid.joint_risk.on_time": "ar amser",
  "p.plans.pid.joint_risk.outcome": "Canlyniad",
  "p.plans.pid.joint_risk.per_line_estimate_in":
    "Amcangyfrif fesul llinell yn {currency}",
  "p.plans.pid.joint_risk.pert": "PERT",
  "p.plans.pid.joint_risk.plan": "← Cynllun",
  "p.plans.pid.joint_risk.risks": "Risgiau",
  "p.plans.pid.joint_risk.run": "Rhedeg",
  "p.plans.pid.joint_risk.running": "Yn rhedeg…",
  "p.plans.pid.joint_risk.scatter_of_simulated_total_cost":
    "Gwasgariad cyfanswm cost efelychiedig yn erbyn diwrnodau gwaith yn hwyr, gyda'r gyllideb a'r llinell ar amser",
  "p.plans.pid.joint_risk.schedule": "Amserlen — {title}: {skippedReasonText}",
  "p.plans.pid.joint_risk.schedule_risk": "Risg amserlen",
  "p.plans.pid.joint_risk.seed": "Hedyn",
  "p.plans.pid.joint_risk.seed_the_same_seed_gives":
    "Hedyn {seed}: mae'r un hedyn yn rhoi'r un canlyniad.",
  "p.plans.pid.joint_risk.share": "Rhannu",
  "p.plans.pid.joint_risk.simulations": "Efelychiadau",
  "p.plans.pid.joint_risk.total_cost_delay_cost_included":
    "Cyfanswm y gost, gan gynnwys cost oedi",
  "p.plans.pid.joint_risk.triangular": "Trionglog",
  "p.plans.pid.leveling.allow_critical_tasks_to_move":
    "Caniatáu i dasgau critigol symud (gall hyn ohirio'r diwedd)",
  "p.plans.pid.leveling.apply": "Gweithredu",
  "p.plans.pid.leveling.apply_the_ticked_moves":
    "Gweithredu'r symudiadau a diciwyd",
  "p.plans.pid.leveling.balance_workloads_resource_leveling":
    "Cydbwyso llwythi gwaith (lefelu adnoddau)",
  "p.plans.pid.leveling.could_not_be_fixed": "Methu ei drwsio",
  "p.plans.pid.leveling.critical": "critigol",
  "p.plans.pid.leveling.each_start_date_the_proposal":
    "Pob dyddiad dechrau y byddai'r cynnig yn ei newid",
  "p.plans.pid.leveling.finish": "Gorffen",
  "p.plans.pid.leveling.float": "Llac",
  "p.plans.pid.leveling.i_have_read_the_proposal":
    "Rwyf wedi darllen y cynnig ac eisiau newid y dyddiadau dechrau hyn",
  "p.plans.pid.leveling.later_by": "Yn ddiweddarach o",
  "p.plans.pid.leveling.load_per_task_of_a":
    "Llwyth fesul tasg (% o ddiwrnod person)",
  "p.plans.pid.leveling.loading": "Yn llwytho…",
  "p.plans.pid.leveling.no_start_date_would_change":
    "Ni fyddai unrhyw ddyddiad dechrau yn newid.",
  "p.plans.pid.leveling.nobody_is_over_allocated_so":
    "Does neb wedi'i or-neilltuo, felly nid oes dim i'w lefelu.",
  "p.plans.pid.leveling.capacity_undeclared_h": "Dim capasiti wedi'i ddatgan",
  "p.plans.pid.leveling.capacity_undeclared_p":
    "Mae gan y bobl hyn waith ar ddiwrnodau heb argaeledd wedi'i ddatgan; ar y diwrnodau hynny nid ydynt dros y capasiti nac o fewn iddo:",
  "p.plans.pid.leveling.over_allocated_now": "Wedi'u gor-neilltuo nawr",
  "p.plans.pid.leveling.person": "Person",
  "p.plans.pid.leveling.plan": "← Cynllun",
  "p.plans.pid.leveling.propose_again": "Cynnig eto",
  "p.plans.pid.leveling.proposed_start_dates": "Dyddiadau dechrau arfaethedig",
  "p.plans.pid.leveling.refused": "Gwrthodwyd: {note}",
  "p.plans.pid.leveling.resource_leveling_ppm": "Lefelu adnoddau — PPM",
  "p.plans.pid.leveling.start": "Dechrau",
  "p.plans.pid.leveling.start_finish_business_days":
    "{pid}: dechrau {v}{start_days}, gorffen {v2}{finish_days} diwrnod gwaith",
  "p.plans.pid.leveling.suggests_moving_tasks_so_that":
    "Yn awgrymu symud tasgau fel nad oes neb wedi'i archebu am fwy nag y gall ei wneud. Ni newidir dim nes i chi gadarnhau.",
  "p.plans.pid.leveling.task": "Tasg",
  "p.plans.pid.leveling.the_search_stopped_at_its":
    "stopiodd y chwiliad yn ei derfyn",
  "p.plans.pid.leveling.this_is_advice_nothing_changes":
    "Cyngor yw hwn. Ni newidir dim nes i chi ddewis symudiadau isod a'u gweithredu.",
  "p.plans.pid.leveling.why_kept_with_each_audit":
    "Pam (wedi'i gadw gyda phob cofnod archwilio)",
  "p.plans.pid.leveling.working_calendar": "Calendr gwaith",
  "p.plans.pid.more_tools": "Rhagor o offer",
  "p.plans.pid.onboarding.access": "Mynediad",
  "p.plans.pid.onboarding.access_record": "Cofnod mynediad",
  "p.plans.pid.onboarding.action": "Gweithred",
  "p.plans.pid.onboarding.cancel_checklist": "Canslo'r rhestr wirio",
  "p.plans.pid.onboarding.checklists": "Rhestrau gwirio",
  "p.plans.pid.onboarding.complete_checklist": "Cwblhau'r rhestr wirio",
  "p.plans.pid.onboarding.done": "Wedi'i wneud",
  "p.plans.pid.onboarding.effective":
    "{status}{v} · yn effeithiol {effective_date} · {progressText}",
  "p.plans.pid.onboarding.from":
    "{status} · o {effective_date} · {progressText}",
  "p.plans.pid.onboarding.granted": "Rhoddwyd",
  "p.plans.pid.onboarding.hand_over_someone_s_work":
    "Trosglwyddo gwaith rhywun",
  "p.plans.pid.onboarding.no_access_is_outstanding":
    "● Nid oes mynediad heb ei ddatrys.",
  "p.plans.pid.onboarding.none_yet": "Dim eto.",
  "p.plans.pid.onboarding.onboarding_and_offboarding": "Ymsefydlu a gadael",
  "p.plans.pid.onboarding.onboarding_and_offboarding_ppm":
    "Ymsefydlu a gadael — PPM",
  "p.plans.pid.onboarding.person": "person:…",
  "p.plans.pid.onboarding.person_2": "Person",
  "p.plans.pid.onboarding.plan": "← Cynllun",
  "p.plans.pid.onboarding.ready_to_close": "Yn barod i gau?",
  "p.plans.pid.onboarding.reason": "Rheswm",
  "p.plans.pid.onboarding.reason_for_cancelling": "Rheswm dros ganslo",
  "p.plans.pid.onboarding.record": "Cofnodi",
  "p.plans.pid.onboarding.record_access": "Cofnodi mynediad",
  "p.plans.pid.onboarding.reopen": "Ailagor",
  "p.plans.pid.onboarding.repo_write": "ysgrifennu i'r storfa",
  "p.plans.pid.onboarding.revoked": "Diddymwyd",
  "p.plans.pid.onboarding.save": "Cadw",
  "p.plans.pid.onboarding.since": "▲ {person_ref}: {access} (ers {granted_on})",
  "p.plans.pid.onboarding.skip": "Hepgor",
  "p.plans.pid.onboarding.start": "Dechrau",
  "p.plans.pid.onboarding.start_a_checklist": "Dechrau rhestr wirio",
  "p.plans.pid.onboarding.takes_effect": "Yn dod i rym",
  "p.plans.pid.onboarding.what": "Beth",
  "p.plans.pid.onboarding.who_holds_what_access_is":
    "Mae pwy sy'n dal pa fynediad yn ymwneud â phobl, felly mae angen y caniatâd i reoli pobl.",
  "p.plans.pid.onboarding.why_skip": "Pam hepgor?",
  "p.plans.pid.raci.add_a_person_person_or":
    "Ychwanegu person (person:… neu worker:…)",
  "p.plans.pid.raci.add_a_person_to_start":
    "Ychwanegwch berson i ddechrau neilltuo llythrennau.",
  "p.plans.pid.raci.add_column": "Ychwanegu colofn",
  "p.plans.pid.raci.export_to_a_spreadsheet": "Allforio i daenlen",
  "p.plans.pid.raci.for_each_task_who_does":
    "Ar gyfer pob tasg: pwy sy'n ei gwneud, pwy sy'n ei chymeradwyo, pwy a ofynnir ac i bwy yr hysbysir.",
  "p.plans.pid.raci.have_nobody_accountable":
    "Nid oes neb atebol ar gyfer {missing_accountable}.",
  "p.plans.pid.raci.have_nobody_responsible":
    "Nid oes neb cyfrifol ar gyfer {missing_responsible}.",
  "p.plans.pid.raci.how_many_tasks_each_person":
    "Faint o dasgau y mae pob person yn dal pob llythyren arnynt",
  "p.plans.pid.raci.legend": "Allwedd",
  "p.plans.pid.raci.load_by_person": "Llwyth fesul person",
  "p.plans.pid.raci.loading": "Yn llwytho…",
  "p.plans.pid.raci.of_tasks_are_complete_one":
    "Mae {complete} o {tasks} tasg wedi'u cwblhau (un atebol, o leiaf un cyfrifol).",
  "p.plans.pid.raci.person": "Person",
  "p.plans.pid.raci.plan": "← Cynllun",
  "p.plans.pid.raci.raci_ppm": "RACI — PPM",
  "p.plans.pid.raci.this_plan_has_no_tasks":
    "Nid oes tasgau gan y cynllun hwn eto.",
  "p.plans.pid.raci.who_does_what_raci_matrix":
    "Pwy sy'n gwneud beth (matrics RACI)",
  "p.plans.pid.schedule.dependency_violated_successor_starts":
    "Torrwyd y ddibyniaeth: mae'r olynydd yn dechrau ar {actual_start} ond ni all ddechrau cyn {earliest_start}.",
  "p.plans.pid.schedule.schedule_ppm": "Amserlen — PPM",
  "p.plans.pid.schedule_health.as_of": "Ar {as_of} ·",
  "p.plans.pid.schedule_health.baseline_version":
    "fersiwn llinell sylfaen {version}",
  "p.plans.pid.schedule_health.check": "Gwirio",
  "p.plans.pid.schedule_health.checks_the_schedule_for_common":
    "Yn gwirio'r amserlen am broblemau cyffredin, megis tasgau heb unrhyw ddolenni neu heb amcangyfrif.",
  "p.plans.pid.schedule_health.critical_path": "Llwybr critigol",
  "p.plans.pid.schedule_health.held_to": "Yn cael ei ddal at",
  "p.plans.pid.schedule_health.loading": "Yn llwytho…",
  "p.plans.pid.schedule_health.no_baseline_taken":
    "dim llinell sylfaen wedi'i chymryd",
  "p.plans.pid.schedule_health.plan": "← Cynllun",
  "p.plans.pid.schedule_health.re_run": "Ail-redeg",
  "p.plans.pid.schedule_health.result": "Canlyniad",
  "p.plans.pid.schedule_health.schedule_health": "Iechyd yr amserlen",
  "p.plans.pid.schedule_health.schedule_health_ppm": "Iechyd yr amserlen — PPM",
  "p.plans.pid.schedule_health.see_the_note": "Gweld y nodyn",
  "p.plans.pid.schedule_health.status_date": "Dyddiad y statws",
  "p.plans.pid.schedule_health.the_fourteen_schedule_health_checks":
    "Y pedwar gwiriad ar ddeg ar iechyd yr amserlen",
  "p.plans.pid.schedule_health.to_fix": "I'w drwsio",
  "p.plans.pid.schedule_health.what_was_found": "Beth a ganfuwyd",
  "p.plans.pid.schedule_risk.assumptions": "Tybiaethau",
  "p.plans.pid.schedule_risk.band_for_tasks_with_no":
    "Band ar gyfer tasgau heb amcangyfrif (± %)",
  "p.plans.pid.schedule_risk.critical_in": "Critigol yn",
  "p.plans.pid.schedule_risk.critical_path": "Llwybr critigol",
  "p.plans.pid.schedule_risk.critical_path_finish_the_plan":
    "Diwedd y llwybr critigol (dyddiad y cynllun ei hun)",
  "p.plans.pid.schedule_risk.distribution": "Dosbarthiad",
  "p.plans.pid.schedule_risk.each_bar_is_a_finish":
    "Mae pob bar yn ddyddiad gorffen; mae talach yn golygu bod mwy o'r efelychiadau wedi gorffen yno. Llinellau solet yw P50, P80 a P90 (wedi'u labelu); y llinell doredig yw dyddiad y cynllun ei hun.",
  "p.plans.pid.schedule_risk.earliest_latest":
    "{join}. Cynharaf {earliest}, diweddaraf {latest}.",
  "p.plans.pid.schedule_risk.estimate": "Amcangyfrif",
  "p.plans.pid.schedule_risk.finish": "Gorffen",
  "p.plans.pid.schedule_risk.finish_date": "Dyddiad gorffen",
  "p.plans.pid.schedule_risk.finish_date_at_each_percentile":
    "Dyddiad gorffen ar bob canraneg",
  "p.plans.pid.schedule_risk.histogram_of_simulated_finish_dates":
    "Histogram o ddyddiadau gorffen efelychiedig, gyda P50, P80 a P90 wedi'u marcio",
  "p.plans.pid.schedule_risk.independence": "Annibyniaeth.",
  "p.plans.pid.schedule_risk.iterations": "Ailadroddiadau",
  "p.plans.pid.schedule_risk.left_out": "Wedi'u gadael allan:",
  "p.plans.pid.schedule_risk.many_what_if_runs_of":
    "Mae llawer o redeg-os yr amserlen yn dangos amrediad y dyddiadau gorffen a pha mor debygol yw pob un.",
  "p.plans.pid.schedule_risk.no_register_risk_was_used":
    "Ni ddefnyddiwyd unrhyw risg cofrestr fel digwyddiad amserlen.",
  "p.plans.pid.schedule_risk.not_enough_data": "dim digon o ddata",
  "p.plans.pid.schedule_risk.not_simulated_because_the_schedule":
    "Heb eu hefelychu, oherwydd na all yr amserlen eu gosod: {join}.",
  "p.plans.pid.schedule_risk.of": "{date}: {count} o {iterations}",
  "p.plans.pid.schedule_risk.of_runs": "{criticalityText} o'r rhediadau",
  "p.plans.pid.schedule_risk.optimistic_likely_pessimistic_busine":
    "Optimistaidd / tebygol / pesimistaidd (diwrnodau gwaith)",
  "p.plans.pid.schedule_risk.outcome": "Canlyniad",
  "p.plans.pid.schedule_risk.per_task_estimate_criticality_and":
    "Amcangyfrif fesul tasg, critigedd a sensitifrwydd",
  "p.plans.pid.schedule_risk.plan": "← Cynllun",
  "p.plans.pid.schedule_risk.plan_2": "cynllun",
  "p.plans.pid.schedule_risk.risks_used": "Risgiau a ddefnyddiwyd",
  "p.plans.pid.schedule_risk.run": "Rhedeg",
  "p.plans.pid.schedule_risk.run_on_against_the_plan":
    "Rhedwyd ar {ranOn} yn erbyn y cynllun fel y mae · hedyn {seed} · {iterations} ailadroddiad · {distributionText} · calendr {calendar}",
  "p.plans.pid.schedule_risk.running": "Yn rhedeg…",
  "p.plans.pid.schedule_risk.schedule_risk": "Risg amserlen",
  "p.plans.pid.schedule_risk.schedule_risk_ppm": "Risg amserlen — PPM",
  "p.plans.pid.schedule_risk.seed": "Hedyn",
  "p.plans.pid.schedule_risk.seed_the_same_seed_gives":
    "Hedyn {seed}: mae'r un hedyn yn rhoi'r un canlyniad. Hyd at {max_iterations} ailadroddiad.",
  "p.plans.pid.schedule_risk.sensitivity": "Sensitifrwydd",
  "p.plans.pid.schedule_risk.share": "Rhannu",
  "p.plans.pid.schedule_risk.simulations": "Efelychiadau",
  "p.plans.pid.schedule_risk.task": "Tasg",
  "p.plans.pid.schedule_risk.the_same_figures_as_a": "Yr un ffigurau fel tabl",
  "p.plans.pid.schedule_risk.triangular": "Trionglog",
  "p.plans.pid.schedule_risk.weighted_towards_the_likely_value":
    "Wedi'i bwysoli tuag at y gwerth tebygol (PERT)",
  "p.plans.pid.schedule_risk.what_drives_it": "Beth sy'n ei yrru",
  "p.plans.pid.schedule_risk.when_it_finishes": "Pryd mae'n gorffen",
  "p.plans.pid.wbs.code": "Cod",
  "p.plans.pid.wbs.level": "Lefel",
  "p.plans.pid.wbs.no_tasks_yet": "Dim tasgau eto.",
  "p.plans.pid.wbs.plan": "← Cynllun",
  "p.plans.pid.wbs.sub_tasks": "Is-dasgau",
  "p.plans.pid.wbs.task": "Tasg",
  "p.plans.pid.wbs.tasks_is_too_many_to":
    "Mae {length} tasg yn ormod i'w nythu'n ddefnyddiol; mae'r tabl yn eu dangos i gyd.",
  "p.plans.pid.wbs.the_plan_s_tasks_each":
    "Tasgau'r cynllun, pob un wedi'i rannu'n is-dasgau. Mae'r cod ar bob llinell i'w ddarllen: mae'n newid pan ychwanegir neu symudir gwaith.",
  "p.plans.pid.wbs.work_breakdown": "Dadansoddiad gwaith",
  "p.plans.pid.wbs.work_breakdown_as_a_table": "Dadansoddiad gwaith fel tabl",
  "p.plans.pid.wbs.work_breakdown_ppm": "Dadansoddiad gwaith — PPM",
  "p.plans.pid.wbs.work_breakdown_tree": "Coeden ddadansoddi gwaith",
  "p.plans.pid.what_if.after": "Ar ôl",
  "p.plans.pid.what_if.before": "Cyn",
  "p.plans.pid.what_if.business_days": "Diwrnodau gwaith",
  "p.plans.pid.what_if.choose": "Dewiswch…",
  "p.plans.pid.what_if.commit_these_changes": "Ymrwymo'r newidiadau hyn",
  "p.plans.pid.what_if.constraint": "Cyfyngiad",
  "p.plans.pid.what_if.critical": "■ critigol",
  "p.plans.pid.what_if.critical_path": "Llwybr critigol",
  "p.plans.pid.what_if.date": "Dyddiad",
  "p.plans.pid.what_if.discard": "Taflu",
  "p.plans.pid.what_if.edit": "Golygu",
  "p.plans.pid.what_if.finish_to_finish": "Gorffen i orffen",
  "p.plans.pid.what_if.finish_to_start": "Gorffen i ddechrau",
  "p.plans.pid.what_if.float": "Llac",
  "p.plans.pid.what_if.follows": "Mae {name} yn dilyn {name2} ({toUpperCase})",
  "p.plans.pid.what_if.joins_the_critical_path":
    "Yn ymuno â'r llwybr critigol: {join}.",
  "p.plans.pid.what_if.lag_business_days": "Oediad (diwrnodau gwaith)",
  "p.plans.pid.what_if.leaves_it": "Yn ei adael: {join}.",
  "p.plans.pid.what_if.link": "Dolen",
  "p.plans.pid.what_if.new_start": "Dechrau newydd",
  "p.plans.pid.what_if.no_task_s_dates_or":
    "Nid yw dyddiadau na llac unrhyw dasg yn newid.",
  "p.plans.pid.what_if.none_clear_it": "Dim (ei glirio)",
  "p.plans.pid.what_if.none_yet": "Dim eto.",
  "p.plans.pid.what_if.now_takes_of_the_day":
    "Mae “{name}” bellach yn cymryd {units_percent}% o'r diwrnod am {hoursText} o waith (wedi'i gyfrifo o'i rheol amserlennu).",
  "p.plans.pid.what_if.plan": "← Cynllun",
  "p.plans.pid.what_if.planned_labour_cost":
    "Cost llafur cynlluniedig: {deltaText} ({deltaText2} → {deltaText3}).",
  "p.plans.pid.what_if.predecessor": "Rhagflaenydd",
  "p.plans.pid.what_if.preview": "Rhagolwg",
  "p.plans.pid.what_if.reason": "Rheswm",
  "p.plans.pid.what_if.reason_recorded_with_each_change":
    "Rheswm (wedi'i gofnodi gyda phob newid)",
  "p.plans.pid.what_if.remove": "Tynnu",
  "p.plans.pid.what_if.stage_an_edit": "Llwyfannu golygiad",
  "p.plans.pid.what_if.stage_edit": "Llwyfannu golygiad",
  "p.plans.pid.what_if.staged_edits": "Golygiadau wedi'u llwyfannu",
  "p.plans.pid.what_if.start_to_finish": "Dechrau i orffen",
  "p.plans.pid.what_if.start_to_start": "Dechrau i ddechrau",
  "p.plans.pid.what_if.successor": "Olynydd",
  "p.plans.pid.what_if.task": "Tasg",
  "p.plans.pid.what_if.tasks_whose_dates_float_or":
    "Tasgau y mae eu dyddiadau, llac neu statws critigol yn newid",
  "p.plans.pid.what_if.try_changes_on_a_copy":
    "Rhowch gynnig ar newidiadau ar gopi. Ni chaiff dim ei gadw nes i chi ymrwymo.",
  "p.plans.pid.what_if.type": "Math",
  "p.plans.pid.what_if.what_if": "Rhedeg-os",
  "p.plans.pid.what_if.what_if_ppm": "Rhedeg-os — PPM",
  "p.plans.pid.work.business_days_of_a_day":
    "{duration_days} diwrnod gwaith · {units_percent}% o ddiwrnod · {hoursText} o waith · {v}",
  "p.plans.pid.work.change": "Newid",
  "p.plans.pid.work.costs": "Costau",
  "p.plans.pid.work.day": "Diwrnod",
  "p.plans.pid.work.duration_business_days": "Hyd (diwrnodau gwaith)",
  "p.plans.pid.work.edit_assignment": "Golygu'r neilltuo",
  "p.plans.pid.work.falls_outside_this_window":
    "Mae {hoursText} y tu allan i'r ffenestr hon.",
  "p.plans.pid.work.hours_per_each_row_adds":
    "Oriau fesul {grain}; mae pob rhes yn adio i waith y dasg, y rhes olaf i waith y cynllun.",
  "p.plans.pid.work.how_long_each_task_takes":
    "Pa mor hir y mae pob tasg yn ei gymryd, faint o ddiwrnod person y mae'n ei ddefnyddio, a faint o waith y mae hynny'n ei adio i fyny.",
  "p.plans.pid.work.month": "Mis",
  "p.plans.pid.work.no_assignment_yet_give_a":
    "Dim neilltuo eto. Rhowch hyd ac unedau a chyfrifir y gwaith.",
  "p.plans.pid.work.no_task_carries_work_yet":
    "Nid oes unrhyw dasg yn cario gwaith eto, felly nid oes dim i'w ledaenu.",
  "p.plans.pid.work.not_placed": "(heb ei osod)",
  "p.plans.pid.work.percentages": "Canrannau",
  "p.plans.pid.work.period": "Cyfnod",
  "p.plans.pid.work.plan": "← Cynllun",
  "p.plans.pid.work.plan_2": "Cynllun",
  "p.plans.pid.work.rule": "Rheol",
  "p.plans.pid.work.save_assignment": "Cadw'r neilltuo",
  "p.plans.pid.work.save_contour": "Cadw'r cyfuchlin",
  "p.plans.pid.work.so_its_work_is_not":
    "▲ {title} ({hoursText}) {reason}, felly nid yw ei waith yn y bwcedi.",
  "p.plans.pid.work.spread": "Lledaeniad",
  "p.plans.pid.work.task": "Tasg",
  "p.plans.pid.work.tasks": "Tasgau",
  "p.plans.pid.work.this_plan_has_no_scheduled":
    "Nid oes tasgau wedi'u hamserlennu gan y cynllun hwn eto.",
  "p.plans.pid.work.total": "Cyfanswm",
  "p.plans.pid.work.units": "Unedau (%)",
  "p.plans.pid.work.units_of_the_day": "Unedau (% o'r diwrnod)",
  "p.plans.pid.work.week": "Wythnos",
  "p.plans.pid.work.work_and_assignments": "Gwaith a neilltuo",
  "p.plans.pid.work.work_and_assignments_ppm": "Gwaith a neilltuo — PPM",
  "p.plans.pid.work.work_hours": "Gwaith (oriau)",
  "p.plans.pid.work.work_over_time": "Gwaith dros amser",
  "p.prioritization.all": "pob un",
  "p.prioritization.apply": "Gweithredu",
  "p.prioritization.band": "band",
  "p.prioritization.band_2": "Band",
  "p.prioritization.component": "Cydran",
  "p.prioritization.coverage": "cwmpas",
  "p.prioritization.coverage_2": "Cwmpas",
  "p.prioritization.explain": "Egluro",
  "p.prioritization.hide": "Cuddio",
  "p.prioritization.high": "uchel",
  "p.prioritization.loading_the_breakdown": "Yn llwytho'r dadansoddiad…",
  "p.prioritization.low": "isel",
  "p.prioritization.medium": "canolig",
  "p.prioritization.missing_evidence": "Tystiolaeth ar goll",
  "p.prioritization.no_evidence_for_any_component":
    "Dim tystiolaeth ar gyfer unrhyw gydran — mae'r cynllun hwn heb ei sgorio.",
  "p.prioritization.no_plans_match_that_filter":
    "Nid oes unrhyw gynlluniau'n cyfateb i'r hidlydd hwnnw.",
  "p.prioritization.none": "dim",
  "p.prioritization.of_plans_one": "{length} o {scored_of} cynllun",
  "p.prioritization.of_plans_two": "{length} o {scored_of} gynllun",
  "p.prioritization.of_plans_few": "{length} o {scored_of} chynllun",
  "p.prioritization.of_plans_many": "{length} o {scored_of} chynllun",
  "p.prioritization.of_plans_other": "{length} o {scored_of} cynllun",
  "p.prioritization.plan": "Cynllun",
  "p.prioritization.points": "Pwyntiau",
  "p.prioritization.prioritization": "Blaenoriaethu",
  "p.prioritization.prioritization_ppm": "Blaenoriaethu — PPM",
  "p.prioritization.score": "Sgôr",
  "p.prioritization.shows_how_much_of_the":
    "yn dangos faint o'r sgôr a gefnogwyd gan ddata mewn gwirionedd.",
  "p.prioritization.smart_score_over_roi_strategic":
    "Sgôr Clyfar dros ROI, aliniad strategol, adolygiad arbenigol, risg, galw, blaenoriaeth MoSCoW, a momentwm. Caiff cydrannau heb dystiolaeth eu gollwng ac ailnormaleiddir y gweddill —",
  "p.prioritization.unscored": "heb ei sgorio",
  "p.prioritization.value": "Gwerth",
  "p.prioritization.weight": "Pwysau",
  "p.proposals.actions": "Gweithredoedd",
  "p.proposals.currency": "Arian cyfred",
  "p.proposals.live": "byw:",
  "p.proposals.promote": "dyrchafu",
  "p.proposals.proposal": "cynnig:",
  "p.proposals.proposals_ppm": "Cynigion — PPM",
  "p.proposals.requested": "Y gofynnwyd amdano",
  "p.proposals.status": "Statws",
  "p.proposals.status_filter": "Hidlydd statws",
  "p.proposals.target": "Targed",
  "p.proposals.target_collection": "Casgliad targed",
  "p.proposals.title": "Teitl",
  "p.regulator.actual": "Gwirioneddol",
  "p.regulator.benefits": "Buddion:",
  "p.regulator.currency": "Arian cyfred",
  "p.regulator.gate_decisions": "· Penderfyniadau porth:",
  "p.regulator.members": "Aelodau:",
  "p.regulator.names_withheld_abac_mask_obligation":
    "Enwau wedi'u dal yn ôl (rhwymedigaeth masg ABAC).",
  "p.regulator.no_budget_lines": "Dim llinellau cyllideb.",
  "p.regulator.no_portfolios_recorded": "Dim portffolios wedi'u cofnodi.",
  "p.regulator.none": "dim",
  "p.regulator.planned": "Cynlluniedig",
  "p.regulator.ppm": "{t} — PPM",
  "p.regulator.stage": "cam: {v}",
  "p.regulator.target_realized": "targed {money} / gwireddwyd {money2}",
  "p.reports.collection": "Casgliad",
  "p.reports.csv": "CSV",
  "p.reports.fields_comma_separated": "meysydd (wedi'u gwahanu gan atalnodau)",
  "p.reports.name_contains": "enw'n cynnwys…",
  "p.reports.truncated":
    "Dim ond y {max} cynllun mwyaf newydd a archwiliwyd, felly gall yr adroddiad fod yn anghyflawn.",
  "p.reports.reports_ppm": "Adroddiadau — PPM",
  "p.resources.a_multi_skill_booking_counts":
    "Mae archeb aml-sgil yn cyfrif yn llawn tuag at bob un o'i sgiliau, felly mae rhesi sgiliau'n gorgyffwrdd ac nid ydynt yn adio i'r cyfanswm.",
  "p.resources.by": "Gan",
  "p.resources.demand_fte": "FTE galw",
  "p.resources.demand_supply_and_gap_by":
    "Galw, cyflenwad a bwlch fesul cyfnod ac yn ôl {group_by}",
  "p.resources.every_figure_as_a_table": "Pob ffigur fel tabl",
  "p.resources.from": "O",
  "p.resources.gap_fte": "FTE bwlch",
  "p.resources.gap_per_in_fte_supply":
    "Bwlch fesul {period}, mewn FTE (cyflenwad namyn galw)",
  "p.resources.loading": "Yn llwytho…",
  "p.resources.month": "Mis",
  "p.resources.no_demand_or_supply_in":
    "Dim galw na chyflenwad yn y ffenestr hon.",
  "p.resources.not_known": "ddim yn hysbys",
  "p.resources.of_which_unassigned": "Ac o hynny heb eu neilltuo",
  "p.resources.people": "Pobl",
  "p.resources.per": "Fesul",
  "p.resources.per_by_scope":
    "{periodLabel} · fesul {period} · yn ôl {group_by} · cwmpas: {kind}",
  "p.resources.period": "Cyfnod",
  "p.resources.proposed_fte": "FTE arfaethedig",
  "p.resources.rbs.show_tasks": "Dangos tasgau agored {role}",
  "p.resources.rbs.hide_tasks": "Cuddio tasgau agored {role}",
  "p.resources.rbs.no_open_tasks": "dim tasgau agored",
  "p.resources.rbs.tasks_in_plans_you_cannot_read":
    "Ni ddangosir {count} mewn cynlluniau na allwch eu darllen.",
  "p.resources.rbs.only_the_first_500_tasks":
    "Dim ond y 500 tasg gyntaf a ddarllenwyd, felly gall y rhestr hon fod yn anghyflawn.",
  "p.resources.rbs.could_not_load_tasks": "Methu llwytho'r tasgau: {reason}",
  "l.processes.name_problem": "Rhowch enw i'r broses o 1 i 120 nod.",
  "l.processes.steps_problem": "Mae gan broses 1 i {max} cam.",
  "l.processes.title_problem": "Cam {n}: rhowch deitl o 1 i 200 nod iddo.",
  "l.processes.person_problem":
    "Cam {n}: rhaid i'r unigolyn fod yn gyfeiriad person: neu worker:.",
  "l.processes.kind_approve": "Cymeradwyo",
  "l.processes.kind_todo": "I'w wneud",
  "l.processes.kind_notify": "Hysbysu",
  "l.processes.state_pending": "heb ei gyrraedd",
  "l.processes.state_waiting": "yn aros",
  "l.processes.state_completed": "wedi'i wneud",
  "l.processes.state_skipped": "wedi'i hepgor",
  "l.processes.state_rejected": "wedi'i wrthod",
  "l.processes.state_failed": "wedi methu",
  "l.processes.run_running": "yn rhedeg",
  "l.processes.run_completed": "wedi'i gwblhau",
  "l.processes.run_rejected": "wedi'i wrthod",
  "l.processes.run_cancelled": "wedi'i ganslo",
  "l.processes.run_failed": "wedi methu",
  "p.processes.processes": "Prosesau cymeradwyo",
  "p.processes.processes_ppm": "Prosesau cymeradwyo — PPM",
  "p.processes.intro":
    "Rhestr o gamau yw proses, a redir fesul un: gofyn i rywun gymeradwyo, rhoi tasg i rywun, neu hysbysu rhywun. Mae gwrthod yn dod â'r rhediad i ben ac yn hepgor y camau ar ei ôl. Nid yw golygu proses byth yn newid rhediad sydd eisoes ar y gweill.",
  "p.processes.definitions": "Prosesau",
  "p.processes.none_defined": "Nid oes prosesau wedi'u diffinio eto.",
  "p.processes.version": "fersiwn {v}",
  "p.processes.new_process": "Diffinio proses",
  "p.processes.name": "Enw",
  "p.processes.step_n": "Cam {n}",
  "p.processes.kind": "Beth mae'n ei wneud",
  "p.processes.person": "Unigolyn (person:… neu worker:…)",
  "p.processes.step_title": "Beth mae'n ei ddweud",
  "p.processes.add_step": "Ychwanegu cam",
  "p.processes.remove_step": "Tynnu cam {n}",
  "p.processes.create": "Diffinio'r broses",
  "p.processes.defined": "Diffiniwyd {name}.",
  "p.processes.start_heading": "Dechrau rhediad o {name}",
  "p.processes.subject_kind": "Beth mae'n ymwneud ag ef",
  "p.processes.subject_pid": "Ei ddynodydd",
  "p.processes.start": "Dechrau'r rhediad",
  "p.processes.started": "Dechreuwyd rhediad o {name}.",
  "p.processes.runs": "Eich rhediadau",
  "p.processes.none_runs": "Nid ydych wedi dechrau unrhyw rediadau.",
  "p.processes.run_of": "{name} ar {kind} {pid}",
  "p.processes.status": "Statws",
  "p.processes.show_run": "Dangos {name}",
  "p.processes.hide_run": "Cuddio {name}",
  "p.processes.steps": "Camau",
  "p.processes.log": "Beth ddigwyddodd",
  "p.processes.complete_step": "Nodi cam {n} wedi'i wneud",
  "p.processes.cancel": "Canslo'r rhediad",
  "p.processes.resume": "Gwirio'r gymeradwyaeth eto",
  "p.processes.done": "Wedi'i wneud.",
  "p.processes.could_not": "Ni weithiodd hynny: {reason}",
  "p.processes.could_not_load": "Methu llwytho'r prosesau",
  "l.tolerance.green": "o fewn goddefgarwch",
  "l.tolerance.amber": "yn agos at y terfyn",
  "l.tolerance.red": "dros y goddefgarwch",
  "l.tolerance.unknown": "ni ellir ei fesur",
  "l.tolerance.not_set": "dim terfyn wedi'i osod",
  "l.tolerance.time": "Amser",
  "l.tolerance.schedule": "Amserlen yn erbyn y llinell sylfaen",
  "l.tolerance.cost": "Cost",
  "l.tolerance.risk": "Risg",
  "l.tolerance.resources": "Adnoddau",
  "l.tolerance.day_one": "{n} diwrnod",
  "l.tolerance.day_two": "{n} ddiwrnod",
  "l.tolerance.day_other": "{n} diwrnod",
  "l.tolerance.score": "sgôr {n}",
  "l.tolerance.points": "{n} pwynt dros 100%",
  "l.tolerance.field_time": "Terfyn (diwrnodau calendr yn hwyr)",
  "l.tolerance.field_schedule":
    "Terfyn (diwrnodau calendr yn hwyrach na'r llinell sylfaen)",
  "l.tolerance.field_cost": "Terfyn (canran dros y gyllideb gymeradwy)",
  "l.tolerance.field_risk":
    "Terfyn (y sgôr risg uchaf y gellir ei dderbyn, 1 i 25)",
  "l.tolerance.field_resources": "Terfyn (pwyntiau canran o or-archebu)",
  "l.tolerance.no_limit": "Nid oes terfyn wedi'i osod yma nac uwchben.",
  "l.tolerance.could_not_measure": "Ni ellid ei fesur.",
  "l.tolerance.zero_tolerance":
    "Goddefgarwch sero: mae unrhyw wyriad dros y terfyn.",
  "l.tolerance.used": "{percent}% o'r terfyn wedi'i ddefnyddio",
  "l.tolerance.own": "Wedi'i osod ar y cynllun hwn",
  "l.tolerance.inherited": "Wedi'i etifeddu o gynllun uwchben",
  "p.issue_settings.title": "Mathau, statwsau a rolau materion",
  "p.issue_settings.title_ppm": "Mathau, statwsau a rolau materion — PPM",
  "p.issue_settings.intro":
    "Geirfa materion y sefydliad ei hun. Dim ond gweinyddwr all ei newid. Heb ddim wedi'i ffurfweddu, mae materion yn defnyddio'r mathau a'r statwsau adeiledig.",
  "p.issue_settings.types_heading": "Mathau o faterion",
  "p.issue_settings.types_intro":
    "Ni ellir dewis math sydd wedi'i ymddeol mwyach. Mae materion sy'n ei gario yn ei gadw.",
  "p.issue_settings.key": "Allwedd",
  "p.issue_settings.label": "Enw",
  "p.issue_settings.state": "Cyflwr",
  "p.issue_settings.in_use": "Yn cael ei ddefnyddio",
  "p.issue_settings.retired": "Wedi ymddeol",
  "p.issue_settings.retire": "Ymddeol",
  "p.issue_settings.restore": "Adfer",
  "p.issue_settings.actions": "Camau gweithredu",
  "p.issue_settings.add_type": "Ychwanegu math",
  "p.issue_settings.roles_heading": "Rolau",
  "p.issue_settings.roles_intro":
    "Y rolau y mae'r sefydliad hwn yn eu cydnabod, a'r hyn y mae pob un yn ei ganiatáu ar gynllun sydd ag aelodau rôl. Dim ond culhau'r hyn y mae mewngofnodi rhywun eisoes yn ei ganiatáu y gall rôl ei wneud. Dim ond rôl ar y rhestr y gall llif gwaith ei henwi, fel na ellir cyfyngu symudiad i un wedi'i chamsillafu.",
  "p.issue_settings.description": "Disgrifiad",
  "p.issue_settings.add_role": "Ychwanegu rôl",
  "p.issue_settings.workflows_heading": "Statwsau a symudiadau",
  "p.issue_settings.workflows_intro":
    "Mae llif gwaith yn gosod statwsau math o fater, pwy all wneud pob symudiad, a pha feysydd y mae pob statws yn eu mynnu neu'n eu cloi. Mae llif gwaith ar gyfer un math yn drech na'r un ar gyfer pob math. Mae materion mewn statws a dynnwch yn ei gadw.",
  "p.issue_settings.none_workflows":
    "Nid oes llif gwaith materion wedi'i gofrestru, felly mae materion yn defnyddio'r statwsau adeiledig.",
  "p.issue_settings.wf_name": "Enw'r llif gwaith",
  "p.issue_settings.wf_type": "Yn berthnasol i",
  "p.issue_settings.wf_all_types": "Pob math heb ei lif gwaith ei hun",
  "p.issue_settings.wf_plan": "Un cynllun",
  "p.issue_settings.statuses": "Statwsau",
  "p.issue_settings.category": "Ystyr",
  "p.issue_settings.initial": "Yn dechrau yma",
  "p.issue_settings.terminal": "Angen datrysiad",
  "p.issue_settings.add_status": "Ychwanegu statws",
  "p.issue_settings.moves": "Symudiadau a ganiateir",
  "p.issue_settings.moves_intro":
    "Heb symudiadau wedi'u rhestru, caniateir unrhyw symudiad. Ar ôl rhestru un, dim ond symudiadau a restrir a ganiateir.",
  "p.issue_settings.from": "O",
  "p.issue_settings.to": "I",
  "p.issue_settings.move_roles": "Rolau (wedi'u gwahanu â choma; gwag i bawb)",
  "p.issue_settings.add_move": "Ychwanegu symudiad",
  "p.issue_settings.remove": "Tynnu",
  "p.issue_settings.register": "Cofrestru llif gwaith",
  "p.issue_settings.withdraw": "Tynnu'n ôl",
  "p.issue_settings.saved": "Wedi'i gadw.",
  "p.issue_settings.could_not_load": "Methu llwytho gosodiadau'r materion.",
  "p.issue_settings.could_not_save":
    "Methu cadw. Dim ond gweinyddwr all newid y gosodiadau hyn, a rhaid i bob allwedd fod yn newydd ac wedi'i ffurfio'n dda.",
  "p.issue_settings.cat_todo": "Heb ddechrau",
  "p.issue_settings.cat_active": "Yn cael ei weithio arno",
  "p.issue_settings.cat_waiting": "Yn aros",
  "p.issue_settings.cat_done": "Wedi gorffen",
  "p.issue_settings.translations":
    "Cyfieithiadau (iaith=enw, wedi'u gwahanu â hanner colon)",
  "p.issue_settings.bad_translations":
    "Ysgrifennwch bob cyfieithiad fel iaith=enw, er enghraifft cy=Risg.",
  "p.issue_settings.save": "Cadw",
  "p.issue_settings.permissions": "Caniatâd",
  "p.issue_settings.perm_issue_add": "Codi materion",
  "p.issue_settings.perm_issue_edit": "Golygu materion",
  "p.issue_settings.perm_issue_move": "Symud materion",
  "p.issue_settings.perm_issue_delete": "Tynnu materion",
  "p.issue_settings.edit": "Golygu",
  "p.issue_settings.save_workflow": "Cadw'r llif gwaith",
  "p.issue_settings.cancel": "Canslo",
  "p.issue_settings.editing": "Yn newid {name}",
  "p.issue_settings.rule_field": "Maes",
  "p.issue_settings.rule_kind": "Rheol",
  "p.issue_settings.rule_required": "Gofynnol",
  "p.issue_settings.rule_read_only": "Darllen yn unig",
  "p.issue_settings.rule_roles": "Rolau (wedi'u gwahanu â choma; gwag i bawb)",
  "p.issue_settings.add_rule": "Ychwanegu rheol maes",
  "p.issue_settings.field_title": "Teitl",
  "p.issue_settings.field_description": "Disgrifiad",
  "p.issue_settings.field_severity": "Difrifoldeb",
  "p.issue_settings.field_priority": "Blaenoriaeth",
  "p.issue_settings.field_owner_ref": "Perchennog",
  "p.issue_settings.field_due_date": "Dyddiad dyledus",
  "p.issue_settings.field_resolution": "Datrysiad",
  "p.plan_settings.title": "Gosodiadau materion y cynllun hwn",
  "p.plan_settings.title_ppm": "Gosodiadau materion y cynllun hwn — PPM",
  "p.plan_settings.intro":
    "Pwy sydd â pha rôl yma, pa fathau o faterion y mae'r cynllun hwn yn eu cynnig, a'i lifoedd gwaith ei hun. Gweinyddwr sy'n gwneud y newidiadau hyn.",
  "p.plan_settings.back": "Yn ôl i faterion y cynllun hwn",
  "p.plan_settings.all_settings": "Gosodiadau'r sefydliad cyfan",
  "p.plan_settings.members_heading": "Pobl a rolau",
  "p.plan_settings.members_intro":
    "Pan fydd gan gynllun o leiaf un person wedi'i restru yma, mae codi, golygu, symud a thynnu materion arno angen rôl sy'n caniatáu hynny. Ni all rôl roi mwy i rywun nag y mae ei fewngofnodi'n ei ganiatáu, ac nid yw'n agor cynllun preifat.",
  "p.plan_settings.enforced":
    "Mae angen rôl ar gyfer gweithredoedd materion ar y cynllun hwn.",
  "p.plan_settings.not_enforced":
    "Gall unrhyw un sy'n gallu ysgrifennu weithredu ar faterion yma.",
  "p.plan_settings.person": "Dynodwr defnyddiwr y person",
  "p.plan_settings.role": "Rôl",
  "p.plan_settings.choose_role": "Dewiswch rôl",
  "p.plan_settings.add_member": "Ychwanegu person",
  "p.plan_settings.types_heading": "Mathau o faterion ar y cynllun hwn",
  "p.plan_settings.types_intro":
    "Ticiwch y mathau y mae'r cynllun hwn yn eu cynnig. Heb dic, mae'n cynnig pob math. Mae mater yn cadw math a adawyd allan.",
  "p.plan_settings.retired_listed":
    "Mathau wedi ymddeol sy'n dal ar restr y cynllun hwn: {types}. Mae cadw yn eu tynnu.",
  "p.plan_settings.save_types": "Cadw'r mathau",
  "p.plan_settings.workflows_intro":
    "Mae llif gwaith yma yn berthnasol i'r cynllun hwn yn unig, ac mae'n drech na llif y sefydliad. Mae llif gwaith ar gyfer un math yn drech na'r un ar gyfer pob math. Mae materion mewn statws a dynnwch yn ei gadw.",
  "p.plan_issues.settings_link": "Gosodiadau materion y cynllun hwn",
  "p.plan_issues.problem_fields_required": "Mae'r statws hwn angen: {fields}.",
  "p.tolerances.tolerances": "Goddefgarwch",
  "p.tolerances.tolerances_ppm": "Goddefgarwch — PPM",
  "p.tolerances.plan_link": "Goddefgarwch",
  "p.tolerances.intro":
    "Pa mor bell y caiff pob prosiect grwydro o ran amser, cost, risg ac adnoddau cyn bod rhaid ei gyfeirio i fyny, a faint o bob terfyn a ddefnyddir. Mae o fewn y terfyn ond yn agos ato yn oren; mae y tu hwnt iddo yn goch; dangosir terfyn na ellir ei fesur fel un na ellir ei fesur, byth fel gwyrdd.",
  "p.tolerances.board_intro":
    "Pob cynllun y gallwch ei ddarllen sydd â goddefgarwch, y gwaethaf yn gyntaf.",
  "p.tolerances.none": "Nid oes gan unrhyw gynllun oddefgarwch eto.",
  "p.tolerances.none_match": "Nid oes cynllun yn cyfateb.",
  "p.tolerances.show": "Dangos",
  "p.tolerances.all_statuses": "Pob lliw",
  "p.tolerances.plan": "Cynllun",
  "p.tolerances.overall": "Cyffredinol",
  "p.tolerances.truncated":
    "Dim ond y {n} cynllun cyntaf a fesurwyd, felly gall y rhestr hon fod yn anghyflawn.",
  "p.tolerances.loading": "Wrthi'n llwytho…",
  "p.tolerances.could_not_load": "Methu llwytho'r goddefgarwch",
  "p.tolerances.back": "← Cynllun",
  "p.tolerances.board_link": "Pob goddefgarwch",
  "p.tolerances.limit": "Terfyn",
  "p.tolerances.measured": "Mesuriad",
  "p.tolerances.how": "Sut y mesurir",
  "p.tolerances.amber_from": "Oren o (canran o'r terfyn)",
  "p.tolerances.note": "Nodyn",
  "p.tolerances.save": "Gosod y terfyn",
  "p.tolerances.remove": "Tynnu terfyn y cynllun hwn ei hun",
  "p.tolerances.saved": "Cadwyd y terfyn {dimension}.",
  "p.tolerances.removed": "Tynnwyd y terfyn {dimension}.",
  "p.tolerances.could_not": "Ni weithiodd hynny: {reason}",
  "p.tolerances.limit_problem": "Rhowch derfyn fel rhif.",
  "l.escalation.open": "ar agor",
  "l.escalation.acknowledged": "cydnabyddwyd",
  "l.escalation.resolved": "wedi'i ddatrys",
  "l.escalation.withdrawn": "wedi'i dynnu'n ôl",
  "l.escalation.reason_tolerance": "Mae goddefgarwch wedi'i ragori",
  "l.escalation.reason_risk": "Risg",
  "l.escalation.reason_issue": "Mater",
  "l.escalation.reason_dependency": "Dibyniaeth",
  "l.escalation.reason_decision": "Mae angen penderfyniad",
  "l.escalation.reason_resource": "Adnoddau",
  "l.escalation.reason_other": "Rhywbeth arall",
  "l.escalation.outcome_decided": "Penderfynwyd",
  "l.escalation.outcome_guidance_given": "Rhoddwyd arweiniad",
  "l.escalation.outcome_rejected": "Gwrthodwyd",
  "l.escalation.event_raised": "Codwyd",
  "l.escalation.event_acknowledged": "Cydnabuwyd",
  "l.escalation.event_level_raised": "Codwyd lefel",
  "l.escalation.event_resolved": "Datryswyd",
  "l.escalation.event_withdrawn": "Tynnwyd yn ôl",
  "l.escalation.title_problem": "Rhowch deitl o 1 i 200 nod iddo.",
  "l.escalation.dimension_problem":
    "Dywedwch pa oddefgarwch y mae'n ymwneud ag ef.",
  "l.escalation.level_problem": "Mae'r lefel yn rhif cyfan o 1 i 9.",
  "l.escalation.owner_problem":
    "Rhaid i'r unigolyn fod yn gyfeiriad person: neu worker:.",
  "l.escalation.level_to": "Lefel {level}: {to}",
  "l.escalation.level": "Lefel {level}",
  "l.escalation.open_for": "Ar agor ers {n} diwrnod",
  "l.escalation.took": "Cymerodd {n} diwrnod",
  "l.escalation.overdue": "hwyr",
  "l.escalation.automatic": "Wedi'i godi'n awtomatig",
  "p.escalations.escalations": "Uwchgyfeirio",
  "p.escalations.escalations_ppm": "Uwchgyfeirio — PPM",
  "p.escalations.plan_link": "Uwchgyfeirio",
  "p.task.task": "Tasg",
  "p.task.task_ppm": "Tasg — PPM",
  "p.task.back": "Yn ôl i'r dadansoddiad gwaith",
  "p.task.could_not_load": "Methu llwytho'r dasg.",
  "p.task.loading": "Wrthi'n llwytho…",
  "p.task.status": "Statws",
  "p.task.due": "Dyledus",
  "p.task.assignee": "Wedi'i neilltuo i",
  "p.task.description": "Disgrifiad",
  "p.task.s_todo": "I'w wneud",
  "p.task.s_in_progress": "Ar y gweill",
  "p.task.s_in_review": "Dan adolygiad",
  "p.task.s_done": "Wedi'i wneud",
  "p.task.s_blocked": "Wedi'i rwystro",
  "p.task.links_intro":
    "Lle mae'r dasg hon mewn offer eraill, megis y mater Jira neu Linear y caiff ei holrhain fel. Caiff y cyfeiriad ei storio a'i ddangos; ni chaiff byth ei nôl ac ni chaiff dim ei gydamseru.",
  "p.task.back_board": "Yn ôl i'r bwrdd",
  "p.task.could_not_load_links":
    "Methu llwytho cysylltiadau'r dasg â thasgau eraill.",
  "p.task.could_not_load_tasks":
    "Methu llwytho tasgau'r cynllun i gysylltu â nhw.",
  "p.task.edit_heading": "Golygu'r dasg",
  "p.task.edit_note":
    "Mae'r statws yn newid ar y bwrdd. Mae'r sbrint, y gydran a'r rhiant-dasg yn aros fel y maent.",
  "p.task.f_title": "Teitl",
  "p.task.f_assignee":
    "Wedi'i neilltuo i (cyfeirnod person: neu worker:; gadewch yn wag ar gyfer neb)",
  "p.task.f_points":
    "Pwyntiau stori (rhif cyfan o 0 i 100; gadewch yn wag ar gyfer dim)",
  "p.task.f_due": "Dyddiad dyledus (gadewch yn wag ar gyfer dim)",
  "p.task.save": "Cadw'r dasg",
  "p.task.refused_changed":
    "Newidiwyd y dasg hon ar ôl i chi ei hagor, felly ni chadwyd dim. Mae eich golygiadau wedi’u cadw, ac mae’r meysydd na wnaethoch eu golygu bellach yn dangos y gwerthoedd mwy newydd. Bydd cadw eto’n disodli gwerthoedd mwy newydd y meysydd a olygwyd gennych.",
  "p.task.saved": "Cadwyd y dasg.",
  "p.task.problem_title_required": "Rhowch deitl i'r dasg.",
  "p.task.problem_title_too_long": "Mae'r teitl yn rhy hir.",
  "p.task.problem_assignee":
    "Enwch y sawl a neilltuwyd fel cyfeirnod person: neu worker:, neu gadewch yn wag.",
  "p.task.problem_points_whole": "Mae pwyntiau stori yn rhif cyfan.",
  "p.task.problem_points_range": "Rhaid i bwyntiau stori fod rhwng 0 a 100.",
  "p.task.problem_due": "Nid yw'r dyddiad dyledus yn ddyddiad.",
  "p.task.relations_heading": "Cysylltiadau â thasgau eraill",
  "p.task.relations_intro":
    "Mae ‘Yn rhwystro’ yn atal y dasg arall rhag cael ei gorffen tra bo hon ar agor. Mae ‘Yn dod cyn’ yn golygu bod rhaid i'r dasg arall fod yn ddyledus ar ôl hon. Pan fydd tasg wedi'i gorffen, mae tasg sy'n ddyblygiad ohoni yn cael ei gorffen hefyd. Er gwybodaeth yn unig y mae ‘Yn gysylltiedig â’ a ‘Wedi'i chopïo o’.",
  "p.task.no_relations":
    "Nid oes gan y dasg hon gysylltiadau â thasgau eraill.",
  "p.task.rel_related": "Yn gysylltiedig â",
  "p.task.rel_blocks": "Yn rhwystro",
  "p.task.rel_blocked_by": "Wedi'i rhwystro gan",
  "p.task.rel_precedes": "Yn dod cyn",
  "p.task.rel_follows": "Yn dod ar ôl",
  "p.task.rel_duplicates": "Dyblygiad o",
  "p.task.rel_duplicated_by": "Wedi'i dyblygu gan",
  "p.task.rel_copied_from": "Wedi'i chopïo o",
  "p.task.rel_copied_to": "Wedi'i chopïo i",
  "p.task.other_state": "(nawr {status})",
  "p.task.other_state_due": "(nawr {status}, dyledus {date})",
  "p.task.remove_link": "Tynnu",
  "p.task.remove_link_named": "Tynnu'r cysylltiad: {link} {title}",
  "p.task.hidden_task": "tasg mewn cynllun na allwch ei weld",
  "p.task.delete_plan_linked":
    "Ni chafodd y cynllun ei ddileu: mae cynlluniau eraill wedi'u cysylltu ag ef neu â'i dasgau. Tynnwch y cysylltiadau hynny yn gyntaf, yna dilëwch ef.",
  "p.task.delete_plan_failed":
    "Nid oedd modd dileu'r cynllun. Rhowch gynnig arall arni.",
  "p.task.delete_plan_ask":
    "Dileu'r cynllun “{name}”? Bydd yn gadael pob rhestr, ac ni all y dudalen hon ddod ag ef yn ôl.",
  "p.task.hidden_links_one":
    "Mae {n} cysylltiad arall yn mynd i dasg mewn cynllun na allwch ei weld.",
  "p.task.hidden_links_two":
    "Mae {n} gysylltiad arall yn mynd i dasgau mewn cynlluniau na allwch eu gweld.",
  "p.task.hidden_links_few":
    "Mae {n} chysylltiad arall yn mynd i dasgau mewn cynlluniau na allwch eu gweld.",
  "p.task.hidden_links_many":
    "Mae {n} chysylltiad arall yn mynd i dasgau mewn cynlluniau na allwch eu gweld.",
  "p.task.hidden_links_other":
    "Mae {n} cysylltiad arall yn mynd i dasgau mewn cynlluniau na allwch eu gweld.",
  "p.task.add_link_heading": "Cysylltu â thasg arall",
  "p.task.f_kind": "Y dasg hon",
  "p.task.f_other": "Tasg arall",
  "p.task.choose_task": "Dewiswch dasg",
  "p.task.add_link": "Cysylltu'r tasgau",
  "p.task.link_added": "Ychwanegwyd y cysylltiad.",
  "p.task.link_removed": "Tynnwyd y cysylltiad.",
  "p.task.problem_choose_task": "Dewiswch y dasg arall.",
  "p.task.problem_self": "Ni ellir cysylltu tasg â hi ei hun.",
  "p.task.problem_exists": "Mae gan y dasg hon y cysylltiad hwnnw eisoes.",
  "p.task.problem_cycle":
    "Mae gan y dasg arall y cysylltiad hwnnw â hon eisoes; byddai'r ddwy'n aros am ei gilydd.",
  "p.task.problem_precedes_dates":
    "Mae ‘Yn dod cyn’ yn golygu bod rhaid i'r dasg arall fod yn ddyledus ar ôl hon: newidiwch ddyddiad dyledus yn gyntaf.",
  "p.task.refused_forbidden": "Ni chewch newid tasgau'r cynllun hwn.",
  "p.task.refused_gone":
    "Nid yw'r dasg hon yn bodoli mwyach, neu ni allwch ei gweld; mae wedi'i darllen eto.",
  "p.task.refused_link_gone":
    "Roedd y cysylltiad hwnnw wedi'i dynnu eisoes; mae'r cysylltiadau wedi'u darllen eto.",
  "p.task.refused_link_exists":
    "Mae'r cysylltiad hwnnw'n bodoli eisoes; mae'r cysylltiadau wedi'u darllen eto.",
  "p.task.refused_edit_invalid":
    "Ni dderbyniodd y gwasanaeth y newid: gwiriwch y meysydd. Rhaid i ddyddiad dyledus newydd hefyd gadw pob cysylltiad ‘Yn dod cyn’ mewn trefn.",
  "p.task.refused_link_invalid":
    "Ni dderbyniodd y gwasanaeth y cysylltiad: efallai fod y dasg arall wedi mynd, ni chaiff cysylltiad ‘Yn rhwystro’ neu ‘Yn dod cyn’ fynd mewn cylch, ac mae ‘Yn dod cyn’ yn golygu bod rhaid i'r dasg arall fod yn ddyledus ar ôl hon.",
  "p.me.notifications_link": "Fy hysbysiadau",
  "p.me.notifications_note":
    "— eich mewnflwch, yr hyn y cewch wybod amdano, a ble mae copïau'n mynd.",
  "p.notifications.title_ppm": "Fy hysbysiadau — PPM",
  "p.notifications.heading": "Fy hysbysiadau",
  "p.notifications.back": "← Fy ngwaith",
  "p.notifications.intro":
    "Chi yn unig biau popeth yma: ni all neb arall ddarllen eich mewnflwch, eich dewisiadau na'ch cyrchfannau.",
  "p.notifications.loading": "Yn llwytho…",
  "p.notifications.inbox_heading": "Mewnflwch",
  "p.notifications.unread_only": "Dangos y rhai heb eu darllen yn unig",
  "p.notifications.unread_count_one": "{n} hysbysiad heb ei ddarllen.",
  "p.notifications.unread_count_other": "{n} o hysbysiadau heb eu darllen.",
  "p.notifications.inbox_tz":
    "Cyfrifir y dyddiau yn eich cylchfa amser chi, {tz}.",
  "p.notifications.inbox_empty": "Does dim byd yn eich mewnflwch.",
  "p.notifications.inbox_unread_empty": "Does dim byd heb ei ddarllen.",
  "p.notifications.status_unread": "Heb ei ddarllen",
  "p.notifications.status_read": "Wedi'i ddarllen",
  "p.notifications.digest_count_one": "crynodeb dyddiol o {n} hysbysiad",
  "p.notifications.digest_count_other": "crynodeb dyddiol o {n} o hysbysiadau",
  "p.notifications.open_subject": "Agor y cynllun",
  "p.notifications.mark_read": "Nodi wedi'i ddarllen",
  "p.notifications.mark_read_named": "Nodi wedi'i ddarllen: {message}",
  "p.notifications.marked_read": "Wedi'i nodi wedi'i ddarllen.",
  "p.notifications.could_not_load_inbox": "Methu llwytho eich mewnflwch.",
  "p.notifications.could_not_mark":
    "Methu nodi bod yr hysbysiad wedi'i ddarllen.",
  "p.notifications.prefs_heading": "Yr hyn y cewch wybod amdano",
  "p.notifications.prefs_intro":
    "Trowch bob math o hysbysiad ymlaen neu i ffwrdd ar gyfer y mewnflwch ac ar gyfer pob math o gyrchfan. Mae copi'n mynd i fachyn gwe, sgwrs neu e-bost dim ond pan fyddwch wedi ychwanegu cyrchfan o'r math hwnnw isod. Mae crynodeb dyddiol yn casglu hysbysiadau diwrnod am un peth yn un llinell yn y mewnflwch; does dim yn cael ei ddal yn ôl na'i ollwng.",
  "p.notifications.pref_daily": "Crynodeb dyddiol yn y mewnflwch",
  "p.notifications.pref_saved": "Cadwyd eich dewis.",
  "p.notifications.pref_reset_done":
    "Yn ôl i'r rhagosodiad: ymlaen, fel y dônt.",
  "p.notifications.reset": "Yn ôl i'r rhagosodiad",
  "p.notifications.reset_named": "Yn ôl i'r rhagosodiad: {kind}",
  "p.notifications.could_not_load_prefs": "Methu llwytho eich dewisiadau.",
  "p.notifications.could_not_save_pref": "Methu cadw'r dewis.",
  "p.notifications.sinks_heading": "Ble mae copïau'n mynd",
  "p.notifications.sinks_intro":
    "Mae cyrchfan yn cael copi o bob un o'ch hysbysiadau, sy'n cario testun yr hysbysiad ei hun yn unig. Mae'r cyfeiriad yn gyfrinach: ar ôl ei gadw, dim ond ar ffurf fyrrach y caiff ei ddangos. Nid yw cyrchfan araf neu doredig byth yn dal y mewnflwch yn ôl; rhoddir cynnig arall ar anfoniad a fethodd bedair gwaith eto dros tua dwy awr a hanner, ac yna rhoddir y gorau iddi.",
  "p.notifications.no_sinks":
    "Does gennych chi ddim cyrchfannau; mae eich hysbysiadau'n mynd i'r mewnflwch yn unig.",
  "p.notifications.chat_named": "Sgwrs {name}",
  "p.notifications.sink_sending": "Yn anfon",
  "p.notifications.sink_paused": "Wedi oedi",
  "p.notifications.show_deliveries": "Anfoniadau diweddar",
  "p.notifications.deliveries_named": "Anfoniadau diweddar: {destination}",
  "p.notifications.remove_sink": "Tynnu",
  "p.notifications.remove_sink_named": "Tynnu: {destination}",
  "p.notifications.sink_removed": "Tynnwyd y gyrchfan.",
  "p.notifications.deliveries_heading": "Anfoniadau diweddar i {destination}",
  "p.notifications.deliveries_note":
    "Ni ddangosir yma pam y methodd anfoniad, gan y gall y rheswm ddyfynnu'r cyfeiriad cyfrinachol.",
  "p.notifications.no_deliveries":
    "Does dim wedi'i anfon i'r gyrchfan hon eto.",
  "p.notifications.attempts_one": "{n} ymgais",
  "p.notifications.attempts_other": "{n} o ymgeisiau",
  "p.notifications.delivered_at": "anfonwyd {date}",
  "p.notifications.next_attempt": "cynnig nesaf {date}",
  "p.notifications.close_deliveries": "Cau'r anfoniadau",
  "p.notifications.add_heading": "Ychwanegu cyrchfan",
  "p.notifications.f_kind": "Math",
  "p.notifications.f_destination_email": "Cyfeiriad e-bost",
  "p.notifications.f_destination_url":
    "Cyfeiriad gwe (https, i westeiwr cyhoeddus)",
  "p.notifications.f_chat_id": "Sgwrs Telegram (ei rhif, neu @ a'i henw)",
  "p.notifications.add_sink": "Ychwanegu'r gyrchfan",
  "p.notifications.sink_added": "Ychwanegwyd y gyrchfan: {destination}.",
  "p.notifications.could_not_load_sinks": "Methu llwytho eich cyrchfannau.",
  "p.notifications.could_not_load_deliveries": "Methu llwytho'r anfoniadau.",
  "p.notifications.could_not_save_sink": "Methu ychwanegu'r gyrchfan.",
  "p.notifications.could_not_remove_sink": "Methu tynnu'r gyrchfan.",
  "p.notifications.problem_too_many":
    "Mae gennych chi ddeg cyrchfan yn barod, sef yr uchafswm: tynnwch un yn gyntaf.",
  "p.notifications.problem_destination_required":
    "Rhowch y cyfeiriad i anfon ato.",
  "p.notifications.problem_email_invalid": "Nid cyfeiriad e-bost yw hwnnw.",
  "p.notifications.problem_url_invalid": "Nid cyfeiriad gwe yw hwnnw.",
  "p.notifications.problem_url_not_https":
    "Rhaid i'r cyfeiriad gwe ddechrau gyda https://.",
  "p.notifications.problem_url_credentials":
    "Ni chaiff y cyfeiriad gwe gario enw defnyddiwr na chyfrinair.",
  "p.notifications.problem_url_private":
    "Rhaid i'r cyfeiriad gwe fod yn westeiwr cyhoeddus, nid un lleol, preifat neu fewnol.",
  "p.notifications.problem_url_too_long": "Mae'r cyfeiriad gwe yn rhy hir.",
  "p.notifications.problem_chat_id_required":
    "Mae ar gyrchfan Telegram angen y sgwrs y mae'n postio iddi.",
  "p.notifications.refused_forbidden":
    "Ni chewch newid y gosodiadau hysbysu hyn.",
  "p.notifications.refused_note_gone":
    "Mae'r hysbysiad hwnnw wedi mynd, neu nid chi biau ef; mae'r mewnflwch wedi'i ddarllen eto.",
  "p.notifications.refused_sink_gone":
    "Roedd y gyrchfan honno wedi'i thynnu'n barod; mae eich cyrchfannau wedi'u darllen eto.",
  "p.notifications.refused_not_addressable":
    "Nid yw eich hunaniaeth fewngofnodi yn un y gellir cyfeirio hysbysiadau ati, felly does dim i'w ddangos yma.",
  "p.notifications.refused_pref_invalid":
    "Ni dderbyniodd y gwasanaeth y dewis hwnnw; mae eich dewisiadau wedi'u darllen eto.",
  "p.notifications.refused_sink_invalid":
    "Ni dderbyniodd y gwasanaeth y gyrchfan: rhaid iddi fod yn gyfeiriad e-bost, neu'n gyfeiriad gwe https i westeiwr cyhoeddus; mae ar un Telegram angen ei sgwrs; a chewch ddeg ar y mwyaf.",
  "l.enum.notify_kind.approval_decided":
    "Penderfynwyd ar gymeradwyaeth y gofynnoch amdani",
  "l.enum.notify_kind.approval_requested": "Gofynnir i chi gymeradwyo rhywbeth",
  "l.enum.notify_kind.auto_watch":
    "Dilyn yr hyn rydych yn gweithio arno, yn awtomatig",
  "l.enum.notify_kind.automation": "Mae rheol yn dweud wrthych",
  "l.enum.notify_kind.comment": "Sylwadau",
  "l.enum.notify_kind.escalation": "Uwchgyfeiriadau",
  "l.enum.notify_kind.director_pack_issued": "Cyhoeddwyd pecyn cyfarwyddwyr",
  "l.enum.notify_kind.delivery_exception_breach":
    "Ni chwblhawyd eithriad cyflawni mewn pryd",
  "l.enum.notify_kind.exceptions_digest": "Y crynodeb wythnosol o eithriadau",
  "l.enum.notify_kind.reschedule_proposed": "Cynigir dyddiad newydd",
  "l.enum.notify_kind.review_invited": "Fe'ch gwahoddir i adolygu",
  "l.enum.notify_kind.review_submitted": "Cyflwynwyd adolygiad",
  "l.enum.notify_kind.scheduled": "Nodyn atgoffa wedi'i drefnu",
  "l.enum.notify_kind.status_update_due": "Mae diweddariad statws yn ddyledus",
  "l.enum.notify_kind.task_assigned": "Rhoddwyd tasg i chi",
  "l.enum.notify_kind.watch_update": "Newidiodd rhywbeth rydych yn ei ddilyn",
  "l.enum.notify_kind.process_todo": "Mae cam proses i chi ei wneud",
  "l.enum.notify_kind.process_notice": "Cam proses y cewch wybod amdano",
  "l.enum.notify_kind.break_glass": "Agorwyd cynllun preifat mewn argyfwng",
  "l.enum.notify_channel.in_app": "Yn y mewnflwch",
  "l.enum.notify_channel.webhook": "Drwy fachyn gwe wedi'i lofnodi",
  "l.enum.notify_channel.chat": "Mewn sgwrs",
  "l.enum.notify_channel.email": "Drwy e-bost",
  "l.enum.sink_kind.email": "E-bost",
  "l.enum.sink_kind.webhook": "Bachyn gwe wedi'i lofnodi",
  "l.enum.delivery_status.pending": "Yn aros i anfon",
  "l.enum.delivery_status.sent": "Anfonwyd",
  "l.enum.delivery_status.failed": "Rhoddwyd y gorau iddi",
  "l.enum.delivery_status.skipped":
    "Heb ei anfon: mae'r gyrchfan neu'r hysbysiad wedi mynd",
  "l.link.kind_docs": "Dogfennau",
  "l.link.kind_repo": "Storfa cod",
  "l.link.kind_ticket": "Tocyn",
  "l.link.kind_design": "Dyluniad",
  "l.link.kind_chat": "Sgwrs",
  "l.link.kind_tracker": "Olrhain gwaith",
  "l.link.kind_other": "Arall",
  "l.link.system_other": "Offeryn arall",
  "l.fw.method_waterfall": "Rhaeadr",
  "l.fw.method_hybrid": "Cymysg",
  "l.fw.method_other": "Arall",
  "l.fw.model_sponsor": "Y noddwr sy'n penderfynu",
  "l.fw.model_steering_committee": "Pwyllgor llywio",
  "l.fw.model_product_owner": "Perchennog y cynnyrch",
  "l.fw.model_delegated": "Wedi'i ddirprwyo",
  "l.fw.model_consensus": "Consensws",
  "l.fw.model_other": "Arall",
  "p.frameworks.wow": "Ffyrdd o weithio",
  "p.frameworks.wow_ppm": "Ffyrdd o weithio — PPM",
  "p.frameworks.gov": "Fframwaith llywodraethu",
  "p.frameworks.gov_ppm": "Fframwaith llywodraethu — PPM",
  "p.frameworks.intro_wow":
    "Sut mae'r tîm yn gweithio: dull, hyd iteriad, terfyn gwaith ar y gweill. Mae cynllun yn dilyn un, a rennir neu ei hun; heb un mae'n etifeddu un y cynllun agosaf uwch ei ben.",
  "p.frameworks.intro_gov":
    "Sut mae'r gwaith yn cael ei lywodraethu: pwy sy'n penderfynu, pa mor aml yr adolygir, a'r llwybr uwchgyfeirio. Mae cynllun yn dilyn un, a rennir neu ei hun; heb un mae'n etifeddu un y cynllun agosaf uwch ei ben.",
  "p.frameworks.back": "Yn ôl i'r cynllun",
  "p.frameworks.loading": "Wrthi'n llwytho…",
  "p.frameworks.could_not_load": "Methu llwytho hwn.",
  "p.frameworks.could_not": "Methu gwneud hynny: {reason}",
  "p.frameworks.in_force": "Mewn grym ar gyfer y cynllun hwn",
  "p.frameworks.source_own": "wedi'i osod ar y cynllun hwn",
  "p.frameworks.source_inherited": "wedi'i etifeddu o gynllun uwch",
  "p.frameworks.source_none": "dim",
  "p.frameworks.from_plan": "gweler y cynllun hwnnw",
  "p.frameworks.scope_plan": "wedi'i ysgrifennu ar gyfer un cynllun",
  "p.frameworks.scope_org": "a rennir gan y sefydliad",
  "p.frameworks.none": "Does dim mewn grym.",
  "p.frameworks.edit": "Golygu",
  "p.frameworks.unfollow": "Rhoi'r gorau i ddilyn (etifeddu eto)",
  "p.frameworks.follow_heading": "Dilyn un gwahanol",
  "p.frameworks.no_others": "Does dim un arall a rennir i'w ddilyn.",
  "p.frameworks.choose": "A rennir neu sy'n bodoli",
  "p.frameworks.follow": "Dilyn hwn",
  "p.frameworks.write_new": "Ysgrifennu un newydd ar gyfer y cynllun hwn",
  "p.frameworks.followed": "Yn ei ddilyn nawr.",
  "p.frameworks.unfollowed":
    "Wedi rhoi'r gorau i ddilyn; mae'r cynllun yn etifeddu eto.",
  "p.frameworks.saved": "Wedi'i gadw.",
  "p.frameworks.new_heading": "Un newydd ar gyfer y cynllun hwn",
  "p.frameworks.edit_heading": "Golygu hwn",
  "p.frameworks.f_name": "Enw",
  "p.frameworks.f_description": "Disgrifiad",
  "p.frameworks.save": "Cadw",
  "p.frameworks.cancel": "Canslo",
  "p.frameworks.methodology": "Dull",
  "p.frameworks.cadence_days": "Hyd iteriad (diwrnodau)",
  "p.frameworks.wip_limit": "Terfyn gwaith ar y gweill",
  "p.frameworks.ready": "Diffiniad o barod",
  "p.frameworks.done": "Diffiniad o orffen",
  "p.frameworks.ceremonies": "Seremonïau",
  "p.frameworks.decision_model": "Model penderfynu",
  "p.frameworks.review_cadence": "Adolygu bob (diwrnod)",
  "p.frameworks.reporting_cadence": "Adrodd i fyny bob (diwrnod)",
  "p.frameworks.path": "Llwybr uwchgyfeirio",
  "p.frameworks.rights": "Hawliau penderfynu",
  "p.frameworks.forums": "Fforymau",
  "p.frameworks.days": "{n} diwrnod",
  "p.frameworks.path_level": "Lefel",
  "p.frameworks.path_body": "Pwy sy'n ei glywed",
  "p.frameworks.path_trigger": "Beth sy'n ei anfon yno",
  "p.frameworks.path_add": "Ychwanegu lefel",
  "p.frameworks.path_remove": "Dileu lefel {n}",
  "p.frameworks.name_problem": "Rhowch enw o 1 i 120 nod iddo.",
  "p.frameworks.number_problem":
    "Mae diwrnodau'n rhifau cyfan o 1 i 366 a'r terfyn o 1 i 1000.",
  "p.frameworks.path_problem":
    "Mae pob lefel uwchgyfeirio'n rhif cyfan gwahanol o 1 i 9, gyda phwy sy'n ei glywed a beth sy'n ei anfon yno.",
  "p.frameworks.confirm_shared_one":
    "Mae hwn wedi'i rannu: mae cadw'n ei newid ar gyfer {n} cynllun arall hefyd.",
  "p.frameworks.confirm_shared_two":
    "Mae hwn wedi'i rannu: mae cadw'n ei newid ar gyfer {n} gynllun arall hefyd.",
  "p.frameworks.confirm_shared_few":
    "Mae hwn wedi'i rannu: mae cadw'n ei newid ar gyfer {n} chynllun arall hefyd.",
  "p.frameworks.confirm_shared_many":
    "Mae hwn wedi'i rannu: mae cadw'n ei newid ar gyfer {n} chynllun arall hefyd.",
  "p.frameworks.confirm_shared_other":
    "Mae hwn wedi'i rannu: mae cadw'n ei newid ar gyfer {n} cynllun arall hefyd.",
  "p.frameworks.confirm_problem_one":
    "Ticiwch y blwch i gadarnhau'r newid ar gyfer {n} cynllun arall.",
  "p.frameworks.confirm_problem_two":
    "Ticiwch y blwch i gadarnhau'r newid ar gyfer {n} gynllun arall.",
  "p.frameworks.confirm_problem_few":
    "Ticiwch y blwch i gadarnhau'r newid ar gyfer {n} chynllun arall.",
  "p.frameworks.confirm_problem_many":
    "Ticiwch y blwch i gadarnhau'r newid ar gyfer {n} chynllun arall.",
  "p.frameworks.confirm_problem_other":
    "Ticiwch y blwch i gadarnhau'r newid ar gyfer {n} cynllun arall.",
  "p.frameworks.deleted": "Dilëwyd {name}.",
  "p.frameworks.delete": "Dileu {name} (nid oes neb yn ei ddilyn)",
  "p.frameworks.text_problem": "Mae diffiniad hyd at 10000 o nodau.",
  "p.frameworks.practice_problem":
    "Mae angen enw a pha mor aml y mae'n digwydd ar bob seremoni neu fforwm, a hyd at 20.",
  "p.frameworks.rights_problem":
    "Mae angen y penderfyniad a phwy sy'n penderfynu ar bob hawl penderfynu, a hyd at 20.",
  "p.frameworks.practice_name": "Enw",
  "p.frameworks.practice_cadence": "Pa mor aml",
  "p.frameworks.practice_purpose": "At ba ddiben",
  "p.frameworks.row_remove": "Dileu rhes {n}",
  "p.frameworks.ceremony_add": "Ychwanegu seremoni",
  "p.frameworks.forum_add": "Ychwanegu fforwm",
  "p.frameworks.right_decision": "Penderfyniad",
  "p.frameworks.right_decides": "Pwy sy'n penderfynu",
  "p.frameworks.right_consulted": "Pwy a ofynnir gyntaf",
  "p.frameworks.right_add": "Ychwanegu hawl penderfynu",
  "p.links.links": "Dolenni",
  "p.links.links_ppm": "Dolenni — PPM",
  "p.links.intro":
    "Lle mae dogfennau a gwaith y cynllun hwn, gan gynnwys ei fwrdd Jira, Trello, Asana, Linear neu Monday. Caiff y cyfeiriad ei storio a'i ddangos; ni chaiff byth ei nôl.",
  "p.links.back": "Yn ôl i'r cynllun",
  "p.links.loading": "Wrthi'n llwytho…",
  "p.links.could_not_load": "Methu llwytho'r dolenni.",
  "p.links.could_not": "Methu gwneud hynny: {reason}",
  "p.links.none": "Dim dolenni eto.",
  "p.links.opens_new": "yn agor mewn tab newydd",
  "p.links.remove": "Dileu {label}",
  "p.links.added": "Ychwanegwyd {label}.",
  "p.links.removed": "Dilëwyd {label}.",
  "p.links.add_heading": "Ychwanegu dolen",
  "p.links.add": "Ychwanegu'r ddolen",
  "p.links.f_label": "Teitl",
  "p.links.f_url": "Cyfeiriad (http neu https)",
  "p.links.f_kind": "Math",
  "p.links.f_system": "Offeryn",
  "p.links.f_id": "Ei ddynodydd yn yr offeryn hwnnw",
  "p.links.url_problem":
    "Rhaid i'r cyfeiriad ddechrau gyda http:// neu https:// a enwi gwesteiwr.",
  "p.links.label_problem": "Rhowch label iddi.",
  "p.links.system_problem": "Rhaid i ddolen olrhain enwi ei hofferyn.",
  "p.links.system_kind_problem":
    "Dim ond dolen olrhain neu docyn sy'n enwi offeryn.",
  "p.links.id_problem": "Mae dynodydd angen offeryn ac nid oes ganddo fylchau.",
  "p.links.domain_problem": "Mae dolenni'r offeryn hwnnw ar {domains}.",
  "p.escalations.intro":
    "Cyfeirio rhywbeth i fyny pan na all y prosiect ei setlo ei hun, neu na ddylai. Mae'n cael ei godi ar lefel o'r llwybr uwchgyfeirio yn fframwaith llywodraethu'r prosiect, ei gydnabod, ei godi lefel os na fydd neb yn ateb, a daw i ben wedi'i ddatrys neu ei dynnu'n ôl. Dywedir wrth y person a enwir fel un cyfrifol a'r person a'i cododd yn eu mewnflwch (ni anfonir e-bost).",
  "p.escalations.register_intro":
    "Pob uwchgyfeiriad ar y cynlluniau y gallwch eu darllen.",
  "p.escalations.none": "Dim uwchgyfeirio eto.",
  "p.escalations.none_match": "Nid oes uwchgyfeiriad yn cyfateb.",
  "p.escalations.raise_heading": "Codi uwchgyfeiriad",
  "p.escalations.f_title": "Teitl",
  "p.escalations.f_reason": "Pam",
  "p.escalations.f_dimension": "Pa oddefgarwch",
  "p.escalations.f_risk": "Pa risg (dewisol)",
  "p.escalations.f_risk_none": "Dim risg penodol",
  "p.escalations.could_not_load_risks": "Methwyd llwytho risgiau'r cynllun.",
  "p.escalations.risk_stood":
    "Y risg bryd hynny: {title}. Statws: {status}. Tebygolrwydd {probability}, effaith {impact}.",
  "p.escalations.risk_mitigation": "Lliniaru bryd hynny: {mitigation}",
  "p.escalations.risk_no_mitigation":
    "Nid oedd lliniaru wedi'i ysgrifennu bryd hynny.",
  "p.escalations.risks_off":
    "Mae risgiau wedi'u diffodd ar gyfer y cynllun hwn, felly ni ellir dewis un.",
  "p.escalations.risk_gone":
    "Ni chofnodwyd y risg ar y lefel hon; efallai ei bod wedi'i dileu.",
  "p.escalations.risk_kept":
    "Cedwir yr hyn y mae'r risg yn ei ddweud nawr yn hanes yr uwchgyfeiriad hwn, na ellir ei newid wedyn.",
  "p.escalations.risk_hidden":
    "Mae risgiau wedi'u diffodd ar gyfer y cynllun hwn, felly ni ddangosir y risg.",
  "p.escalations.risks_again": "Rhowch gynnig arall arni",
  "p.escalations.f_level": "Lefel (gwag ar gyfer lefel gyntaf y llwybr)",
  "p.escalations.f_to": "Uwchgyfeirio i (gwag i ddefnyddio'r llwybr)",
  "p.escalations.f_owner":
    "Yr unigolyn y mae ar ei gyfer (person:… neu worker:…)",
  "p.escalations.f_respond": "Ateb wedi'i ddymuno erbyn",
  "p.escalations.f_description": "Beth a pham",
  "p.escalations.raise": "Ei godi",
  "p.escalations.raised": "Codwyd {title}.",
  "p.escalations.acknowledge": "Cydnabod",
  "p.escalations.take_up": "Ei godi lefel",
  "p.escalations.take_up_note": "Pam mae'n mynd i fyny",
  "p.escalations.resolve": "Datrys",
  "p.escalations.outcome": "Canlyniad",
  "p.escalations.response": "Ymateb",
  "p.escalations.withdraw": "Tynnu'n ôl",
  "p.escalations.done": "Wedi'i wneud.",
  "p.escalations.could_not": "Ni weithiodd hynny: {reason}",
  "p.error.status_401":
    "Nid ydych wedi mewngofnodi, neu mae eich sesiwn wedi dod i ben.",
  "p.error.status_403": "Nid oes hawl gennych i wneud hynny.",
  "p.error.status_404": "Ni ellid dod o hyd i hynny, neu ni allwch ei weld.",
  "p.error.status_409":
    "Mae hynny'n gwrthdaro â'r cyflwr presennol: mae rhywun arall wedi ei newid neu wedi penderfynu arno, neu mae eisoes wedi'i wneud.",
  "p.error.status_412":
    "Mae wedi newid ers i chi ei lwytho: ail-lwythwch a rhowch gynnig arall arni.",
  "p.error.status_413": "Mae hynny'n rhy fawr.",
  "p.error.status_422": "Nid yw rhywbeth a roesoch yn cael ei dderbyn.",
  "p.error.status_429":
    "Gormod o geisiadau: arhoswch eiliad a rhowch gynnig arall arni.",
  "p.bridge.open_workforce": "Agor {name} mewn cynllunio'r gweithlu",
  "p.bridge.open_contacts": "Agor {name} mewn cysylltiadau",
  "p.error.client": "Gwrthodwyd y cais.",
  "p.error.server": "Cafodd y gwasanaeth broblem: rhowch gynnig arall arni.",
  "p.error.sign_in_unavailable":
    "Nid yw mewngofnodi ar gael ar hyn o bryd, felly nid oedd modd gwirio eich mewngofnodiad. Rhowch gynnig arall arni ymhen munud.",
  "p.escalations.note_problem": "Ysgrifennwch o leiaf 10 nod.",
  "p.escalations.show": "Dangos {title}",
  "p.escalations.hide": "Cuddio {title}",
  "p.escalations.history": "Hanes",
  "p.escalations.status": "Statws",
  "p.escalations.plan": "Cynllun",
  "p.escalations.level_col": "Lefel",
  "p.escalations.age": "Oed",
  "p.escalations.respond_by": "Ateb wedi'i ddymuno erbyn",
  "p.escalations.filter": "Dangos",
  "p.escalations.all": "Pob un",
  "p.escalations.live": "Dal ar agor",
  "p.escalations.overdue_count": "{n} yn hwyr",
  "p.escalations.loading": "Wrthi'n llwytho…",
  "p.escalations.could_not_load": "Methu llwytho'r uwchgyfeirio",
  "p.escalations.back": "← Cynllun",
  "p.escalations.register_link": "Pob uwchgyfeiriad",
  "p.tolerances.needs_escalation":
    "Mae hyn dros y goddefgarwch ac nid oes neb wedi'i uwchgyfeirio.",
  "p.tolerances.raise_one": "Codi uwchgyfeiriad",
  "p.tolerances.escalate_all": "Uwchgyfeirio pob goddefgarwch coch",
  "p.tolerances.escalate_all_intro":
    "Mae pob dimensiwn sydd dros y goddefgarwch heb ei uwchgyfeirio yn cael uwchgyfeiriad ar lefel gyntaf y llwybr uwchgyfeirio. Ni chaiff dim ei uwchgyfeirio ar ei ben ei hun.",
  "p.tolerances.escalated_one": "Codwyd {n} uwchgyfeiriad.",
  "p.tolerances.escalated_other": "Codwyd {n} uwchgyfeiriad.",
  "p.tolerances.escalations_one": "{n} uwchgyfeiriad ar agor",
  "p.tolerances.escalations_other": "{n} uwchgyfeiriad ar agor",
  "p.resources.rbs.by_role": "Fesul rôl",
  "p.resources.rbs.by_skill": "Fesul sgil",
  "p.resources.rbs.demand_by_skill": "Galw fesul sgil",
  "p.resources.rbs.demand_fte": "FTE galw",
  "p.resources.rbs.no_roles_in_this_window": "Dim rolau yn y ffenestr hon.",
  "p.resources.rbs.no_skill_demand_in_this":
    "Dim galw am sgiliau yn y ffenestr hon.",
  "p.resources.rbs.not_known": "ddim yn hysbys",
  "p.resources.rbs.people": "Pobl",
  "p.resources.rbs.resource_breakdown": "Dadansoddiad adnoddau",
  "p.resources.rbs.resource_breakdown_ppm": "Dadansoddiad adnoddau — PPM",
  "p.resources.rbs.role": "Rôl",
  "p.resources.rbs.roles_with_people_demand_and":
    "Rolau gyda phobl, galw a chyflenwad",
  "p.resources.rbs.skill": "Sgil",
  "p.resources.rbs.supply_fte": "FTE cyflenwad",
  "p.resources.rbs.you_can_see_headcounts_only":
    "Gallwch weld penddyfiaid yn unig, nid enwau.",
  "p.resources.resources": "Adnoddau",
  "p.resources.resources_ppm": "Adnoddau — PPM",
  "p.resources.role": "Rôl",
  "p.resources.roles_and_totals_only": "rolau a chyfansymiau yn unig",
  "p.resources.roles_asked_for_with_no":
    "Rolau y gofynnwyd amdanynt heb berson eto",
  "p.resources.short_spare_balanced_supply_not":
    "▼ yn brin · ▲ dros ben · ● cytbwys · ? cyflenwad heb ei wybod. Mae'r cysgodi'n dangos pa mor fawr yw'r bwlch yn unig.",
  "p.resources.show": "Dangos",
  "p.resources.skill": "Sgil",
  "p.resources.skill_demand_only": "Sgil (galw yn unig)",
  "p.resources.supply_fte": "FTE cyflenwad",
  "p.resources.to": "I",
  "p.resources.unclassified": "heb ei ddosbarthu",
  "p.resources.week": "Wythnos",
  "p.resources.what_the_plans_ask_for":
    "Yr hyn y mae'r cynlluniau yn gofyn amdano yn erbyn yr hyn y gall y bobl ym mhob rôl ei roi, mewn cyfwerth ag amser llawn. Cedwir archebion arfaethedig ar wahân ac ni chânt eu cyfrif byth.",
  "p.reviews.accept": "Derbyn",
  "p.reviews.accepted": "derbyniwyd",
  "p.reviews.actions": "Gweithredoedd",
  "p.reviews.advance": "Symud ymlaen",
  "p.reviews.all": "pob un",
  "p.reviews.collaborative_review": "Adolygiad cydweithredol",
  "p.reviews.consensus": "Consensws",
  "p.reviews.consensus_for_this_subject": "Consensws ar gyfer y pwnc hwn",
  "p.reviews.decline": "Gwrthod",
  "p.reviews.declined": "gwrthodwyd",
  "p.reviews.delegate": "Dirprwyo",
  "p.reviews.delegate_a_specific_item_to":
    "Dirprwyo eitem benodol i'r arbenigwr cywir. Dim ond adolygwr a dderbyniodd all gyflwyno dyfarniad, felly ni fydd gwahoddiad heb ei ateb byth yn dod yn dystiolaeth.",
  "p.reviews.due": "dyledus",
  "p.reviews.e_g_clinical_safety": "e.e. diogelwch clinigol",
  "p.reviews.expertise": "arbenigedd",
  "p.reviews.expertise_2": "Arbenigedd",
  "p.reviews.expired": "daeth i ben",
  "p.reviews.external": "allanol",
  "p.reviews.hold": "Dal",
  "p.reviews.idea": "syniad",
  "p.reviews.internal": "mewnol",
  "p.reviews.invited": "gwahoddwyd",
  "p.reviews.no_review_invitations_yet": "Dim gwahoddiadau adolygu eto.",
  "p.reviews.no_score": "dim sgôr",
  "p.reviews.person_uuid": "person:<uuid>",
  "p.reviews.plan": "cynllun",
  "p.reviews.proposal": "cynnig",
  "p.reviews.reject": "Gwrthod",
  "p.reviews.reviewer": "adolygwr",
  "p.reviews.reviewer_2": "Adolygwr",
  "p.reviews.reviews_ppm": "Adolygiadau — PPM",
  "p.reviews.scope": "cwmpas",
  "p.reviews.scope_2": "Cwmpas",
  "p.reviews.status": "statws",
  "p.reviews.status_2": "Statws",
  "p.reviews.subject": "pwnc",
  "p.reviews.subject_2": "Pwnc",
  "p.reviews.subject_pid": "pid y pwnc",
  "p.reviews.submitted": "cyflwynwyd",
  "p.reviews.submitted_outstanding_declined_exter":
    "{submitted} wedi'u cyflwyno · {outstanding} heb eu hateb · {declined} wedi'u gwrthod · {external_submitted} allanol",
  "p.reviews.uuid": "uuid",
  "p.reviews.verdict": "Dyfarniad",
  "p.reviews.withdraw": "Tynnu'n ôl",
  "p.risk.category": "Categori",
  "p.risk.concentration": "Crynodiad",
  "p.risk.escalated": "Uwchgyfeiriwyd",
  "p.risk.exposure": "Amlygiad",
  "p.risk.exposure_25_of_estate": "— amlygiad {exposure} (≥ 25% o'r ystad)",
  "p.risk.heatmap": "Map gwres",
  "p.risk.item": "Eitem",
  "p.risk.materialized": "Wedi digwydd",
  "p.risk.max_estate_max_single_risk":
    "— mwyafswm yr ystad {v}, y risg unigol fwyaf {v2}",
  "p.risk.no_open_risks": "Dim risgiau agored.",
  "p.risk.open_exposure": "Amlygiad agored",
  "p.risk.open_risks_estate_open_exposure":
    "risgiau agored · amlygiad agored yr ystad",
  "p.risk.overdue_reviews": "Adolygiadau sydd wedi mynd heibio'r dyddiad",
  "p.risk.portfolio": "Portffolio",
  "p.risk.posture_by_portfolio": "Ystum fesul portffolio",
  "p.risk.ppm": "{t} — PPM",
  "p.risk.probability_impact": "tebygolrwydd ↓ / effaith →",
  "p.risk.review_due": "(adolygiad i'w gwblhau erbyn {review_date})",
  "p.risk.risk": "Risg",
  "p.risk.top_risks": "Prif risgiau",
  "p.risk.unassigned": "(heb ei neilltuo)",
  "p.scenarios.alignment": "Aliniad",
  "p.scenarios.cap": "Cap",
  "p.scenarios.committed": "Mae {name} wedi'i ymrwymo.",
  "p.scenarios.outside_cap_row": "Costau heb eu cymharu â'r cap",
  "p.scenarios.outside_cap": "Ni chymharwyd y gost yn {currencies} â'r cap.",
  "p.scenarios.worked_out": "Amser y cyfrifo: {at}.",
  "p.scenarios.compare": "Cymharu",
  "p.scenarios.currency": "Arian cyfred",
  "p.scenarios.delta_b_a": "Delta (b − a)",
  "p.scenarios.evaluation": "Gwerthusiad",
  "p.scenarios.feasible": "Dichonadwy",
  "p.scenarios.no": "na",
  "p.scenarios.open_exposure": "Amlygiad agored",
  "p.scenarios.pick": "dewis…",
  "p.scenarios.planned": "{currency} cynlluniedig",
  "p.scenarios.scenario": "Senario",
  "p.scenarios.scenarios_ppm": "Senarios — PPM",
  "p.scenarios.status": "Statws",
  "p.scenarios.member_twice":
    "Rhowch bob eitem waith unwaith. Wedi'u henwi fwy nag unwaith: {items}.",
  "p.scenarios.work_item_pids_space_comma":
    "pids eitemau gwaith (wedi'u gwahanu gan fwlch/atalnod)",
  "p.scenarios.yes": "ie",
  "p.security.exposure": "Amlygiad",
  "p.security.item": "Eitem",
  "p.security.late_stage_items_with_no":
    "Eitemau cam hwyr heb unrhyw risg diogelwch wedi'i chofnodi",
  "p.security.no_security_risks_recorded":
    "Dim risgiau diogelwch wedi'u cofnodi.",
  "p.security.none_every_late_stage_item":
    "Dim — mae gan bob eitem cam hwyr risg diogelwch wedi'i chofnodi.",
  "p.security.open_exposure": "amlygiad agored {open_exposure}",
  "p.security.owner": "Perchennog",
  "p.security.ppm": "{t} — PPM",
  "p.security.risk": "Risg",
  "p.security.security_risk_register": "Cofrestr risgiau diogelwch",
  "p.security.status": "Statws",
  "p.signin.check_your_email_for_a":
    "Gwiriwch eich e-bost am ddolen mewngofnodi.",
  "p.signin.could_not_send_the_sign":
    "Methu anfon y ddolen mewngofnodi. Rhowch gynnig arall arni.",
  "p.signin.email": "E-bost",
  "p.signin.send_magic_link": "Anfon dolen hud",
  "p.signin.sign_in": "Mewngofnodi",
  "p.technology.as_of": "ar {as_of}",
  "p.technology.as_of_edges": "ar {as_of} · {edges} ymyl",
  "p.technology.calendar_days": "{median_lead_days} diwrnod calendr",
  "p.technology.completed_before_timing_existed_unti":
    "· {undated_completions} wedi'u cwblhau cyn i amseru fodoli (heb eu hamseru)",
  "p.technology.cross_portfolio_edges": "Ymylon traws-bortffolio",
  "p.technology.delivery_flow": "Llif darparu",
  "p.technology.dependency_risk": "Risg dibyniaeth",
  "p.technology.dependents": "Dibynwyr",
  "p.technology.edges_importing_risk_from_a":
    "Ymylon sy'n mewnforio risg o ragflaenydd coch",
  "p.technology.exposure": "Amlygiad",
  "p.technology.item": "Eitem",
  "p.technology.kind": "Math",
  "p.technology.median_lead": "Amser arweiniol canolrifol:",
  "p.technology.milestones_completed": "Cerrig milltir wedi'u cwblhau",
  "p.technology.month": "Mis",
  "p.technology.most_depended_on_single_point":
    "Y rhai y dibynnir fwyaf arnynt (ymgeiswyr pwynt methiant unigol)",
  "p.technology.no_dependencies_recorded_yet":
    "Dim dibyniaethau wedi'u cofnodi eto.",
  "p.technology.no_tech_debt_risks_recorded":
    "Dim risgiau tech_debt wedi'u cofnodi.",
  "p.technology.no_tech_tags_recorded_yet":
    "Dim tagiau `tech:*` wedi'u cofnodi eto.",
  "p.technology.no_timed_completions": "dim cwblhau amseredig",
  "p.technology.no_timed_completions_in_the":
    "Dim cwblhau amseredig yn y ffenestr.",
  "p.technology.none_all_edges_stay_within":
    "Dim — mae pob ymyl yn aros o fewn un portffolio.",
  "p.technology.none_no_red_predecessors": "Dim — dim rhagflaenwyr coch.",
  "p.technology.open_exposure": "amlygiad agored {open_exposure}",
  "p.technology.over_timed_completions":
    "dros {timed_completions} cwblhad amseredig",
  "p.technology.owner": "Perchennog",
  "p.technology.ppm": "{t} — PPM",
  "p.technology.predecessor": "Rhagflaenydd",
  "p.technology.predecessor_red": "Rhagflaenydd (coch)",
  "p.technology.ring_votes": "({ring_votes} pleidlais cylch)",
  "p.technology.risk": "Risg",
  "p.technology.status": "Statws (",
  "p.technology.status_2": "Statws",
  "p.technology.successor": "Olynydd",
  "p.technology.successor_at_risk": "Olynydd mewn perygl",
  "p.technology.technical_debt_register": "Cofrestr dyled dechnegol",
  "p.technology.technology_radar": "Radar technoleg",
  "p.verify.request_a_new_link": "Gofyn am ddolen newydd",
  "p.verify.sign_in_link": "Dolen mewngofnodi",
  "p.milestones.milestone_by_due_date_one":
    "{length} garreg filltir, yn ôl dyddiad dyledus",
  "p.milestones.milestone_by_due_date_two":
    "{length} garreg filltir, yn ôl dyddiad dyledus",
  "p.milestones.milestone_by_due_date_many":
    "{length} charreg filltir, yn ôl dyddiad dyledus",
  "p.milestones.milestone_by_due_date_other":
    "{length} carreg filltir, yn ôl dyddiad dyledus",
  "p.okrs.objective_least_progressed_first_one":
    "{length} amcan, y lleiaf datblygedig yn gyntaf",
  "p.okrs.objective_least_progressed_first_other":
    "{length} amcan, y lleiaf datblygedig yn gyntaf",
  "p.plans.pid.board.blocked_calendar_day_one":
    "wedi'i rwystro {blocked_days} diwrnod calendr",
  "p.plans.pid.board.blocked_calendar_day_two":
    "wedi'i rwystro {blocked_days} ddiwrnod calendr",
  "p.plans.pid.board.blocked_calendar_day_other":
    "wedi'i rwystro {blocked_days} diwrnod calendr",
  "p.plans.pid.calendar.holiday_one": "{length} gwyliau: {join}",
  "p.plans.pid.calendar.holiday_other": "{length} gwyliau: {join}",
  "p.plans.pid.costs.for_across_one":
    "{money} am {hoursText} ar draws {entries} cofnod.",
  "p.plans.pid.costs.for_across_two":
    "{money} am {hoursText} ar draws {entries} gofnod.",
  "p.plans.pid.costs.for_across_few":
    "{money} am {hoursText} ar draws {entries} chofnod.",
  "p.plans.pid.costs.for_across_many":
    "{money} am {hoursText} ar draws {entries} chofnod.",
  "p.plans.pid.costs.for_across_other":
    "{money} am {hoursText} ar draws {entries} cofnod.",
  "p.plans.pid.earned_value.plan_below_have_no_figures_one":
    "Nid oes ffigurau eto gan {plans_without_figures} cynllun isod (dim llinell sylfaen na dim i'w fesur) ac ni chânt eu dyfalu.",
  "p.plans.pid.earned_value.plan_below_have_no_figures_two":
    "Nid oes ffigurau eto gan {plans_without_figures} gynllun isod (dim llinell sylfaen na dim i'w fesur) ac ni chânt eu dyfalu.",
  "p.plans.pid.earned_value.plan_below_have_no_figures_few":
    "Nid oes ffigurau eto gan {plans_without_figures} chynllun isod (dim llinell sylfaen na dim i'w fesur) ac ni chânt eu dyfalu.",
  "p.plans.pid.earned_value.plan_below_have_no_figures_many":
    "Nid oes ffigurau eto gan {plans_without_figures} chynllun isod (dim llinell sylfaen na dim i'w fesur) ac ni chânt eu dyfalu.",
  "p.plans.pid.earned_value.plan_below_have_no_figures_other":
    "Nid oes ffigurau eto gan {plans_without_figures} cynllun isod (dim llinell sylfaen na dim i'w fesur) ac ni chânt eu dyfalu.",
  "p.plans.pid.flow.finished_without_ever_moving_backwar_one":
    "wedi gorffen heb symud yn ôl erioed ({rework_count} symudiad yn ôl). Darllenwch hyn ochr yn ochr â'r trwybwn: mae trwybwn cynyddol gyda chynnyrch sy'n gostwng yn waith a anfonir yn ôl ato'i hun.",
  "p.plans.pid.flow.finished_without_ever_moving_backwar_other":
    "wedi gorffen heb symud yn ôl erioed ({rework_count} symudiad yn ôl). Darllenwch hyn ochr yn ochr â'r trwybwn: mae trwybwn cynyddol gyda chynnyrch sy'n gostwng yn waith a anfonir yn ôl ato'i hun.",
  "p.plans.pid.flow.of_items_finish_within_this_one":
    "Mae {percent} o eitemau'n gorffen o fewn hyn, o {sample} eitem orffenedig",
  "p.plans.pid.flow.of_items_finish_within_this_other":
    "Mae {percent} o eitemau'n gorffen o fewn hyn, o {sample} eitem orffenedig",
  "p.plans.pid.joint_risk.risk_affect_both_the_schedule_one":
    "Mae {length} risg yn effeithio ar yr amserlen a'r gost: mae pob un yn taro unwaith ac yn gyrru'r ddau.",
  "p.plans.pid.joint_risk.risk_affect_both_the_schedule_other":
    "Mae {length} risg yn effeithio ar yr amserlen a'r gost: mae pob un yn taro unwaith ac yn gyrru'r ddau.",
  "p.plans.pid.leveling.apply_move_one": "Gweithredu {length} symudiad",
  "p.plans.pid.leveling.apply_move_other": "Gweithredu {length} symudiad",
  "p.plans.pid.leveling.business_day_one": "{delay_days} diwrnod gwaith",
  "p.plans.pid.leveling.business_day_two": "{delay_days} ddiwrnod gwaith",
  "p.plans.pid.leveling.business_day_other": "{delay_days} diwrnod gwaith",
  "p.plans.pid.leveling.other_task_would_be_pushed_one":
    "Byddai {length} dasg arall yn cael ei gwthio o ganlyniad",
  "p.plans.pid.leveling.other_task_would_be_pushed_two":
    "Byddai {length} dasg arall yn cael eu gwthio o ganlyniad",
  "p.plans.pid.leveling.other_task_would_be_pushed_many":
    "Byddai {length} thasg arall yn cael eu gwthio o ganlyniad",
  "p.plans.pid.leveling.other_task_would_be_pushed_other":
    "Byddai {length} tasg arall yn cael eu gwthio o ganlyniad",
  "p.plans.pid.onboarding.checklist_about_people_not_shown_one":
    "Nid yw {hidden} rhestr wirio am bobl yn cael ei dangos i chi.",
  "p.plans.pid.onboarding.checklist_about_people_not_shown_two":
    "Nid yw {hidden} restr wirio am bobl yn cael eu dangos i chi.",
  "p.plans.pid.onboarding.checklist_about_people_not_shown_other":
    "Nid yw {hidden} rhestr wirio am bobl yn cael eu dangos i chi.",
  "p.plans.pid.schedule_health.preset_thresholds_task_one":
    "· rhagosodiad {preset} (trothwyon: {source}) · {tasks} dasg",
  "p.plans.pid.schedule_health.preset_thresholds_task_two":
    "· rhagosodiad {preset} (trothwyon: {source}) · {tasks} dasg",
  "p.plans.pid.schedule_health.preset_thresholds_task_many":
    "· rhagosodiad {preset} (trothwyon: {source}) · {tasks} thasg",
  "p.plans.pid.schedule_health.preset_thresholds_task_other":
    "· rhagosodiad {preset} (trothwyon: {source}) · {tasks} tasg",
  "p.plans.pid.schedule_health.task_one": "{length} dasg",
  "p.plans.pid.schedule_health.task_two": "{length} dasg",
  "p.plans.pid.schedule_health.task_many": "{length} thasg",
  "p.plans.pid.schedule_health.task_other": "{length} tasg",
  "p.plans.pid.schedule_risk.chance_of_adding_business_day_one":
    "{title}: {probability_percent}% o siawns o ychwanegu {impact_days} diwrnod gwaith",
  "p.plans.pid.schedule_risk.chance_of_adding_business_day_two":
    "{title}: {probability_percent}% o siawns o ychwanegu {impact_days} ddiwrnod gwaith",
  "p.plans.pid.schedule_risk.chance_of_adding_business_day_other":
    "{title}: {probability_percent}% o siawns o ychwanegu {impact_days} diwrnod gwaith",
  "p.plans.pid.wbs.move_up": "Symud {title} i fyny",
  "p.plans.pid.wbs.move_down": "Symud {title} i lawr",
  "p.plans.pid.wbs.moved": "Symudwyd {title}.",
  "p.plans.pid.wbs.truncated":
    "Yn dangos {shown} o {total} tasg: mae'r cynllun hwn yn rhy fawr i'w restru'n llawn, felly mae'r amlinelliad isod yn anghyflawn.",
  "p.plans.pid.critical_path.too_large":
    "Mae'r cynllun hwn yn rhy fawr i'w drefnu'n llawn mewn un ateb.",
  "p.plans.pid.critical_path.show_critical_only":
    "Dangos y rhan gritigol yn unig",
  "p.plans.pid.critical_path.critical_only_notice":
    "Yn dangos y tasgau critigol a bron yn gritigol yn unig; mae gweddill y cynllun wedi'i adael allan.",
  "p.plans.pid.earned_value.names_truncated":
    "Mae'r cynllun hwn yn fawr iawn: mae'r ffigurau'n cynnwys pob tasg, ond efallai fod rhai enwau tasgau isod ar goll.",
  "p.plans.pid.wbs.could_not_move": "Methu symud y dasg: {reason}",
  "p.plans.pid.wbs.sub_task_one": "({children} is-dasg)",
  "p.plans.pid.wbs.links": "Dolenni",
  "p.plans.pid.wbs.link_one": "· {links} ddolen",
  "p.plans.pid.wbs.link_two": "· {links} ddolen",
  "p.plans.pid.wbs.link_other": "· {links} dolen",
  "p.plans.pid.wbs.sub_task_other": "({children} is-dasg)",
  "p.common.plan_search_found": "Cynlluniau a ganfuwyd: {n}",
  "p.common.plan_search_more":
    "Efallai bod mwy o gynlluniau’n cyfateb nag a ddangosir. Rhowch gynnig ar eiriau eraill.",
  "p.common.plan_list_stops":
    "Mae’r rhestr gynlluniau’n stopio ar {n}; efallai bod mwy.",
  "p.common.list_stops": "Mae'r rhestr yn stopio ar {n}. Efallai fod rhagor.",
  "p.common.list_stops_of":
    "{kind}: mae'r rhestr yn stopio ar {n}. Efallai fod rhagor.",
  "p.common.on": "ymlaen",
  "p.common.off": "i ffwrdd",
  "p.common.pre_gate": "cyn y porth",
  "p.common.role_word": "rôl",
  "p.common.person_word": "person",
  "c.NetworkDiagram.task_fallback": "tasg",
  "c.NetworkDiagram.task_summary":
    "{title}, {early_start} i {early_finish}, {total_float} diwrnod gwaith o lac",
  "c.NetworkDiagram.task_summary_critical":
    "{title}, {early_start} i {early_finish}, {total_float} diwrnod gwaith o lac, ar y llwybr critigol",
  "c.NetworkDiagram.lag_one": ", oediad o {lag_days} diwrnod gwaith",
  "c.NetworkDiagram.lag_two": ", oediad o {lag_days} ddiwrnod gwaith",
  "c.NetworkDiagram.lag_other": ", oediad o {lag_days} diwrnod gwaith",
  "c.KpiCard.direction_higher": "uwch",
  "c.KpiCard.direction_lower": "is",
  "c.CalendarMonth.legend":
    "– nid yw'n ddiwrnod gwaith   ✕ gwyliau   Absenoldeb a gofnodwyd",
  "c.CalendarMonth.legend_editable":
    " · dewiswch ddiwrnod gwaith i nodi neu glirio gwyliau",
  "c.CostRiskView.run_summary":
    "hedyn {seed} · {iterations} ailadroddiad · {distribution}",
  "c.CostRiskView.dist_pert": "PERT",
  "c.CostRiskView.dist_triangular": "Trionglog",
  "c.CostRiskView.risks_without_cost_one":
    "Nid oes meysydd cost gan {count} risg cofrestr ac nid yw'n rhan o hyn.",
  "c.CostRiskView.risks_without_cost_other":
    "Nid oes meysydd cost gan {count} risg cofrestr ac nid ydynt yn rhan o hyn.",
  "c.CumulativeFlow.hide_the_numbers": "Cuddio'r rhifau",
  "c.CumulativeFlow.show_the_numbers": "Dangos y rhifau",
  "c.CostRiskView.scope_all_one":
    "Yr holl {plans} cynllun y gallwch eu darllen",
  "c.CostRiskView.scope_all_two":
    "Yr holl {plans} gynllun y gallwch eu darllen",
  "c.CostRiskView.scope_all_few":
    "Yr holl {plans} chynllun y gallwch eu darllen",
  "c.CostRiskView.scope_all_many":
    "Yr holl {plans} chynllun y gallwch eu darllen",
  "c.CostRiskView.scope_all_other":
    "Yr holl {plans} cynllun y gallwch eu darllen",
  "c.CostRiskView.scope_this_plan": "Y cynllun hwn",
  "c.MilestoneCard.reason": "Rheswm",
  "c.MilestoneCard.reason_required_open":
    " (gofynnol: mae'r tasgau y mae'n aros amdanynt yn dal ar agor)",
  "c.MilestoneCard.reason_optional": " (dewisol)",
  "c.VarianceTable.matched_of_baselined":
    "Mae {matched} o {baseline_tasks} tasg a osodwyd ar y llinell sylfaen yn dal yn y cynllun:",
  "c.VarianceTable.slipped_pulled_on":
    "{slipped} wedi llithro, {pulled_in} wedi'u tynnu i mewn, {on_baseline} ar y llinell sylfaen{unmeasurable}.",
  "c.VarianceTable.cannot_be_measured": ", ni ellir mesur {unmeasurable}",
  "c.VarianceTable.added_removed":
    "ychwanegwyd {added} a thynnwyd {removed} ers hynny.",
  "c.VarianceTable.finish_later_one":
    "Mae diwedd y cynllun {days} diwrnod gwaith yn hwyrach na'r llinell sylfaen{note}.",
  "c.VarianceTable.finish_later_two":
    "Mae diwedd y cynllun {days} ddiwrnod gwaith yn hwyrach na'r llinell sylfaen{note}.",
  "c.VarianceTable.finish_later_other":
    "Mae diwedd y cynllun {days} diwrnod gwaith yn hwyrach na'r llinell sylfaen{note}.",
  "c.VarianceTable.finish_earlier_one":
    "Mae diwedd y cynllun {days} diwrnod gwaith yn gynharach na'r llinell sylfaen{note}.",
  "c.VarianceTable.finish_earlier_two":
    "Mae diwedd y cynllun {days} ddiwrnod gwaith yn gynharach na'r llinell sylfaen{note}.",
  "c.VarianceTable.finish_earlier_other":
    "Mae diwedd y cynllun {days} diwrnod gwaith yn gynharach na'r llinell sylfaen{note}.",
  "c.VarianceTable.check_removed":
    " (gwiriwch y tasgau a dynnwyd: nid yw dileu gwaith yn welliant)",
  "p.plans.pid.critical_path.finishes": "Yn gorffen {date}.",
  "p.plans.pid.critical_path.nothing_scheduled":
    "Nid oes dim wedi'i amserlennu eto.",
  "p.plans.pid.critical_path.calendar_label": "Calendr: {calendar}.",
  "p.plans.pid.critical_path.calendar_plan": "eiddo'r cynllun hwn",
  "p.plans.pid.critical_path.calendar_default":
    "rhagosodiad (mae pob diwrnod yn gweithio)",
  "p.plans.pid.critical_path.more_not_shown": " (rhagor heb eu dangos)",
  "p.plans.pid.critical_path.pushed_later":
    "Mae ei ragflaenwyr yn ei wthio {days} diwrnod gwaith yn hwyrach na'r bwriad.",
  "p.plans.pid.earned_value.manual_percent_banner":
    "Mae rhan o'r ffigur hwn yn seiliedig ar ganran a roddwyd gan berson, nid ar waith gorffenedig: {tasks}.",
  "p.plans.pid.earned_value.a_task": "tasg",
  "p.plans.pid.earned_value.overrun": " (gorwariant)",
  "p.plans.pid.earned_value.target_budget": "y gyllideb",
  "p.plans.pid.earned_value.target_forecast": "y rhagolwg",
  "p.plans.pid.earned_value.lights_use":
    "Mae'r goleuadau'n defnyddio {which}: {values}.",
  "p.plans.pid.earned_value.thresholds_default": "y trothwyon rhagosodedig",
  "p.plans.pid.earned_value.thresholds_deployment":
    "trothwyon y defnyddiad hwn",
  "p.plans.pid.earned_value.rollup_money":
    "Cyllideb {bac}; cynlluniedig {pv}; enillwyd {ev}; gwariwyd {ac}{unknown}.",
  "p.plans.pid.earned_value.cost_unknown_for":
    " (cost anhysbys ar gyfer {plans} cynllun)",
  "p.plans.pid.earned_value.cpi_value": "CPI {value}",
  "p.plans.pid.earned_value.cpi_not_stated":
    "heb ei nodi: mae'r gost yn anhysbys ar gyfer rhai cynlluniau",
  "p.plans.pid.earned_value.weight_points": ", {weight} pwynt",
  "p.plans.pid.critical_path.moved_line":
    "{title}: {moved}{finish}{start} diwrnod gwaith",
  "p.plans.pid.critical_path.moved_both": "dechrau a gorffen",
  "p.plans.pid.critical_path.moved_start": "dechrau",
  "p.plans.pid.critical_path.moved_finish": "gorffen",
  "p.plans.pid.critical_path.moved_finish_by": " gorffen {days}",
  "p.plans.pid.critical_path.moved_start_by": " dechrau {days}",
  "p.plans.pid.flow.overdue_one":
    "Mae {count} eitem eisoes wedi mynd heibio'r disgwyliad. Eitem sy'n heneiddio yw'r un peth ar y dudalen hon y gallwch barhau i newid ei chanlyniad.",
  "p.plans.pid.flow.overdue_other":
    "Mae {count} eitem eisoes wedi mynd heibio'r disgwyliad. Eitem sy'n heneiddio yw'r un peth ar y dudalen hon y gallwch barhau i newid ei chanlyniad.",
  "p.plans.pid.flow.classified_with": "Dosbarthwyd gyda {map}:",
  "p.plans.pid.flow.map_override": "diystyriad defnyddio",
  "p.plans.pid.flow.map_default": "y map rhagosodedig",
  "p.plans.pid.governance.proposed_not_counted":
    "arfaethedig{requested} — heb ei gyfrif",
  "p.plans.pid.governance.requested": ", y gofynnwyd amdano",
  "p.plans.pid.joint_risk.run_summary":
    "{currency} · hedyn {seed} · {iterations} ailadroddiad · {distribution} · calendr {calendar}",
  "p.plans.pid.joint_risk.dist_pert": "PERT",
  "p.plans.pid.joint_risk.dist_triangular": "Trionglog",
  "p.plans.pid.leveling.applied_one":
    "Gweithredwyd {ok} o {requested} symudiad{refused}.",
  "p.plans.pid.leveling.applied_other":
    "Gweithredwyd {ok} o {requested} symudiad{refused}.",
  "p.plans.pid.leveling.applied_refused": "; gwrthodwyd {refused}",
  "p.plans.pid.leveling.proposal_summary":
    "Calendr: {calendar} · llwyth {load}% fesul tasg · {critical} i dasgau critigol symud",
  "p.plans.pid.leveling.may": "caiff",
  "p.plans.pid.leveling.may_not": "ni chaiff",
  "p.plans.pid.onboarding.due": ", i'w gwblhau erbyn {date}",
  "p.plans.pid.schedule_risk.risks_without_schedule_one":
    "Nid oes meysydd amserlen gan {count} risg cofrestr ac nid yw'n rhan o hyn.",
  "p.plans.pid.schedule_risk.risks_without_schedule_other":
    "Nid oes meysydd amserlen gan {count} risg cofrestr ac nid ydynt yn rhan o hyn.",
  "p.resources.from_date": "o {date}",
  "p.resources.to_date": "tan {date}",
  "p.kpis.none": "Dim KPIau eto.",
  "p.kpis.none_with_status": "Dim KPIau â'r statws hwnnw eto.",
  "p.milestones.none":
    "Dim cerrig milltir eto. Ychwanegwch nhw o dudalen llywodraethu cynllun.",
  "p.milestones.none_with_status":
    "Dim cerrig milltir â'r statws hwnnw eto. Ychwanegwch nhw o dudalen llywodraethu cynllun.",
  "p.okrs.none": "Dim amcanion eto.",
  "p.okrs.none_for_period": "Dim amcanion ar gyfer {period} eto.",
  "p.me.calendar.own_set": "Mae eich calendr eich hun wedi'i osod.",
  "p.me.calendar.plan_applies":
    "Dim calendr personol: mae calendr y cynllun yn berthnasol i chi.",
  "p.me.calendar.leave_counts":
    "Mae gwyliau a gofnodwyd i chi eisoes yn cyfrif fel diwrnodau i ffwrdd.",
  "p.documents.pid.page_title": "{title} — PPM",
  "p.documents.pid.document_fallback": "Dogfen",
  "p.plans.pid.page_title": "{name} — Main X",
  "p.plans.pid.plan_fallback": "Cynllun",
  "p.plans.pid.custom_scheme": "Personol({name})",
  "p.plans.pid.calendar.own_calendar":
    "Mae gan y cynllun hwn ei galendr ei hun.",
  "p.plans.pid.calendar.no_calendar":
    "Dim calendr wedi'i osod: mae pob diwrnod yn gweithio.",
  "p.plans.pid.calendar.each_person_can_set":
    "Gall pob person hefyd osod eu calendr eu hunain (",
  "p.reviews.consensus_line":
    "sgôr cymedrig: {mean} · mwyafrif: {majority} · {state}",
  "p.reviews.no_majority": "dim mwyafrif",
  "p.reviews.everyone_answered": "mae pawb wedi ateb",
  "p.reviews.still_waiting": "yn dal i aros",
  "l.announcement_view.just_now": "eiliad yn ôl",
  "l.announcement_view.min_ago": "{minutes} munud yn ôl",
  "l.announcement_view.h_ago": "{hours} awr yn ôl",
  "l.announcement_view.calendar_days_ago": "{days} diwrnod calendr yn ôl",
  "l.announcement_view.scheduled": "amserlennwyd",
  "l.announcement_view.expired": "Daeth i ben",
  "l.api_ppm.task": "tasg {uid}",
  "l.api_ppm.the_project_calendar_comes_across":
    " Mae calendr y prosiect yn dod drosodd.",
  "l.api_tba.calendar_days": "{toFixed} diwrnod calendr",
  "l.api_tba.work_in_progress_is_growing": "Mae gwaith ar y gweill yn tyfu",
  "l.api_tba.steady_state": "Cyflwr sefydlog",
  "l.api_tba.queue_draining": "Ciw yn gwagio",
  "l.api_tba.not_enough_data": "Dim digon o ddata",
  "l.capacity_view.committed_against_a_capacity_as":
    "{committed}% wedi'i ymrwymo yn erbyn capasiti mor isel â {capacity}%",
  "l.capacity_view.committed": "{committed}% wedi'i ymrwymo",
  "l.capacity_view.to": " tan {to}",
  "l.capacity_view.over_capacity_from_asked_available":
    "dros y capasiti o {from}{v} (gofynnwyd am {demand}%, {capacity}% ar gael)",
  "l.capacity_view.capacity_undeclared":
    "dim capasiti wedi'i ddatgan ar rai diwrnodau gyda gwaith: nid dros y capasiti nac o fewn iddo",
  "l.capacity_view.over_capacity_from_asked_undeclared":
    "dros y capasiti o {from}{v} (gofynnwyd {demand}, mwy nag y gall unrhyw gapasiti fod)",
  "l.capacity_view.asked_undeclared":
    "{from}{v}: gofynnwyd {demand}, mwy nag y gall unrhyw gapasiti fod",
  "l.capacity_view.over_capacity": "dros y capasiti",
  "l.capacity_view.committing_it_would_put_them":
    "; byddai ymrwymo iddo yn eu rhoi dros eu capasiti",
  "l.capacity_view.proposed_not_counted":
    "{percent}% arfaethedig, heb ei gyfrif{v}",
  "l.capacity_view.asked_available":
    "{from}{v}: gofynnwyd am {demand}%, {capacity}% ar gael",
  "l.ceo_view.no_portfolios_to_report_on":
    "Dim portffolios i adrodd arnynt eto.",
  "l.ceo_view.portfolios_exist_but_hold_no":
    "Mae portffolios yn bodoli ond nid ydynt yn dal unrhyw gynlluniau eto.",
  "l.ceo_view.of_plans_are_red_amber":
    "Mae {red} o {n} cynllun yn goch, {amber} yn ambr, {green} yn wyrdd.",
  "c.CalendarMonth.not_a_business_day": "nid yw'n ddiwrnod gwaith",
  "c.CalendarMonth.business_day": "diwrnod gwaith",
  "c.KpiCard.that_did_not_work": "Ni weithiodd hynny",
  "c.KpiCard.could_not_load_the_history": "Methu llwytho'r hanes",
  "c.KpiCard.delete_the_kpi_its_readings":
    "Dileu'r KPI “{name}”? Cedwir ei ddarlleniadau.",
  "c.LineRange.could_not_save": "Methu cadw",
  "c.MilestoneCard.that_did_not_work": "Ni weithiodd hynny",
  "c.MilestoneCard.could_not_load_the_plan": "Methu llwytho tasgau'r cynllun",
  "c.MilestoneCard.could_not_load_the_history": "Methu llwytho'r hanes",
  "c.ObjectiveCard.that_did_not_work": "Ni weithiodd hynny",
  "c.ObjectiveCard.delete_the_objective_and_its":
    "Dileu'r amcan “{title}” a'i ganlyniadau allweddol?",
  "c.ObjectiveCard.delete_the_key_result":
    "Dileu'r canlyniad allweddol “{title}”?",
  "c.RaciMatrix.accountable_moved_from_to_a":
    "Symudwyd Atebol o {shortRef} i {shortRef2}: dim ond un sydd gan dasg.",
  "c.RiskInputs.could_not_load_the_plan": "Methu llwytho tasgau'r cynllun",
  "c.RiskInputs.could_not_save": "Methu cadw",
  "c.RiskInputs.chance": "{probability_percent}% o siawns",
  "c.RiskInputs.adds_business_days_to_a":
    "yn ychwanegu {schedule_impact_days} diwrnod gwaith at dasg",
  "c.RiskInputs.adds": "yn ychwanegu {toFixed} {cost_currency}",
  "c.RiskInputs.not_used_in_the_simulations":
    "Heb ei ddefnyddio yn yr efelychiadau",
  "l.cpm_view.cannot_meet_its_constraint_or":
    "Ni all fodloni ei gyfyngiad na'i derfyn amser: {plural} yn brin",
  "l.cpm_view.on_the_critical_path_any":
    "Ar y llwybr critigol: mae unrhyw lithriad yn symud y diwedd",
  "l.cpm_view.of_float_near_critical": "{d} o lac (bron yn gritigol)",
  "l.cpm_view.of_float": "{d} o lac",
  "l.cpm_view.baselined_to": ". Llinell sylfaen {start} i {finish}",
  "l.cpm_view.to": "{v}: {early_start} i {early_finish}. {floatLabel}{v2}",
  "l.cpm_view.has_no_duration_yet": "nid oes ganddi hyd eto",
  "l.cpm_view.has_no_start_date_and":
    "nid oes ganddi ddyddiad dechrau ac nid oes dim o'i blaen wedi'i amserlennu",
  "l.cpm_view.has_a_date_outside_the":
    "mae ganddi ddyddiad y tu allan i'r amrediad a gefnogir",
  "l.cpm_view.slipped": "Llithrodd",
  "l.cpm_view.finishes_later_than_baselined":
    "yn gorffen {d} yn hwyrach na'r llinell sylfaen",
  "l.cpm_view.pulled_in": "Wedi'i dynnu i mewn",
  "l.cpm_view.finishes_earlier_than_baselined":
    "yn gorffen {d} yn gynharach na'r llinell sylfaen",
  "l.cpm_view.on_baseline": "Ar y llinell sylfaen",
  "l.cpm_view.finishes_when_it_was_baselined":
    "yn gorffen pan gafodd ei osod ar linell sylfaen",
  "l.cpm_view.added": "Ychwanegwyd",
  "l.cpm_view.not_in_the_baseline_so":
    "nid yw yn y llinell sylfaen, felly nid oes llithriad iddi",
  "l.cpm_view.removed": "Tynnwyd",
  "l.cpm_view.was_in_the_baseline_and":
    "roedd yn y llinell sylfaen ac mae wedi mynd; cedwir ei ddyddiadau llinell sylfaen",
  "l.cpm_view.cannot_say": "Methu dweud",
  "l.cpm_view.it_had_no_schedule_when":
    "nid oedd ganddi amserlen pan osodwyd y llinell sylfaen",
  "l.cpm_view.it_has_no_schedule_now": "nid oes ganddi amserlen nawr",
  "l.document_view.version": "Fersiwn {version} — {v}",
  "l.document_view.since": "{base} ers {effective_from}",
  "l.document_view.by_version": " yn ôl fersiwn {version}",
  "l.document_view.on": "{base} ar {superseded_on}{v}",
  "l.document_view.nothing_in_force_yet": "Dim mewn grym eto",
  "l.document_view.version_in_force": "Fersiwn {in_force_today} mewn grym",
  "l.ev_view.nothing_was_planned_to_be": "ni chynlluniwyd gwneud dim eto",
  "l.ev_view.no_cost_has_been_recorded": "nid oes cost wedi'i chofnodi eto",
  "l.ev_view.the_baseline_plans_no_value":
    "nid yw'r llinell sylfaen yn cynllunio unrhyw werth",
  "l.ev_view.finish_date_unknown":
    "nid oes cofnod yn dweud pryd y gorffennwyd y gwaith",
  "l.ev_view.finished_before_baseline":
    "gorffennwyd y gwaith cyn i'r llinell sylfaen ddechrau",
  "l.ev_view.too_large": "mae'r swm yn rhy fawr i'w gyfrifo",
  "l.ev_view.not_available": "ddim ar gael",
  "l.ev_view.schedule_no_ratio": "Amserlen: dim cymhareb, {absentText}.",
  "l.ev_view.ahead_of_schedule": "Ar y blaen i'r amserlen",
  "l.ev_view.behind_schedule": "Y tu ôl i'r amserlen",
  "l.ev_view.on_schedule": "Ar amser",
  "l.ev_view.spi": "{word}: SPI {ratioText}, {gap}.",
  "l.ev_view.cost_no_ratio": "Cost: dim cymhareb, {absentText}.",
  "l.ev_view.under_budget": "O dan y gyllideb",
  "l.ev_view.over_budget": "Dros y gyllideb",
  "l.ev_view.on_budget": "O fewn y gyllideb",
  "l.ev_view.earned_schedule_no_ratio":
    "Amserlen enilledig: dim cymhareb, {absentText}.",
  "l.ev_view.by_earned_schedule_the_work":
    "Yn ôl yr amserlen enilledig mae'r gwaith {word}: mae wedi ennill mewn {days} yr hyn yr oedd y cynllun yn ei ddisgwyl ar ôl {days2} (SPI(t) {ratioText}).",
  "l.ev_view.finished_work_counts_for_its":
    "mae gwaith gorffenedig yn cyfrif am ei bwyntiau stori",
  "l.ev_view.only_finished_work_counts":
    "dim ond gwaith gorffenedig sy'n cyfrif",
  "l.ev_view.by_story_points": "yn ôl pwyntiau stori",
  "l.ev_view.counted_by_a_person_entered":
    "{length} wedi'u cyfrif yn ôl canran a roddwyd gan berson (â llaw)",
  "l.ev_view.with_no_points_carry_no":
    "Nid oes pwysau gan {length} heb bwyntiau",
  "l.ev_view.no_actual_cost_is_recorded":
    "nid oes cost gwirioneddol wedi'i chofnodi",
  "l.ev_view.the_ratio_it_divides_by":
    "nid yw'r gymhareb y mae'n ei rhannu â hi wedi'i diffinio eto",
  "l.ev_view.no_estimate_to_complete_has":
    "nid oes amcangyfrif i gwblhau wedi'i roi",
  "l.ev_view.the_budget_is_already_spent":
    "mae'r gyllideb eisoes wedi'i gwario",
  "l.ev_view.no_cost_remains": "nid oes cost yn weddill",
  "l.ev_view.against_the_money_is_already":
    "O'i gymharu â {target}: mae'r arian eisoes wedi'i wario, felly ni all unrhyw effeithlonrwydd gyflawni'r gwaith sy'n weddill o'i fewn.",
  "l.ev_view.against": "O'i gymharu â {target}: {amountAbsentText}.",
  "l.ev_view.against_the_remaining_work_must":
    "O'i gymharu â {target}: rhaid gwneud y gwaith sy'n weddill {ratioText} gwaith mor effeithlon â'r gwaith hyd yma (TCPI {ratioText2}), sy'n galw am well effeithlonrwydd.",
  "l.ev_view.against_the_remaining_work_can":
    "O'i gymharu â {target}: gellir gwneud y gwaith sy'n weddill ar {ratioText} o effeithlonrwydd cost y gwaith hyd yma (TCPI {ratioText2}).",
  "l.ev_view.earned": "{date}: enillwyd {ev_minor}",
  "l.ev_view.spent": "{date}: gwariwyd {ac_minor}",
  "l.import_view.would_create": "Byddai'n creu",
  "l.import_view.created": "Crëwyd",
  "l.import_view.and": "{verb} {plural} a {upd} {tasks_updated}{tail}.",
  "l.import_view.preview_the_import": "Rhagweld y mewnforio",
  "l.import_view.import": "Mewnforio {plural}",
  "l.kpi_view.target_or_more_red_at":
    "Targed {target_value} neu fwy; coch ar {red_value} neu lai{u}",
  "l.kpi_view.target_or_less_red_at":
    "Targed {target_value} neu lai; coch ar {red_value} neu fwy{u}",
  "l.kpi_view.no_reading_within_twice_its":
    "Dim darlleniad o fewn dwywaith ei amlder {cadence}",
  "l.kpi_view.no_reading_yet": "dim darlleniad eto",
  "l.milestone_view.there_is_no_forecast": "Nid oes rhagolwg.",
  "l.milestone_view.some_open_tasks_cannot_be":
    " (ni ellir gosod rhai tasgau agored, felly gall hyn fod yn gynnar)",
  "l.milestone_view.forecast_to_finish_after_it":
    "Rhagolwg i orffen {forecast}, {businessDays} ar ôl y dyddiad dyledus ({due}){partial}.",
  "l.milestone_view.forecast_to_finish_on_the":
    "Rhagolwg i orffen ar y dyddiad dyledus, {due}{partial}.",
  "l.milestone_view.forecast_to_finish_before_it":
    "Rhagolwg i orffen {forecast}, {businessDays} cyn y dyddiad dyledus ({due}){partial}.",
  "l.milestone_view.of_them_later": ", {later_moves} ohonynt yn ddiweddarach",
  "l.milestone_view.back_on_its_original_date":
    "yn ôl ar ei ddyddiad gwreiddiol",
  "l.milestone_view.later_than_the_original":
    "{calendarDays} yn hwyrach na'r dyddiad gwreiddiol {original_due}",
  "l.milestone_view.earlier_than_the_original":
    "{calendarDays} yn gynharach na'r dyddiad gwreiddiol {original_due}",
  "l.milestone_view.originally_due_now":
    "Dyledus yn wreiddiol {original_due}; {times}{later}; nawr {net}.",
  "l.milestone_view.on": " ar {achieved_on}",
  "l.milestone_view.achieved_every_task_it_waits":
    "Cyflawnwyd{on}: mae pob tasg y mae'n aros amdani wedi'i gwneud.",
  "l.milestone_view.reason": " Rheswm: {done_reason}",
  "l.milestone_view.marked_done": "Marciwyd yn gyflawn{on}.{why}",
  "l.milestone_view.due": "{name}: {toLowerCase}, dyledus {due}{state}",
  "l.my_work_view.this_is_already_late_for":
    "Mae hyn eisoes yn hwyr i'r cynllun ({days} ar ei hôl hi).",
  "l.my_work_view.on_the_critical_path": "Ar y llwybr critigol",
  "l.my_work_view.of_float": "{days} o lac",
  "l.okr_view.not_measured": "Heb ei fesur",
  "l.okr_view.not_measurable": "Methu mesur ({reason}).",
  "l.okr_view.of": "{current} o {target}{u}",
  "l.okr_view.confidence_not_part_of_the":
    "Hyder {confidence}% (nid yw'n rhan o'r sgôr)",
  "l.onboarding_view.give_the_date_it_takes": "Rhowch y dyddiad y daw i rym.",
  "l.onboarding_view.give_the_person_as_person":
    "Rhowch y person fel person:… (neu worker:…).",
  "l.onboarding_view.say_what_access_in_words":
    "Dywedwch pa fynediad, mewn geiriau.",
  "l.onboarding_view.choose_granted_or_revoked":
    "Dewiswch a roddwyd neu a ddiddymwyd.",
  "l.onboarding_view.give_who_is_handing_over":
    "Rhowch bwy sy'n trosglwyddo, fel person:…",
  "l.onboarding_view.give_who_takes_over_as":
    "Rhowch bwy sy'n cymryd drosodd fel person:… (neu gadewch yn wag i ryddhau'r gwaith).",
  "l.onboarding_view.hand_over_to_someone_else": "Trosglwyddo i rywun arall.",
  "l.onboarding_view.no_items": "Dim eitemau",
  "l.onboarding_view.of_done": "{done} o {total} wedi'u gwneud",
  "l.onboarding_view.skipped": "{skipped} wedi'u hepgor",
  "l.onboarding_view.overdue": "{overdue} wedi mynd heibio'r dyddiad",
  "l.onboarding_view.skipped_2": "Hepgorwyd",
  "l.onboarding_view.overdue_2": "Wedi mynd heibio'r dyddiad",
  "l.onboarding_view.nothing_is_left_open_this":
    "Nid oes dim ar ôl yn agored. Mae'r cynllun hwn yn barod i'w gau.",
  "l.onboarding_view.not_ready_to_close": "Ddim yn barod i gau: {join}.",
  "l.onboarding_view.this_person_holds_nothing_live":
    "Nid yw'r person hwn yn dal dim byw ar y cynllun hwn.",
  "l.raci_view.nobody_is_accountable": "Does neb yn atebol",
  "l.raci_view.nobody_is_responsible": "Does neb yn gyfrifol",
  "l.raci_view.more_than_one_person_is": "Mae mwy nag un person yn atebol",
  "l.raci_view.has_no_role": "{task}: nid oes rôl gan {who}",
  "l.raci_view.and": " a ",
  "l.raci_view.is": "{task}: mae {who} yn {join}",
  "l.rbs.a_booking_that_needs_several":
    "Mae archeb sydd angen sawl sgil yn cyfrif yn llawn tuag at bob un, felly mae sgiliau'n gorgyffwrdd ac nid ydynt yn adio. Nid yw'r cyflenwad na'r bobl yn hysbys ar gyfer sgiliau.",
  "l.rbs.named": "{length} wedi'u henwi",
  "l.rbs.supply_not_known": "cyflenwad heb ei wybod",
  "l.rbs.supply_fte": "cyflenwad {supply_fte} FTE",
  "l.rbs.demand_fte": "{role}: {people}, galw {demand_fte} FTE, {supply}",
  "l.scheduling_view.pass": "Llwyddo",
  "l.scheduling_view.fail": "Methu",
  "l.scheduling_view.not_computable": "Methu cyfrifo",
  "l.scheduling_view.not_enough_data": "Dim digon o ddata.",
  "l.scheduling_view.not_enough_data_2": "Dim digon o ddata: {reason}",
  "l.scheduling_view.must_pass_a_business_day":
    "Rhaid pasio: mae'n rhaid i oedi o {v} diwrnod gwaith symud y diwedd o leiaf yr un nifer",
  "l.scheduling_view.at_most": "hyd at",
  "l.scheduling_view.at_least": "o leiaf",
  "l.scheduling_view.no_figure": "Dim ffigur",
  "l.scheduling_view.finish_moved_of_business_days":
    "Symudodd oedi o {of} diwrnod gwaith y diwedd o {count} diwrnod gwaith",
  "l.scheduling_view.of": "{toFixed} ({count} o {of})",
  "l.scheduling_view.of_2": "{value}% ({count} o {of} {of_what})",
  "l.scheduling_view.passed_failed_not_computable":
    "{passed} wedi llwyddo, {failed} wedi methu, {not_computable} ni ellir eu cyfrifo",
  "l.scheduling_view.not_resolved": "Heb ei ddatrys.",
  "l.scheduling_view.it_is_on_the_critical":
    " Mae ar y llwybr critigol, felly mae diwedd y prosiect yn symud.",
  "l.scheduling_view.starts_later_finishes_instead_of":
    "Mae {pid} ({who}) yn dechrau {from_start} → {scheduled_start}, {days} yn hwyrach; yn gorffen {to_finish} yn lle {from_finish}.{crit}",
  "l.scheduling_view.to": "{from} i {to}",
  "l.scheduling_view.is_over_capacity_on":
    "Mae {who} dros y capasiti ar {span}.",
  "l.scheduling_view.is_asked_for_on_and":
    "Gofynnir i {who} am {demand}% ar {span} a gall roi {capacity}%.",
  "l.scheduling_view.no_project_finish_can_be":
    "Ni ellir cyfrifo diwedd y prosiect.",
  "l.scheduling_view.the_project_finish_stays":
    "Mae diwedd y prosiect yn aros yn {before}.",
  "l.scheduling_view.the_project_finish_moves_from":
    "Mae diwedd y prosiect yn symud o {before} i {after} ({days} yn hwyrach).",
  "l.scheduling_view.no_demand_or_supply": "Dim galw na chyflenwad",
  "l.scheduling_view.demand_fte_supply_not_known":
    "Galw {demand_fte} FTE; cyflenwad heb ei wybod",
  "l.scheduling_view.short_fte": "{abs} FTE yn brin",
  "l.scheduling_view.spare_fte": "{gap_fte} FTE dros ben",
  "l.scheduling_view.balanced": "Cytbwys",
  "l.scheduling_view.the_critical_path_finish": "diwedd y llwybr critigol",
  "l.scheduling_view.of_the_simulated_outcomes_finish":
    "Mae {pct}% o'r canlyniadau efelychiedig yn gorffen ar neu cyn {date}.",
  "l.scheduling_view.no_variation": "Dim amrywiad",
  "l.scheduling_view.no_estimate_using_the_fallback":
    "Dim amcangyfrif: defnyddio'r band wrth gefn",
  "l.scheduling_view.milestone_no_spread": "Carreg filltir: dim lledaeniad",
  "l.scheduling_view.estimated_widened_to_include_the":
    "Amcangyfrifwyd (wedi'i ehangu i gynnwys y gwerth tebygol)",
  "l.scheduling_view.estimated": "Amcangyfrifwyd",
  "l.scheduling_view.pert_favours_the_likely_value":
    "PERT (yn ffafrio'r gwerth tebygol)",
  "l.scheduling_view.of_the_simulated_outcomes_cost":
    "Mae {round}% o'r canlyniadau efelychiedig yn costio dim mwy na'r gyllideb ({budgetText}).",
  "l.scheduling_view.estimated_widened_to_include_the_2":
    "Amcangyfrifwyd (wedi'i ehangu i gynnwys y swm cynlluniedig)",
  "l.scheduling_view.stated_struck_in_of_runs":
    "nodwyd {round}%, trawodd mewn {toFixed}% o'r rhediadau",
  "l.scheduling_view.within_budget_and_on_time":
    "O fewn y gyllideb ac ar amser",
  "l.scheduling_view.within_budget_but_late": "O fewn y gyllideb ond yn hwyr",
  "l.scheduling_view.on_time_but_over_budget": "Ar amser ond dros y gyllideb",
  "l.scheduling_view.over_budget_and_late": "Dros y gyllideb ac yn hwyr",
  "l.scheduling_view.both_within_budget_and_on":
    "O fewn y gyllideb ac ar amser: {pct} (o fewn y gyllideb yn unig {pct2}; ar amser yn unig {pct3}).",
  "l.scheduling_view.a_late_finish_costs_nothing":
    "Nid yw gorffen yn hwyr yn costio dim ychwanegol yn y rhediad hwn (cost oedi fesul diwrnod gwaith yw 0).",
  "l.scheduling_view.each_business_day_late_adds":
    "Mae pob diwrnod gwaith yn hwyr yn ychwanegu {format}; nid yw gorffen yn gynnar yn ennill dim yn ôl.",
  "l.simulation_inputs.the_probability_must_be_a":
    "Rhaid i'r tebygolrwydd fod yn rhif cyfan o 0 i 100.",
  "l.simulation_inputs.name_the_task_and_the":
    "Enwch y dasg a'r diwrnodau gwaith y mae'n eu hadio, neu gadewch y ddau yn wag.",
  "l.simulation_inputs.the_business_days_a_risk":
    "Rhaid i'r diwrnodau gwaith y mae risg yn eu hychwanegu fod yn rhif cyfan o 1 i 365.",
  "l.simulation_inputs.give_the_cost_and_its":
    "Rhowch y gost a'i harian cyfred gyda'i gilydd, neu gadewch y ddau yn wag.",
  "l.simulation_inputs.the_cost_must_be_an":
    "Rhaid i'r gost fod yn swm uwch na sero.",
  "l.simulation_inputs.the_currency_must_be_a":
    "Rhaid i'r arian cyfred fod yn god 3 llythyren, er enghraifft EUR, JPY neu GBP.",
  "l.simulation_inputs.a_risk_that_changes_the":
    "Mae risg sy'n newid yr amserlen neu'r gost angen tebygolrwydd.",
  "l.simulation_inputs.amounts_must_be_numbers_zero":
    "Rhaid i symiau fod yn rhifau, sero neu fwy.",
  "l.simulation_inputs.the_low_amount_cannot_be":
    "Ni all y swm isel fod yn uwch na'r swm cynlluniedig.",
  "l.simulation_inputs.the_high_amount_cannot_be":
    "Ni all y swm uchel fod yn is na'r swm cynlluniedig.",
  "l.simulation_inputs.business_days_must_be_whole":
    "Rhaid i ddiwrnodau gwaith fod yn rhifau cyfan o 0 i 3650.",
  "l.simulation_inputs.give_the_task_a_duration":
    "Rhowch hyd i'r dasg yn gyntaf: dyna ei gwerth tebygol.",
  "l.simulation_inputs.optimistic_cannot_be_above_the":
    "Ni all optimistaidd fod yn uwch na'r hyd tebygol ({likely}).",
  "l.simulation_inputs.pessimistic_cannot_be_below_the":
    "Ni all pesimistaidd fod yn is na'r hyd tebygol ({likely}).",
  "l.simulation_inputs.no_range_the_simulation_uses":
    "Dim amrediad: mae'r efelychiad yn defnyddio'i fand wrth gefn",
  "l.simulation_inputs.to": "{fmt} i {fmt2}",
  "l.wbs.restricted_item": "Eitem gyfyngedig",
  "l.whatif_view.choose_a_task": "Dewiswch dasg.",
  "l.whatif_view.give_the_new_start_date": "Rhowch y dyddiad dechrau newydd.",
  "l.whatif_view.duration_must_be_a_whole":
    "Rhaid i'r hyd fod yn nifer cyfan o ddiwrnodau gwaith o 0 i 3650.",
  "l.whatif_view.choose_a_constraint": "Dewiswch gyfyngiad.",
  "l.whatif_view.a_constraint_needs_a_date": "Mae cyfyngiad angen dyddiad.",
  "l.whatif_view.a_hard_constraint_needs_a":
    "Mae cyfyngiad caled angen rheswm.",
  "l.whatif_view.choose_both_tasks": "Dewiswch y ddwy dasg.",
  "l.whatif_view.a_task_cannot_depend_on": "Ni all tasg ddibynnu arni ei hun.",
  "l.whatif_view.lag_must_be_a_whole":
    "Rhaid i'r oediad fod yn nifer cyfan o ddiwrnodau gwaith (mae negyddol yn flaenoriaeth).",
  "l.whatif_view.choose_a_link": "Dewiswch ddolen.",
  "l.whatif_view.start_on": "Dechrau “{name}” ar {start_date}",
  "l.whatif_view.make_a_milestone": "Gwneud “{name}” yn garreg filltir",
  "l.whatif_view.for": "{constraint_kind} {constraint_date} ar gyfer “{name}”",
  "l.whatif_view.clear_the_constraint_on": "Clirio'r cyfyngiad ar “{name}”",
  "l.whatif_view.lag": ", oediad {lag_days}",
  "l.whatif_view.follows": "Mae “{name}” yn dilyn “{name2}” ({toUpperCase}{v})",
  "l.whatif_view.remove_the_link": "Tynnu'r ddolen {slice}",
  "l.whatif_view.the_plan_has_no_finish":
    "Nid oes dyddiad gorffen gan y cynllun eto.",
  "l.whatif_view.the_finish_stays": "Mae'r diwedd yn aros yn {after}.",
  "l.whatif_view.the_finish_becomes": "Daw'r diwedd yn {after}.",
  "l.whatif_view.the_plan_no_longer_has":
    "Nid oes dyddiad gorffen gan y cynllun mwyach (roedd yn {before}).",
  "l.whatif_view.the_finish_moves_from_to":
    "Mae'r diwedd yn symud o {before} i {after}.",
  "l.whatif_view.cost_impact_is_finance_data":
    "Data cyllid yw'r effaith ar gost, felly nid yw'n cael ei ddangos i chi.",
  "l.whatif_view.no_task_with_work_has":
    "Nid oes gan unrhyw dasg â gwaith gyfradd, felly nid oes cost i'w chymharu.",
  "l.work_view.work_must_be_a_number":
    "Rhaid i'r gwaith fod yn nifer o oriau uwchlaw sero.",
  "l.work_view.duration_must_be_a_whole":
    "Rhaid i'r hyd fod yn nifer cyfan o ddiwrnodau gwaith o 1 i 3650.",
  "l.work_view.units_must_be_a_whole":
    "Rhaid i unedau fod yn ganran gyfan o ddiwrnod o 1 i 1000.",
  "l.work_view.give_the_units_too": "Rhowch yr unedau hefyd.",
  "l.work_view.business_days_at_is":
    "{duration_days} diwrnod gwaith ar {units_percent}% yw {hoursText}",
  "l.work_view.the_duration_was_worked_out": "Cyfrifwyd y hyd.",
  "l.work_view.the_share_of_the_day": "Cyfrifwyd cyfran y diwrnod.",
  "l.work_view.the_work_was_worked_out": "Cyfrifwyd y gwaith.",
  "l.work_view.rounded_the_three_do_not":
    " Talgrynnwyd: nid yw'r tri yn cyfateb i'r funud.",
  "l.work_view.capacity_not_checked_the_task":
    "Heb wirio'r capasiti: nid oes gan y dasg unrhyw ddyddiadau eto.",
  "l.work_view.capacity_undeclared":
    "Nid oes capasiti wedi'i ddatgan ar gyfer rhai o'r diwrnodau hyn, felly nid yw hyn dros gapasiti'r person nac o fewn iddo.",
  "l.work_view.within_the_person_s_capacity": "O fewn capasiti'r person.",
  "l.work_view.give_1_to_40_whole":
    "Rhowch 1 i 40 canran gyfan, wedi'u gwahanu gan atalnodau.",
  "l.work_view.the_percentages_add_up_to":
    "Mae'r canrannau'n adio i {sum}, nid 100.",
  "p.home.main_x_plans": "Main X · Cynlluniau",
  "p.announcements.could_not_load_the_announcements":
    "Methu llwytho'r cyhoeddiadau",
  "p.announcements.could_not_publish": "Methu cyhoeddi",
  "p.announcements.could_not_retract": "Methu tynnu'n ôl",
  "p.auditor.auditor_ppm": "Archwilydd — PPM",
  "p.automations.could_not_load_automations": "Methu llwytho'r awtomeiddio",
  "p.automations.rule_saved_it_fires_from":
    "Cadwyd y rheol — mae'n tanio o'r symudiad nesaf sy'n cyfateb",
  "p.automations.could_not_save_the_rule": "Methu cadw'r rheol",
  "p.automations.that_action_was_refused": "Gwrthodwyd y weithred honno",
  "p.automations.capped_at_run_again_for":
    " (cyfyngwyd i {cap} — rhedwch eto ar gyfer y gweddill)",
  "p.automations.swept_fired_already_claimed":
    "Sgubwyd: tanio {fired}, {skipped_already_claimed} eisoes wedi'u hawlio{v}",
  "p.automations.the_sweep_failed": "Methodd y sgubo",
  "p.board.board_ppm": "Bwrdd — PPM",
  "p.calendar.calendar_ppm": "Calendr — PPM",
  "p.ceo.could_not_load": "Methu llwytho",
  "p.compliance.compliance_ppm": "Cydymffurfiaeth — PPM",
  "p.cost_rates.could_not_load_the_rate": "Methu llwytho'r tablau cyfraddau",
  "p.cost_rates.rate_table_added": "Ychwanegwyd y tabl cyfraddau.",
  "p.cost_rates.could_not_add_the_table": "Methu ychwanegu'r tabl",
  "p.cost_rates.give_a_date_and_an":
    "Rhowch ddyddiad a chyfradd yr awr o sero neu fwy.",
  "p.cost_rates.rate_added": "Ychwanegwyd y gyfradd.",
  "p.cost_rates.could_not_add_the_rate": "Methu ychwanegu'r gyfradd",
  "p.cost_risk.could_not_run_the_simulation": "Methu rhedeg yr efelychiad",
  "p.documents.could_not_load_the_documents": "Methu llwytho'r dogfennau",
  "p.documents.could_not_create_the_document": "Methu creu'r ddogfen",
  "p.documents.pid.could_not_load_the_document": "Methu llwytho'r ddogfen",
  "p.documents.pid.that_did_not_work": "Ni weithiodd hynny",
  "p.documents.pid.enter_the_approver_s_id":
    "Rhowch ID y cymeradwywr (ID person, nid chi eich hun).",
  "p.documents.pid.sent_for_review": "Anfonwyd i'w adolygu.",
  "p.documents.pid.needs_changes": "Angen newidiadau",
  "p.documents.pid.approved": "Cymeradwywyd.",
  "p.documents.pid.sent_back_to_draft": "Anfonwyd yn ôl i fod yn ddrafft.",
  "p.documents.pid.in_force_from_today": "Mewn grym o heddiw.",
  "p.documents.pid.next_draft_started": "Dechreuwyd y drafft nesaf.",
  "p.documents.pid.could_not_look_that_up": "Methu edrych hynny i fyny",
  "p.engineering.engineering_ppm": "Peirianneg — PPM",
  "p.executive.executive_ppm": "Gweithredol — PPM",
  "p.financials.financials_ppm": "Cyllid — PPM",
  "p.gantt.gantt_main_x": "Gantt — Main X",
  "p.gantt.calendar_failed":
    "Nid oedd modd llwytho'r calendr gwaith, felly nid yw diwrnodau heb waith wedi'u lliwio.",
  "p.kpis.could_not_load_the_kpis": "Methu llwytho'r KPIau",
  "p.kpis.could_not_define_the_kpi": "Methu diffinio'r KPI",
  "p.lifecycle.could_not_load_the_funnel": "Methu llwytho'r twndis",
  "p.me.could_not_load_your_tasks": "Methu llwytho eich tasgau",
  "p.me.calendar.could_not_load_your_calendar": "Methu llwytho eich calendr",
  "p.me.calendar.could_not_save": "Methu cadw",
  "p.me.calendar.could_not_remove": "Methu tynnu",
  "p.milestones.could_not_load_the_milestones":
    "Methu llwytho'r cerrig milltir",
  "p.objectives.create_failed": "methodd y creu",
  "p.objectives.alignment_failed": "methodd yr aliniad",
  "p.okrs.could_not_load_the_okrs": "Methu llwytho'r OKRau",
  "p.okrs.could_not_create_the_objective": "Methu creu'r amcan",
  "p.plans.plans_main_x": "Cynlluniau — Main X",
  "p.plans.pid.main_x": "{v} — Main X",
  "p.plans.pid.board.pt": " · {points}pt",
  "p.plans.pid.board.board_ppm": "Bwrdd — PPM",
  "p.plans.pid.calendar.could_not_load_the_calendar": "Methu llwytho'r calendr",
  "p.plans.pid.calendar.could_not_save": "Methu cadw",
  "p.plans.pid.cost_risk.could_not_run_the_simulation":
    "Methu rhedeg yr efelychiad",
  "p.plans.pid.costs.could_not_load_the_costs": "Methu llwytho'r costau",
  "p.plans.pid.costs.choose_a_task": "Dewiswch dasg.",
  "p.plans.pid.costs.the_amount_must_be_above":
    "Rhaid i'r swm fod yn uwch na sero.",
  "p.plans.pid.costs.the_currency_must_be_a":
    "Rhaid i'r arian cyfred fod yn god 3 llythyren, er enghraifft EUR, JPY neu GBP.",
  "p.money.currency_hint": "er enghraifft EUR, JPY neu GBP",
  "p.money.amount_or_currency":
    "Rhowch y swm fel rhif, er enghraifft {example}, a'r arian cyfred fel cod 3 llythyren, er enghraifft EUR, JPY neu GBP.",
  "p.plans.pid.costs.expense_added": "Ychwanegwyd y gost.",
  "p.plans.pid.costs.could_not_add_the_expense": "Methu ychwanegu'r gost",
  "p.plans.pid.costs.could_not_record": "Methu cofnodi",
  "p.plans.pid.critical_path.could_not_load_the_baselines":
    "Methu llwytho'r llinellau sylfaen",
  "p.plans.pid.critical_path.could_not_take_the_baseline":
    "Methu cymryd y llinell sylfaen",
  "p.plans.pid.critical_path.could_not_load_the_schedule":
    "Methu llwytho'r amserlen",
  "p.plans.pid.critical_path.could_not_save_the_estimate":
    "Methu cadw'r amcangyfrif",
  "p.plans.pid.critical_path.could_not_save": "Methu cadw",
  "p.plans.pid.earned_value.could_not_load_earned_value":
    "Methu llwytho gwerth enilledig",
  "p.plans.pid.earned_value.could_not_save": "Methu cadw",
  "p.plans.pid.earned_value.could_not_record": "Methu cofnodi",
  "p.plans.pid.edit.edit_case_main_x": "Golygu'r cynllun — Main X",
  "p.plans.pid.flow.could_not_load_flow_data": "Methu llwytho data llif.",
  "p.plans.pid.handover.handover_is_about_people_so":
    "Mae trosglwyddo'n ymwneud â phobl, felly mae angen y caniatâd i reoli pobl.",
  "p.plans.pid.handover.could_not_preview": "Methu rhagweld",
  "p.plans.pid.handover.what_this_person_holds_changed":
    "Newidiodd yr hyn y mae'r person hwn yn ei ddal ers y rhagolwg, felly ni newidiwyd dim. Rhagwelwch eto, yna ymrwymwch.",
  "p.plans.pid.handover.could_not_commit": "Methu ymrwymo",
  "p.plans.pid.handover.discarded_nothing_was_changed":
    "Taflwyd. Ni newidiwyd dim.",
  "p.plans.pid.import.choose_the_file_first": "Dewiswch y ffeil yn gyntaf.",
  "p.plans.pid.import.the_import_did_not_work": "Ni weithiodd y mewnforio",
  "p.plans.pid.joint_risk.could_not_run_the_simulation":
    "Methu rhedeg yr efelychiad",
  "p.plans.pid.leveling.could_not_propose_a_leveling": "Methu cynnig lefelu",
  "p.plans.pid.leveling.could_not_apply_the_moves":
    "Methu gweithredu'r symudiadau",
  "p.plans.pid.onboarding.could_not_load": "Methu llwytho",
  "p.plans.pid.onboarding.could_not_open_the_checklist":
    "Methu agor y rhestr wirio",
  "p.plans.pid.onboarding.checklist_started": "Dechreuwyd y rhestr wirio.",
  "p.plans.pid.onboarding.could_not_start": "Methu dechrau",
  "p.plans.pid.onboarding.could_not_save": "Methu cadw",
  "p.plans.pid.onboarding.checklist_completed": "Cwblhawyd y rhestr wirio.",
  "p.plans.pid.onboarding.could_not_complete": "Methu cwblhau",
  "p.plans.pid.onboarding.say_why_you_are_cancelling":
    "Dywedwch pam eich bod yn canslo.",
  "p.plans.pid.onboarding.checklist_cancelled": "Canslwyd y rhestr wirio.",
  "p.plans.pid.onboarding.could_not_cancel": "Methu canslo",
  "p.plans.pid.onboarding.could_not_record": "Methu cofnodi",
  "p.plans.pid.raci.could_not_load_who_does":
    "Methu llwytho pwy sy'n gwneud beth",
  "p.plans.pid.raci.could_not_save": "Methu cadw",
  "p.plans.pid.raci.use_a_person_or_worker":
    "Defnyddiwch gyfeirnod person: neu worker: gydag UUID.",
  "p.plans.pid.schedule_health.could_not_run_the_schedule":
    "Methu rhedeg gwiriadau iechyd yr amserlen",
  "p.plans.pid.schedule_risk.could_not_run_the_simulation":
    "Methu rhedeg yr efelychiad",
  "p.plans.pid.wbs.could_not_load_the_tasks": "Methu llwytho'r tasgau",
  "p.plans.pid.wbs.link_counts_failed":
    "Nid oedd modd llwytho faint o ddolenni sydd gan bob tasg, felly ni ddangosir cyfrifon.",
  "p.plans.pid.what_if.could_not_load_the_plan": "Methu llwytho'r cynllun",
  "p.plans.pid.what_if.at_most_edits_at_a":
    "Hyd at {MAX_EDITS} golygiad ar y tro.",
  "p.plans.pid.what_if.edit_staged_preview_to_see":
    "Golygiad wedi'i lwyfannu. Rhagwelwch i weld beth mae'n ei wneud.",
  "p.plans.pid.what_if.discarded_nothing_was_changed":
    "Taflwyd. Ni newidiwyd dim.",
  "p.plans.pid.what_if.could_not_preview": "Methu rhagweld",
  "p.plans.pid.what_if.the_plan_changed_since_this":
    "Newidiodd y cynllun ers y rhagolwg hwn, felly ni weithredwyd dim. Rhagwelwch eto, yna ymrwymwch.",
  "p.plans.pid.what_if.could_not_commit": "Methu ymrwymo",
  "p.plans.pid.what_if.to": "{early_start} i {early_finish}",
  "p.plans.pid.what_if.not_scheduled": "heb ei amserlennu",
  "p.plans.pid.work.could_not_load_the_plan": "Methu llwytho'r cynllun",
  "p.plans.pid.work.could_not_load_the_work": "Methu llwytho'r proffil gwaith",
  "p.plans.pid.work.could_not_save": "Methu cadw",
  "p.plans.pid.work.contour_saved": "Cadwyd y cyfuchlin.",
  "p.plans.merge.merge_plans_ppm": "Uno cynlluniau — PPM",
  "p.plans.new.new_case_main_x": "Cynllun newydd — Main X",
  "p.prioritization.could_not_load_the_queue": "Methu llwytho'r ciw",
  "p.prioritization.could_not_load_the_score": "Methu llwytho'r sgôr",
  "p.proposals.duplicate_check_failed": "methodd y gwiriad dyblygu",
  "p.regulator.regulator_ppm": "Rheoleiddiwr — PPM",
  "p.reports.save_failed": "methodd y cadw",
  "p.reports.run_failed": "methodd y rhediad",
  "p.resources.could_not_load_the_resource": "Methu llwytho'r cynllun adnoddau",
  "p.resources.rbs.could_not_load_resources": "Methu llwytho adnoddau",
  "p.reviews.could_not_load_reviews": "Methu llwytho adolygiadau",
  "p.reviews.invitation_sent": "Anfonwyd y gwahoddiad",
  "p.reviews.could_not_delegate": "Methu dirprwyo",
  "p.reviews.score_0_100_leave_blank": "Sgôr 0–100 (gadewch yn wag am ddim)",
  "p.reviews.score_must_be_between_0": "Rhaid i'r sgôr fod rhwng 0 a 100",
  "p.reviews.that_action_was_refused": "Gwrthodwyd y weithred honno",
  "p.reviews.could_not_load_consensus": "Methu llwytho'r consensws",
  "p.risk.risk_ppm": "Risg — PPM",
  "p.scenarios.evaluate_failed": "methodd y gwerthuso",
  "p.security.security_ppm": "Diogelwch — PPM",
  "p.technology.technology_ppm": "Technoleg — PPM",
  "p.tour.tour_main_x_plans": "Taith · Cynlluniau Main X",
  "p.verify.this_sign_in_link_is":
    "Mae tocyn ar goll o'r ddolen mewngofnodi hon.",
  "p.verify.we_could_not_reach_the":
    "Methwyd cyrraedd y gwasanaeth mewngofnodi. Rhowch gynnig arall arni ymhen munud.",
  "p.verify.this_sign_in_link_is_2":
    "Mae'r ddolen mewngofnodi hon yn annilys neu wedi dod i ben.",
  "l.ceo_view.gate_review": "Adolygiad porth",
  "l.ceo_view.scenario_committed": "Ymrwymwyd i'r senario",
  "l.ceo_view.proposal": "Cynnig",
  "l.ceo_view.plans_merged": "Cynlluniau wedi'u huno",
  "c.CumulativeFlow.in_review": "Dan adolygiad",
  "c.CumulativeFlow.in_progress": "Ar y gweill",
  "c.CumulativeFlow.todo": "I'w wneud",
  "l.document_view.draft": "Drafft",
  "l.document_view.in_review": "Dan adolygiad",
  "l.document_view.approved_not_yet_in_force":
    "Cymeradwywyd, ddim mewn grym eto",
  "l.document_view.replaced": "Disodlwyd",
  "l.document_view.send_for_review": "Anfon i'w adolygu",
  "l.document_view.approve": "Cymeradwyo",
  "l.document_view.bring_into_force_today": "Dod â hi i rym heddiw",
  "l.document_view.start_the_next_draft": "Dechrau'r drafft nesaf",
  "l.document_view.waiting_for_the_approver": "Yn aros am y cymeradwywr",
  "l.document_view.approved": "Cymeradwywyd",
  "l.document_view.change_this_document": "Newid y ddogfen hon",
  "l.document_view.someone_else_approves_it_you":
    "Mae rhywun arall yn ei gymeradwyo: ni allwch gymeradwyo eich dogfen eich hun.",
  "l.document_view.only_the_person_asked_can":
    "Dim ond y person y gofynnwyd iddo all benderfynu.",
  "l.document_view.it_comes_into_force_today":
    "Daw i rym heddiw ac mae'n disodli'r fersiwn sydd mewn grym ar hyn o bryd.",
  "l.document_view.the_next_draft_starts_as":
    "Mae'r drafft nesaf yn dechrau fel copi o'r testun diweddaraf.",
  "l.ev_view.on_track": "ar y trywydd iawn",
  "l.ev_view.off_plan": "oddi ar y cynllun",
  "l.ev_view.not_yet_known": "ddim yn hysbys eto",
  "l.glossary.schedule_performance_index_work_done":
    "Mynegai perfformiad amserlen: gwaith a wnaed o'i gymharu â'r gwaith a gynlluniwyd erbyn hyn. Mae uwchlaw 1.00 ar y blaen i'r cynllun.",
  "l.glossary.cost_performance_index_value_of":
    "Mynegai perfformiad cost: gwerth y gwaith a wnaed o'i gymharu â'r hyn a gostiodd. Mae uwchlaw 1.00 yn golygu o dan y gyllideb.",
  "l.glossary.schedule_index_by_time_how":
    "Mynegai amserlen yn ôl amser: pa mor bell ar hyd y cynllun ydym o ran amser, sy'n aros yn wir hyd yn oed pan fydd prosiect yn gorffen yn hwyr.",
  "l.glossary.earned_value_the_budget_for":
    "Gwerth enilledig: y gyllideb ar gyfer y gwaith a gwblhawyd mewn gwirionedd.",
  "l.glossary.planned_value_the_budget_for":
    "Gwerth cynlluniedig: y gyllideb ar gyfer y gwaith a ddylai fod wedi gorffen erbyn hyn.",
  "l.glossary.actual_cost_what_has_really":
    "Cost gwirioneddol: yr hyn a wariwyd mewn gwirionedd.",
  "l.glossary.estimate_at_completion_the_expected":
    "Amcangyfrif wrth gwblhau: y gost derfynol ddisgwyliedig.",
  "l.glossary.estimate_to_complete_what_is":
    "Amcangyfrif i gwblhau: yr hyn y disgwylir ei wario o hyd.",
  "l.glossary.variance_at_completion_the_expected":
    "Amrywiant ar gwblhau: y gost derfynol ddisgwyliedig yn erbyn y gyllideb.",
  "l.glossary.red_amber_or_green_a": "Coch, ambr neu wyrdd: golau statws.",
  "l.glossary.responsible_accountable_consulted_in":
    "Cyfrifol, Atebol, Ymgynghorwyd, Hysbyswyd: pwy sy'n gwneud y gwaith, pwy sy'n ei gymeradwyo, pwy a ofynnir a phwy a hysbysir.",
  "l.glossary.a_way_of_weighting_the":
    "Ffordd o roi mwy o bwys ar yr amcangyfrif tebygol nag ar yr achosion gorau a gwaethaf.",
  "l.glossary.key_performance_indicator_a_measure":
    "Dangosydd perfformiad allweddol: mesur a olrheinir dros amser yn erbyn targed.",
  "l.glossary.key_performance_indicators_measures_":
    "Dangosyddion perfformiad allweddol: mesurau a olrheinir dros amser yn erbyn targed.",
  "l.glossary.objective_and_key_results_a":
    "Amcan a chanlyniadau allweddol: nod gydag ychydig o ganlyniadau mesuradwy.",
  "l.glossary.objectives_and_key_results_goals":
    "Amcanion a chanlyniadau allweddol: nodau gydag ychydig o ganlyniadau mesuradwy.",
  "l.import_view.jira_csv_export": "Jira (allforio CSV)",
  "l.import_view.asana_csv_export": "Asana (allforio CSV)",
  "l.import_view.microsoft_project_xml_file": "Microsoft Project (ffeil XML)",
  "l.import_view.columns_not_imported": "Colofnau heb eu mewnforio",
  "l.import_view.rows_skipped": "Rhesi a hepgorwyd",
  "l.import_view.links_not_imported": "Dolenni heb eu mewnforio",
  "l.import_view.parents_not_used": "Rhieni heb eu defnyddio",
  "l.import_view.dates_not_understood": "Dyddiadau heb eu deall",
  "l.import_view.tasks_skipped_or_shortened":
    "Tasgau a hepgorwyd neu â theitl wedi'i fyrhau",
  "l.import_view.durations_changed": "Hydoedd wedi'u trosi neu eu talgrynnu",
  "l.import_view.baselines_not_imported": "Llinellau sylfaen heb eu mewnforio",
  "l.import_view.fields_shortened": "Meysydd a fyrhawyd",
  "l.import_view.status_notes": "Nodiadau statws",
  "l.import_view.resources_not_matched_to_people":
    "Adnoddau heb eu paru â phobl",
  "l.import_view.costs_not_imported": "Costau heb eu mewnforio",
  "l.import_view.schedules_not_imported": "Amserlenni heb eu mewnforio",
  "l.import_view.constraints_not_imported": "Cyfyngiadau heb eu mewnforio",
  "l.import_view.calendar_notes": "Nodiadau calendr",
  "l.kpi_view.improving": "Yn gwella",
  "l.kpi_view.getting_worse": "Gwaethygu",
  "l.kpi_view.no_change": "Dim newid",
  "l.milestone_view.on_track": "Ar y trywydd iawn",
  "l.milestone_view.at_risk": "Mewn perygl",
  "l.milestone_view.forecast_late": "Rhagolwg hwyr",
  "l.milestone_view.no_forecast": "Dim rhagolwg",
  "l.milestone_view.it_is_not_linked_to":
    "Nid yw wedi'i gysylltu ag unrhyw dasg, felly nid oes dim i'w ragweld ohono.",
  "l.milestone_view.its_open_tasks_have_no":
    "Nid oes gan ei thasgau agored unrhyw ddyddiadau y gall yr amserlen eu gosod (rhowch hyd a dyddiad dechrau neu ragflaenydd iddynt).",
  "l.milestone_view.the_plan_s_dependencies_contain":
    "Mae dibyniaethau'r cynllun yn cynnwys cylch, felly ni ellir gwneud unrhyw ragolwg.",
  "l.okr_view.not_measurable_the_start_and":
    "Methu mesur: mae'r dechrau a'r targed yr un fath, felly nid oes pellter i'w deithio.",
  "l.okr_view.not_measurable_a_maintain_key":
    "Methu mesur: mae canlyniad allweddol cynnal angen band goddefiant.",
  "l.okr_view.wrong_way":
    "Methu mesur: mae'r dechrau a'r targed yn mynd yn groes i'r cyfeiriad a ddewiswyd (cynyddu neu leihau).",
  "l.okr_view.not_measurable_the_numbers_are":
    "Methu mesur: mae'r rhifau'n rhy fawr i'w sgorio.",
  "l.onboarding_view.someone_joins_this_plan":
    "Mae rhywun yn ymuno â'r cynllun hwn",
  "l.onboarding_view.someone_leaves_this_plan":
    "Mae rhywun yn gadael y cynllun hwn",
  "l.onboarding_view.take_this_plan_in": "Cymryd y cynllun hwn i mewn",
  "l.onboarding_view.close_this_plan_out": "Cau'r cynllun hwn",
  "l.onboarding_view.booking": "Archeb",
  "l.onboarding.executive": "Gweithredol",
  "l.onboarding.outcomes_and_exposure_across_the":
    "Canlyniadau ac amlygiad ar draws yr ystad gyfan, nid unrhyw un cynllun.",
  "l.onboarding.read_the_executive_summary": "Darllen y crynodeb gweithredol",
  "l.onboarding.health_decisions_benefits_realized_a":
    "Iechyd, penderfyniadau, buddion a wireddwyd, ac aliniad strategol mewn un olwg.",
  "l.onboarding.open_the_at_a_glance": "Agor y dangosfwrdd cipolwg",
  "l.onboarding.the_whole_estate_s_rag":
    "Statws RAG yr ystad gyfan a thorri amserlen ar unwaith.",
  "l.onboarding.review_the_board_pack": "Adolygu'r pecyn bwrdd",
  "l.onboarding.the_pack_a_board_meeting":
    "Y pecyn y byddai cyfarfod bwrdd yn ei gael mewn gwirionedd: buddsoddiadau a thueddiadau.",
  "l.onboarding.check_budget_variance_and_exposure":
    "Gwirio amrywiant cyllideb ac amlygiad",
  "l.onboarding.where_spend_is_diverging_from":
    "Lle mae gwariant yn gwyro oddi wrth y cynllun, fesul arian cyfred — ni chaiff arian cyfred byth ei adio at ei gilydd.",
  "l.onboarding.compare_two_candidate_portfolios":
    "Cymharu dau bortffolio ymgeisiol",
  "l.onboarding.what_if_scenarios_side_by":
    "Senarios rhedeg-os ochr yn ochr, cyn ymrwymo cyllid i'r naill neu'r llall.",
  "l.onboarding.see_what_s_ranked_highest":
    "Gweld beth sydd â'r safle uchaf, a pham",
  "l.onboarding.the_smart_score_queue_every":
    "Ciw'r Sgôr Clyfar — mae pob sgôr yn dangos y dystiolaeth y tu ôl iddo, neu'n dweud nad oes ganddo ddim.",
  "l.onboarding.pmo_portfolio_manager": "PMO / rheolwr portffolio",
  "l.onboarding.intake_governance_and_the_schedule":
    "Derbyn, llywodraethu, a'r amserlen ar draws pob cynllun.",
  "l.onboarding.open_the_intake_pipeline": "Agor y biblinell dderbyn",
  "l.onboarding.every_proposal_s_stage_from":
    "Cam pob cynnig, o ddrafft hyd at gymeradwyo.",
  "l.onboarding.register_a_plan": "Cofrestru cynllun",
  "l.onboarding.the_first_plan_you_create":
    "Y cynllun cyntaf y byddwch yn ei greu yw ffordd dda o weld siâp y llwyth cyfan.",
  "l.onboarding.browse_the_plan_registry": "Pori'r gofrestr cynlluniau",
  "l.onboarding.one_recursive_collection_kind_is":
    "Un casgliad ailadroddus — label yw `kind`, nid giât.",
  "l.onboarding.open_a_plan_s_governance": "Agor tab llywodraethu cynllun",
  "l.onboarding.gate_reviews_risks_and_budget":
    "Adolygiadau porth, risgiau a llinellau cyllideb ar gyfer y cynllun hwnnw.",
  "l.onboarding.look_at_the_cross_plan": "Edrych ar yr amserlen drawsgynllun",
  "l.onboarding.dependencies_the_critical_path_and":
    "Dibyniaethau, y llwybr critigol, ac unrhyw olynydd sy'n llithro.",
  "l.onboarding.check_the_risk_register": "Gwirio'r gofrestr risgiau",
  "l.onboarding.everything_open_or_mitigating_ranked":
    "Popeth sy'n agored neu'n cael ei liniaru, wedi'i restru yn ôl amlygiad.",
  "l.onboarding.review_the_compliance_register":
    "Adolygu'r gofrestr cydymffurfiaeth",
  "l.onboarding.standing_findings_across_the_estate":
    "Canfyddiadau parhaol ar draws yr ystad, nid dim ond un cynllun.",
  "l.onboarding.run_a_saved_report": "Rhedeg adroddiad wedi'i gadw",
  "l.onboarding.a_filter_field_projection_saved":
    "Hidlydd + dewis meysydd wedi'u cadw i'w hailddefnyddio, a'u rhedeg ar gais.",
  "l.onboarding.resource_manager": "Rheolwr adnoddau",
  "l.onboarding.who_is_allocated_where_and":
    "Pwy sydd wedi'i neilltuo ble, a sut mae darpariaeth yn llifo mewn gwirionedd.",
  "l.onboarding.check_the_capacity_rollup": "Gwirio crynodeb y capasiti",
  "l.onboarding.who_is_over_allocated_this":
    "Pwy sydd wedi'i or-neilltuo yn y ffenestr hon, wedi'u hadio ar draws pob cynllun y maent arno.",
  "l.onboarding.open_a_plan_s_task": "Agor bwrdd tasgau cynllun",
  "l.onboarding.the_kanban_board_that_task":
    "Y bwrdd Kanban y mae gwaith lefel tasg yn symud drwyddo mewn gwirionedd.",
  "l.onboarding.read_that_plan_s_flow": "Darllen ffigurau llif y cynllun hwnnw",
  "l.onboarding.cycle_time_lead_time_and":
    "Amser beicio, amser arweiniol ac effeithlonrwydd llif — wedi'u deillio o hanes y bwrdd ei hun.",
  "l.onboarding.scan_blocked_items_and_the":
    "Sganio eitemau a rwystrwyd a'r gymysgedd ddarparu",
  "l.onboarding.what_s_stuck_the_moscow":
    "Beth sy'n sownd, y gymysgedd MoSCoW, a'r calendr cerrig milltir mewn un olwg.",
  "l.onboarding.look_at_the_milestone_calendar":
    "Edrych ar y calendr cerrig milltir",
  "l.onboarding.every_milestone_across_every_plan":
    "Pob carreg filltir ar draws pob cynllun, gan gynnwys dyddiadau dyledus.",
  "l.onboarding.see_what_automations_are_configured":
    "Gweld pa awtomeiddio sydd wedi'i ffurfweddu",
  "l.onboarding.what_fires_on_a_field":
    "Beth sy'n tanio pan fydd maes yn newid, a beth mae'n ei wneud pan fydd yn gwneud hynny.",
  "l.onboarding.open_collaborative_reviews": "Agor adolygiadau cydweithredol",
  "l.onboarding.where_a_plan_gets_a":
    "Lle mae cynllun yn cael ail farn cyn gwneud penderfyniad arno.",
  "l.raci_view.responsible": "Cyfrifol",
  "l.raci_view.accountable": "Atebol",
  "l.raci_view.consulted": "Ymgynghorwyd",
  "l.raci_view.informed": "Hysbyswyd",
  "l.raci_view.does_the_work": "yn gwneud y gwaith",
  "l.raci_view.answers_for_it_and_signs":
    "yn ateb drosti ac yn ei chymeradwyo (un fesul tasg)",
  "l.raci_view.is_asked_before": "gofynnir iddo o'r blaen",
  "l.raci_view.is_told_after": "hysbysir ar ôl",
  "l.scheduling_view.no_schedule_baseline_has_been":
    "Nid oes llinell sylfaen amserlen wedi'i chymryd ar gyfer y cynllun hwn.",
  "l.scheduling_view.nothing_was_baselined_to_finish":
    "Ni osodwyd llinell sylfaen i ddim orffen erbyn dyddiad y statws.",
  "l.scheduling_view.the_plan_s_dependencies_contain":
    "Mae dibyniaethau'r cynllun yn cynnwys cylch.",
  "l.scheduling_view.there_are_no_incomplete_tasks":
    "Nid oes tasgau anghyflawn i'w mesur.",
  "l.scheduling_view.there_are_no_relationships_between":
    "Nid oes perthnasoedd rhwng tasgau i'w mesur.",
  "l.scheduling_view.no_incomplete_task_has_dates":
    "Nid oes gan unrhyw dasg anghyflawn ddyddiadau y gall yr amserlen eu gosod.",
  "l.scheduling_view.no_incomplete_task_has_a":
    "Nid oes gan unrhyw dasg anghyflawn hyd.",
  "l.scheduling_view.the_plan_has_no_tasks": "Nid oes tasgau gan y cynllun.",
  "l.scheduling_view.there_is_no_critical_task":
    "Nid oes tasg critigol i'w phrofi.",
  "l.scheduling_view.no_path_remains_to_measure":
    "Nid oes unrhyw lwybr ar ôl i'w fesur.",
  "l.scheduling_view.every_task_involved_has_already":
    "Mae pob tasg dan sylw eisoes wedi dechrau, felly ni all yr un symud.",
  "l.scheduling_view.the_tasks_involved_are_critical":
    "Mae'r tasgau dan sylw yn gritigol; byddai symud un yn symud y diwedd. Caniatewch dasgau critigol i weld y gost honno.",
  "l.scheduling_view.delaying_a_task_enough_would":
    "Byddai gohirio tasg ddigon yn torri'r amserlen (llithriad negyddol neu ddiwedd diweddarach).",
  "l.scheduling_view.a_task_involved_has_a":
    "Mae gan dasg dan sylw gyfyngiad caled ac ni ellir ei symud.",
  "l.scheduling_view.the_schedule_would_not_let":
    "Ni fyddai'r amserlen yn gadael i'r dasg ddechrau'n hwyrach.",
  "l.scheduling_view.the_search_stopped_at_its":
    "Stopiodd y chwiliad yn ei derfyn cyn datrys hyn.",
  "l.scheduling_view.no_probability": "dim tebygolrwydd",
  "l.scheduling_view.no_task_named": "dim tasg wedi'i henwi",
  "l.scheduling_view.no_impact_in_business_days":
    "dim effaith mewn diwrnodau gwaith",
  "l.scheduling_view.the_risk_is_not_open": "nid yw'r risg yn agored",
  "l.scheduling_view.its_task_is_not_on": "nid yw ei thasg ar yr amserlen",
  "l.scheduling_view.the_plan_has_no_budget":
    "nid oes llinell gyllideb gan y cynllun yn ei arian cyfred",
  "l.whatif_view.move_a_task_set_its": "Symud tasg (gosod ei dechrau)",
  "l.whatif_view.change_a_task_s_duration": "Newid hyd tasg",
  "l.whatif_view.change_a_task_s_constraint": "Newid cyfyngiad tasg",
  "l.whatif_view.add_a_link": "Ychwanegu dolen",
  "l.whatif_view.remove_a_link": "Tynnu dolen",
  "l.whatif_view.must_start_on_hard": "Rhaid dechrau ar (caled)",
  "l.whatif_view.must_finish_on_hard": "Rhaid gorffen ar (caled)",
  "l.work_view.fixed_units": "Unedau sefydlog",
  "l.work_view.fixed_duration": "Hyd sefydlog",
  "l.work_view.fixed_work": "Gwaith sefydlog",
  "l.work_view.changing_the_work_changes_how":
    "Mae newid y gwaith yn newid pa mor hir y mae'n ei gymryd; mae cyfran y diwrnod yn aros yr un fath.",
  "l.work_view.changing_the_work_changes_the":
    "Mae newid y gwaith yn newid cyfran y diwrnod; mae'r hyd yn aros yr un fath.",
  "l.work_view.changing_the_duration_or_the":
    "Mae newid y hyd neu gyfran y diwrnod yn newid y llall; mae'r gwaith yn aros yr un fath.",
  "l.work_view.flat_the_same_each_day": "Gwastad: yr un faint bob dydd",
  "l.work_view.front_loaded_more_at_the":
    "Wedi'i lwytho tua'r dechrau: mwy ar y dechrau",
  "l.work_view.back_loaded_more_at_the":
    "Wedi'i lwytho tua'r diwedd: mwy ar y diwedd",
  "l.work_view.bell_most_in_the_middle": "Cloch: y rhan fwyaf yn y canol",
  "l.work_view.turtle_ramps_up_holds_ramps":
    "Crwban: yn codi, yn dal, yn gostwng",
  "l.work_view.custom_percentages": "Canrannau personol",
  "l.work_view.has_no_dates_yet": "nid oes ganddi ddyddiadau eto",
  "l.work_view.has_no_business_day_to":
    "nid oes diwrnod gwaith iddi ddisgyn arno",
  "l.work_view.has_a_contour_that_gives":
    "mae ganddi gyfuchlin nad yw'n rhoi pwysau iddi",
  "l.work_view.no_rate_applies": "nid oes cyfradd yn berthnasol",
  "l.work_view.no_rate_applied_on_some":
    "ni chymhwyswyd cyfradd ar rai diwrnodau",
  "l.work_view.has_nobody_assigned": "nid oes neb wedi'i neilltuo",
  "p._layout_svelte.reviews": "Adolygiadau",
  "p._layout_svelte.automations": "Awtomeiddio",
  "p._layout_svelte.goals_okrs": "Nodau (OKRau)",
  "p._layout_svelte.onboarding": "Ymsefydlu",
  "p.ceo.red": "Coch",
  "p.ceo.amber": "Ambr",
  "p.ceo.green": "Gwyrdd",
  "p.display.saved_on_this_device": "Cadwyd ar y ddyfais hon.",
  "p.display.saved_to_your_account_so":
    "Cadwyd i'ch cyfrif, felly mae'n eich dilyn i borwyr eraill.",
  "p.display.could_not_save_to_your":
    "Methu cadw i'ch cyfrif ar hyn o bryd; mae'n cael ei gadw ar y ddyfais hon.",
  "p.me.today": "Heddiw",
  "p.me.this_week": "Yr wythnos hon",
  "p.me.later": "Yn ddiweddarach",
  "p.me.no_due_date": "Dim dyddiad dyledus",
  "p.plans.pid.leveling": "Lefelu",
  "p.plans.pid.cost_and_schedule_risk": "Risg cost ac amserlen",
  "p.common.business_day_one": "{n} diwrnod gwaith",
  "p.common.business_day_two": "{n} ddiwrnod gwaith",
  "p.common.business_day_other": "{n} diwrnod gwaith",
  "p.common.calendar_day_one": "{n} diwrnod calendr",
  "p.common.calendar_day_two": "{n} ddiwrnod calendr",
  "p.common.calendar_day_other": "{n} diwrnod calendr",
  "l.milestone_view.rescheduled_one": "aildrefnwyd {count} waith",
  "l.milestone_view.rescheduled_two": "aildrefnwyd {count} waith",
  "l.milestone_view.rescheduled_other": "aildrefnwyd {count} gwaith",
  "l.milestone_view.open_of_linked_one":
    "{open_tasks} o {linked_tasks} dasg yn dal ar agor",
  "l.milestone_view.open_of_linked_two":
    "{open_tasks} o {linked_tasks} dasg yn dal ar agor",
  "l.milestone_view.open_of_linked_many":
    "{open_tasks} o {linked_tasks} thasg yn dal ar agor",
  "l.milestone_view.open_of_linked_other":
    "{open_tasks} o {linked_tasks} tasg yn dal ar agor",
  "l.cpm_view.restricted_one":
    "Mae {n} ddibyniaeth ar gynllun na allwch ei weld wedi'i gadael allan o'r dyddiadau hyn.",
  "l.cpm_view.restricted_two":
    "Mae {n} ddibyniaeth ar gynllun na allwch ei weld wedi'u gadael allan o'r dyddiadau hyn.",
  "l.cpm_view.restricted_other":
    "Mae {n} dibyniaeth ar gynllun na allwch ei weld wedi'u gadael allan o'r dyddiadau hyn.",
  "l.cpm_view.monday": "Dydd Llun",
  "l.cpm_view.tuesday": "Dydd Mawrth",
  "l.cpm_view.wednesday": "Dydd Mercher",
  "l.cpm_view.thursday": "Dydd Iau",
  "l.cpm_view.friday": "Dydd Gwener",
  "l.cpm_view.saturday": "Dydd Sadwrn",
  "l.cpm_view.sunday": "Dydd Sul",
  "l.ev_view.gap_more":
    "{money} yn fwy o werth wedi'i ennill na'r cynllun erbyn hyn",
  "l.ev_view.gap_less":
    "{money} yn llai o werth wedi'i ennill na'r cynllun erbyn hyn",
  "l.ev_view.cost_line_less":
    "{word}: CPI {ratio}, {money} yn llai wedi'i wario na'r gwaith a enillwyd.",
  "l.ev_view.cost_line_more":
    "{word}: CPI {ratio}, {money} yn fwy wedi'i wario na'r gwaith a enillwyd.",
  "l.ev_view.tasks_counted_one":
    "Cyfrifwyd {count} dasg, wedi'u pwysoli {weighting}; {how}",
  "l.ev_view.tasks_counted_two":
    "Cyfrifwyd {count} dasg, wedi'u pwysoli {weighting}; {how}",
  "l.ev_view.tasks_counted_many":
    "Cyfrifwyd {count} thasg, wedi'u pwysoli {weighting}; {how}",
  "l.ev_view.tasks_counted_other":
    "Cyfrifwyd {count} tasg, wedi'u pwysoli {weighting}; {how}",
  "l.ev_view.equally": "yn gyfartal",
  "l.onboarding_view.would_move_one": "Byddai {n} eitem yn symud i {to}.",
  "l.onboarding_view.would_move_other": "Byddai {n} eitem yn symud i {to}.",
  "l.onboarding_view.would_release_one":
    "Byddai {n} eitem yn cael ei rhyddhau: tasgau a risgiau heb eu neilltuo, archebion a rolau wedi'u tynnu.",
  "l.onboarding_view.would_release_other":
    "Byddai {n} eitem yn cael eu rhyddhau: tasgau a risgiau heb eu neilltuo, archebion a rolau wedi'u tynnu.",
  "l.whatif_view.set_duration_one":
    "Gosod “{name}” i {duration_days} diwrnod gwaith",
  "l.whatif_view.set_duration_two":
    "Gosod “{name}” i {duration_days} ddiwrnod gwaith",
  "l.whatif_view.set_duration_other":
    "Gosod “{name}” i {duration_days} diwrnod gwaith",
  "l.work_view.over_capacity_one":
    "Dros y capasiti am {days_over} diwrnod calendr ({from} i {to}): mae hyn yn gofyn am fwy nag y gall y person ei roi.",
  "l.work_view.over_capacity_two":
    "Dros y capasiti am {days_over} ddiwrnod calendr ({from} i {to}): mae hyn yn gofyn am fwy nag y gall y person ei roi.",
  "l.work_view.over_capacity_other":
    "Dros y capasiti am {days_over} diwrnod calendr ({from} i {to}): mae hyn yn gofyn am fwy nag y gall y person ei roi.",
  "p.plans.pid.handover.done_one":
    "Wedi'i wneud: trosglwyddwyd a chofnodwyd {count} eitem.",
  "p.plans.pid.handover.done_other":
    "Wedi'i wneud: trosglwyddwyd a chofnodwyd {count} eitem.",
  "p.plans.pid.what_if.committed_one": "Ymrwymwyd: cofnodwyd {count} newid.",
  "p.plans.pid.what_if.committed_other": "Ymrwymwyd: cofnodwyd {count} newid.",
  "l.import_view.mspdi_hint":
    "Yn Microsoft Project defnyddiwch Ffeil → Cadw Fel → Fformat XML. Ni ellir darllen ffeil .mpp.",
  "c.CalendarMonth.january": "Ionawr",
  "c.CalendarMonth.february": "Chwefror",
  "c.CalendarMonth.march": "Mawrth",
  "c.CalendarMonth.april": "Ebrill",
  "c.CalendarMonth.may": "Mai",
  "c.CalendarMonth.june": "Mehefin",
  "c.CalendarMonth.july": "Gorffennaf",
  "c.CalendarMonth.august": "Awst",
  "c.CalendarMonth.september": "Medi",
  "c.CalendarMonth.october": "Hydref",
  "c.CalendarMonth.november": "Tachwedd",
  "c.CalendarMonth.december": "Rhagfyr",
  "c.LilyGanttTable.schedule": "Amserlen",
  "c.LilyKanbanTable.board": "Bwrdd",
  "l.announcement_view.yesterday": "ddoe",
  "c.CalendarMonth.holiday_state": "gwyliau",
  "c.CalendarMonth.absent_state": "absennol",
  "l.ev_view.word_ahead": "ar y blaen",
  "l.ev_view.word_behind": "ar ei hôl hi",
  "l.ev_view.slipping": "yn llithro",
  "l.import_view.task_one": "{n} dasg",
  "l.import_view.task_two": "{n} dasg",
  "l.import_view.task_many": "{n} thasg",
  "l.import_view.task_other": "{n} tasg",
  "l.import_view.dependency_one": "{n} ddibyniaeth",
  "l.import_view.dependency_two": "{n} ddibyniaeth",
  "l.import_view.dependency_other": "{n} dibyniaeth",
  "l.import_view.word_update": "diweddaru",
  "l.import_view.word_updated": "diweddarwyd",
  "l.import_view.in_the_file":
    "Yn y ffeil: {tasks}; {links}. Nid yw’r cynllun yn bodoli eto, felly daw’r adroddiad llawn gyda’r mewnforio.",
  "l.rbs.headcount_one": "{headcount} person",
  "l.rbs.headcount_two": "{headcount} berson",
  "l.rbs.headcount_few": "{headcount} pherson",
  "l.rbs.headcount_many": "{headcount} pherson",
  "l.rbs.headcount_other": "{headcount} person",
  "l.scheduling_view.exactly": "yn union",
  "l.scheduling_view.strength_strong": "cryf",
  "l.scheduling_view.strength_moderate": "cymedrol",
  "l.scheduling_view.strength_weak": "gwan",
  "l.simulation_inputs.planned_word": "cynlluniedig",
  "p.plans.pid.board.unassigned": "heb ei neilltuo",
  "p.plans.pid.costs.recorded_one":
    "Cofnodwyd {recorded} cofnod amser; roedd {already_recorded} eisoes wedi'u cofnodi; nid oes cyfradd gan {length}.",
  "p.plans.pid.costs.recorded_two":
    "Cofnodwyd {recorded} gofnod amser; roedd {already_recorded} eisoes wedi'u cofnodi; nid oes cyfradd gan {length}.",
  "p.plans.pid.costs.recorded_few":
    "Cofnodwyd {recorded} chofnod amser; roedd {already_recorded} eisoes wedi'u cofnodi; nid oes cyfradd gan {length}.",
  "p.plans.pid.costs.recorded_many":
    "Cofnodwyd {recorded} chofnod amser; roedd {already_recorded} eisoes wedi'u cofnodi; nid oes cyfradd gan {length}.",
  "p.plans.pid.costs.too_large":
    "Heb eu cofnodi, gan fod y gost yn rhy fawr: {n}.",
  "p.plans.pid.costs.recorded_other":
    "Cofnodwyd {recorded} cofnod amser; roedd {already_recorded} eisoes wedi'u cofnodi; nid oes cyfradd gan {length}.",
  "c.CostRiskView.histogram_label":
    "Histogram o gost {currency} efelychiedig, gyda P50, P80, P90 a'r gyllideb wedi'u marcio",
  "c.CumulativeFlow.chart_label":
    "Llif cronnus dros {days} diwrnod calendr, gan gyrraedd uchafswm o {peak} tasg",
  "c.CumulativeFlow.grouped":
    "Mae gan y cynllun hwn fwy o gyflyrau nag sydd o liwiau yn y siart, felly mae band yn cynnwys pob cyflwr o'r un ystyr. Mae'r rhifau'n dangos pob cyflwr.",
  "p.plans.pid.onboarding.owner_of": "Perchennog {title}",
  "p.plans.pid.onboarding.due_date_of": "Dyddiad dyledus {title}",
  "p.plans.pid.onboarding.why_skip_title": "Pam hepgor {title}",
  "p.plans.pid.what_if.remove_edit": "Tynnu golygiad {n}",
  "c.LilyGanttTable.cell_active": "{name}: {start} i {end}{ends}",
  "c.LilyGanttTable.ends_here": " (yn gorffen yma)",
  "c.LilyGanttTable.cell_not_scheduled": "{name}: heb ei amserlennu",
  "l.simulation_inputs.range_business_days":
    "{optimistic} / {likely} / {pessimistic} diwrnod gwaith (optimistaidd / tebygol / pesimistaidd)",
  "l.enum.task_status.todo": "I'w wneud",
  "l.enum.task_status.in_progress": "Ar y gweill",
  "l.enum.task_status.in_review": "Dan adolygiad",
  "l.enum.task_status.done": "Wedi'i wneud",
  "l.enum.task_status.blocked": "Wedi'i rwystro",
  "l.enum.kind.Portfolio": "Portffolio",
  "l.enum.kind.Project": "Prosiect",
  "l.enum.kind.Product": "Cynnyrch",
  "l.enum.kind.Program": "Rhaglen",
  "l.enum.kind.Practice": "Ymarfer",
  "l.enum.kind.Process": "Proses",
  "l.enum.kind.Purpose": "Diben",
  "l.enum.kind.Pathway": "Llwybr",
  "l.enum.kind.Proposal": "Cynnig",
  "l.enum.plan_status.Proposed": "Arfaethedig",
  "l.enum.plan_status.Active": "Gweithredol",
  "l.enum.plan_status.OnHold": "Wedi'i ohirio",
  "l.enum.plan_status.Completed": "Wedi'i gwblhau",
  "l.enum.plan_status.Cancelled": "Wedi'i ganslo",
  "l.enum.collection.portfolios": "portffolios",
  "l.enum.collection.projects": "prosiectau",
  "l.enum.collection.products": "cynhyrchion",
  "l.enum.collection.programs": "rhaglenni",
  "l.enum.collection.practices": "arferion",
  "l.enum.collection.processes": "prosesau",
  "l.enum.collection.purposes": "dibenion",
  "l.enum.collection.pathways": "llwybrau",
  "l.enum.proposal_status.draft": "drafft",
  "l.enum.proposal_status.submitted": "cyflwynwyd",
  "l.enum.proposal_status.in_review": "dan adolygiad",
  "l.enum.proposal_status.approved": "cymeradwywyd",
  "l.enum.proposal_status.rejected": "gwrthodwyd",
  "l.enum.proposal_status.promoted": "dyrchafwyd",
  "l.enum.band.high": "uchel",
  "l.enum.band.medium": "canolig",
  "l.enum.band.low": "isel",
  "l.enum.band.unscored": "heb ei sgorio",
  "l.enum.api.unauthorized":
    "Nid ydych wedi mewngofnodi, neu mae eich sesiwn wedi dod i ben.",
  "l.enum.api.forbidden": "Nid oes gennych ganiatâd i wneud hynny.",
  "l.enum.api.not_found": "Heb ei ganfod.",
  "l.enum.api.internal_error":
    "Gwall mewnol ar y gweinydd. Rhowch gynnig arall arni.",
  "l.enum.api.rate_limited":
    "Gormod o geisiadau. Arhoswch eiliad a rhowch gynnig arall arni.",
  "l.enum.api.http_status": "Gwall HTTP {status}",
  "p.error.not_found": "Nid yw'r dudalen honno'n bodoli.",
  "p.error.not_allowed": "Ni chaniateir i chi weld y dudalen honno.",
  "p.error.went_wrong": "Aeth rhywbeth o'i le. Rhowch gynnig arall arni.",
  "p.error.title": "Gwall {status} — PPM",
  "p.error.back": "Yn ôl i'r dechrau",
  "p.issues.issues_ppm": "Cofrestr materion — PPM",
  "p.issues.issues": "Cofrestr materion",
  "p.issues.intro":
    "Mater yw rhywbeth sydd eisoes wedi digwydd ac sydd angen ei reoli; risg yw rhywbeth a allai ddigwydd. Y mwyaf difrifol yn gyntaf, yna'r hynaf. Mae oedran mewn diwrnodau calendr ers codi'r mater.",
  "p.issues.could_not_load": "Methu llwytho'r materion",
  "p.issues.by_severity": "Materion yn ôl difrifoldeb",
  "p.issues.overdue_count": "Wedi mynd heibio'r dyddiad",
  "p.issues.oldest_open":
    "Yr hynaf sydd ar agor: {title} ({days} diwrnod calendr)",
  "p.issues.show": "Dangos",
  "p.issues.all_statuses": "Pob statws",
  "p.issues.open_only": "Agored ac ar y gweill yn unig",
  "p.issues.severity_filter": "Difrifoldeb",
  "p.issues.all_severities": "Pob difrifoldeb",
  "p.issues.older_than": "O leiaf cymaint â hyn o ddiwrnodau calendr oed",
  "p.issues.none": "Dim materion wedi'u cofnodi.",
  "p.issues.none_match": "Nid oes unrhyw faterion yn cyfateb.",
  "p.issues.loading": "Yn llwytho…",
  "p.issues.count_one": "{n} mater, y mwyaf difrifol yn gyntaf",
  "p.issues.count_two": "{n} fater, y mwyaf difrifol yn gyntaf",
  "p.issues.count_other": "{n} mater, y mwyaf difrifol yn gyntaf",
  "p.issues.truncated":
    "Yn dangos y {n} cyntaf; cyfyngwch yr hidlyddion i weld y gweddill.",
  "p.issues.title_col": "Mater",
  "p.issues.kind_col": "Math",
  "p.issues.severity_col": "Difrifoldeb",
  "p.issues.status_col": "Statws",
  "p.issues.owner_col": "Perchennog",
  "p.issues.age_col": "Oedran (diwrnodau calendr)",
  "p.issues.due_col": "Dyledus",
  "p.issues.overdue_flag": "Wedi mynd heibio'r dyddiad",
  "p.issues.no_owner": "Dim perchennog",
  "p.issues.no_due": "Dim dyddiad dyledus",
  "p.issues.plan_link": "Agor materion y cynllun",
  "p.issues.plan_issues_link": "Materion",
  "p.plan_issues.title_ppm": "Materion y cynllun — PPM",
  "p.plan_issues.title": "Materion y cynllun",
  "p.plan_issues.intro":
    "Y materion a godwyd ar y cynllun hwn, y mwyaf difrifol yn gyntaf. Mater yw rhywbeth sydd eisoes wedi digwydd; risg yw rhywbeth a allai ddigwydd. Codwch fater, golygwch un, neu codwch un o risg sydd wedi digwydd.",
  "p.plan_issues.back": "Yn ôl i'r cynllun",
  "p.plan_issues.register_link": "Materion ar draws pob cynllun",
  "p.plan_issues.could_not_load": "Methu llwytho materion y cynllun",
  "p.plan_issues.could_not_save": "Methu cadw'r mater",
  "p.plan_issues.counts":
    "{total} i gyd, {open} ar agor neu ar y gweill, {overdue} wedi mynd heibio'r dyddiad",
  "p.plan_issues.actions_col": "Gweithredoedd",
  "p.plan_issues.edit": "Golygu",
  "p.plan_issues.raise_heading": "Codi mater",
  "p.plan_issues.edit_heading": "Golygu'r mater",
  "p.plan_issues.f_title": "Teitl",
  "p.plan_issues.f_description": "Disgrifiad",
  "p.plan_issues.f_owner": "Perchennog (cyfeirnod person: neu worker:)",
  "p.plan_issues.f_raised_on": "Codwyd ar (gadewch yn wag am heddiw)",
  "p.plan_issues.f_resolution": "Datrysiad (sydd ei angen i gau'r mater)",
  "p.plan_issues.raise": "Codi mater",
  "p.plan_issues.save": "Cadw'r newidiadau",
  "p.plan_issues.cancel_edit": "Canslo'r golygu",
  "p.plan_issues.raised": "Codwyd y mater.",
  "p.plan_issues.saved": "Cadwyd y mater.",
  "p.plan_issues.problem_title_required": "Rhowch deitl i'r mater.",
  "p.plan_issues.problem_resolution_required":
    "Mae angen datrysiad ar fater caeedig: dywedwch sut y cafodd ei setlo.",
  "p.plan_issues.problem_due_before_raised":
    "Ni all y dyddiad dyledus fod cyn y diwrnod y codwyd y mater.",
  "p.plan_issues.from_risk_heading": "Codi mater o risg",
  "p.plan_issues.from_risk_intro":
    "Ar gyfer risg sydd wedi digwydd. Mae'r mater yn cymryd teitl, disgrifiad a pherchennog y risg, a difrifoldeb o'i amlygiad; ni chaiff y risg ei hun ei newid. Gall risg gael un mater agored ar y tro.",
  "p.plan_issues.f_risk": "Risg",
  "p.plan_issues.choose_risk": "Dewiswch risg",
  "p.plan_issues.raise_from_risk": "Codi mater o'r risg hon",
  "p.plan_issues.raised_from_risk": "Codwyd y mater o'r risg.",
  "l.enum.severity.low": "isel",
  "l.enum.severity.med": "canolig",
  "l.enum.severity.high": "uchel",
  "l.enum.severity.critical": "critigol",
  "l.enum.issue_status.open": "agored",
  "l.enum.issue_status.in_progress": "ar y gweill",
  "l.enum.issue_status.resolved": "wedi'i ddatrys",
  "l.enum.issue_status.closed": "wedi'i gau",
  "l.enum.issue_kind.bug": "nam",
  "l.enum.issue_kind.risk": "risg",
  "l.enum.issue_kind.blocker": "rhwystr",
  "l.enum.issue_kind.question": "cwestiwn",
  "l.enum.issue_kind.improvement": "gwelliant",
  "l.enum.issue_kind.concern": "pryder",
  "p.signin.oidc_idle":
    "Cawsoch eich allgofnodi am eich bod wedi bod yn anweithgar am sbel. Mewngofnodwch eto.",
  "p.plans.pid.board.only_first_tasks":
    "Mae gan y cynllun hwn {total} tasg; mae'r bwrdd yn dangos y {shown} cyntaf. Cyfyngwch yn ôl cydran, neu darllenwch y gweddill drwy'r API.",
  "p.plan_modules.title": "Offer ar y cynllun hwn",
  "p.plan_modules.title_ppm": "Offer ar y cynllun hwn — PPM",
  "p.plan_modules.back": "← Yn ôl i'r cynllun",
  "p.plan_modules.intro":
    "Dewiswch pa offer y mae'r cynllun hwn yn eu dangos. Mae offeryn sydd wedi'i ddiffodd wedi'i guddio o dudalen y cynllun, ac mae ei dudalennau'n ateb “heb ei ganfod”. Nid oes dim yn cael ei ddileu: mae troi offeryn ymlaen eto yn dangos yr hyn yr oedd yn ei ddal.",
  "p.plan_modules.source_plan":
    "Mae gan y cynllun hwn ei ddewis ei hun o offer.",
  "p.plan_modules.source_default":
    "Mae'r cynllun hwn yn defnyddio offer diofyn y gosodiad.",
  "p.plan_modules.legend": "Offer y mae'r cynllun hwn yn eu dangos",
  "p.plan_modules.module_tasks": "Tasgau, y bwrdd a dadansoddi'r amserlen",
  "p.plan_modules.module_time": "Cofnodi amser",
  "p.plan_modules.module_risks": "Risgiau a materion",
  "p.plan_modules.module_financials": "Cyllidebau, costau a gwerth a enillwyd",
  "p.plan_modules.module_milestones": "Cerrig milltir, yr amserlen a'r calendr",
  "p.plan_modules.module_governance": "Llywodraethu, pyrth a cheisiadau newid",
  "p.plan_modules.module_roadmap": "Map ffordd cyhoeddus y cynnyrch",
  "p.plan_modules.none_chosen":
    "Heb ddewis offeryn, mae tudalen y cynllun yn dangos ei gofnod a dim offer.",
  "p.plan_modules.save": "Cadw'r offer",
  "p.plan_modules.presets_heading": "Dewisiadau parod",
  "p.plan_modules.personal_is":
    "Y set bersonol, ar gyfer gwaith un person: {names}.",
  "p.plan_modules.use_personal": "Defnyddio'r set bersonol",
  "p.plan_modules.default_is": "Diofyn y gosodiad: {names}.",
  "p.plan_modules.use_default": "Dilyn diofyn y gosodiad",
  "p.plan_modules.no_tools": "dim offer",
  "p.plan_modules.unchanged":
    "Dim i'w gadw: mae'r cynllun hwn eisoes yn dilyn y diofyn, sef y dewis hwn.",
  "p.plan_modules.saved": "Wedi'i gadw.",
  "p.plan_modules.could_not_load": "Nid oedd modd llwytho offer y cynllun hwn.",
  "p.plan_modules.could_not_save": "Ni chafodd y newid ei gadw.",
  "p.canvas.title": "Cynfasau strategaeth",
  "p.canvas.title_ppm": "Cynfasau strategaeth — PPM",
  "p.canvas.intro":
    "Bwrdd un dudalen o flychau yw cynfas, fel Cynfas Lean neu ddadansoddiad SWOT. Gall eitem arno ddod yn syniad, yn amcan neu, ar gynfas cynllun, yn risg.",
  "p.canvas.plan_title": "Cynfasau ar y cynllun hwn",
  "p.canvas.plan_title_ppm": "Cynfasau ar y cynllun hwn — PPM",
  "p.canvas.plan_intro":
    "Y cynfasau strategaeth ar y cynllun hwn. Gall eitem ar un ohonynt ddod yn risg ar gofrestr y cynllun hwn.",
  "p.canvas.one_title": "Cynfas strategaeth",
  "p.canvas.one_title_ppm": "Cynfas strategaeth — PPM",
  "p.canvas.back": "← Yn ôl i'r cynfasau",
  "p.canvas.list_heading": "Cynfasau",
  "p.canvas.filter": "Dangos",
  "p.canvas.filter_all": "Pob math",
  "p.canvas.none_yet": "Nid oes cynfasau eto.",
  "p.canvas.none_of_kind": "Nid oes cynfasau o'r math hwn.",
  "p.canvas.free_standing": "nid ar gynllun",
  "p.canvas.on_plan": "ar gynllun",
  "p.canvas.new_heading": "Dechrau cynfas",
  "p.canvas.new_on_plan": "Mae'r cynfas newydd ar y cynllun hwn.",
  "p.canvas.new_free_standing":
    "Nid yw'r cynfas newydd ar unrhyw gynllun, felly gall ei eitemau ddod yn syniadau neu'n amcanion ond nid yn risgiau.",
  "p.canvas.f_template": "Math o gynfas",
  "p.canvas.f_title": "Teitl",
  "p.canvas.f_description": "Disgrifiad (dewisol)",
  "p.canvas.create": "Dechrau'r cynfas",
  "p.canvas.could_not_load_list": "Nid oedd modd llwytho'r cynfasau.",
  "p.canvas.could_not_load_templates":
    "Nid oedd modd llwytho'r mathau o gynfas, felly ni ellir dechrau cynfas newydd.",
  "p.canvas.could_not_create": "Ni ddechreuwyd y cynfas.",
  "p.canvas.problem_title_blank": "Rhowch deitl i'r cynfas.",
  "p.canvas.problem_title_long": "Gall teitl fod yn 200 nod ar y mwyaf.",
  "p.canvas.problem_description_long":
    "Gall disgrifiad fod yn 2,000 nod ar y mwyaf.",
  "p.canvas.template_lean": "Cynfas Lean",
  "p.canvas.template_business_model": "Cynfas Model Busnes",
  "p.canvas.template_swot": "Dadansoddiad SWOT",
  "p.canvas.template_empathy": "Map empathi",
  "p.canvas.template_logic_model": "Model rhesymeg",
  "p.canvas.template_risk": "Cynfas risg",
  "p.canvas.template_goal": "Cynfas nod",
  "p.canvas.box_problem": "Y broblem",
  "p.canvas.box_solution": "Datrysiad",
  "p.canvas.box_key_metrics": "Metrigau allweddol",
  "p.canvas.box_unique_value_proposition": "Cynnig gwerth unigryw",
  "p.canvas.box_unfair_advantage": "Mantais annheg",
  "p.canvas.box_channels": "Sianeli",
  "p.canvas.box_customer_segments": "Segmentau cwsmeriaid",
  "p.canvas.box_cost_structure": "Strwythur costau",
  "p.canvas.box_revenue_streams": "Ffrydiau refeniw",
  "p.canvas.box_key_partners": "Partneriaid allweddol",
  "p.canvas.box_key_activities": "Gweithgareddau allweddol",
  "p.canvas.box_key_resources": "Adnoddau allweddol",
  "p.canvas.box_value_propositions": "Cynigion gwerth",
  "p.canvas.box_customer_relationships": "Perthynas â chwsmeriaid",
  "p.canvas.box_strengths": "Cryfderau",
  "p.canvas.box_weaknesses": "Gwendidau",
  "p.canvas.box_opportunities": "Cyfleoedd",
  "p.canvas.box_threats": "Bygythiadau",
  "p.canvas.box_says": "Yn dweud",
  "p.canvas.box_thinks": "Yn meddwl",
  "p.canvas.box_does": "Yn gwneud",
  "p.canvas.box_feels": "Yn teimlo",
  "p.canvas.box_pains": "Poenau",
  "p.canvas.box_gains": "Enillion",
  "p.canvas.box_inputs": "Mewnbynnau",
  "p.canvas.box_activities": "Gweithgareddau",
  "p.canvas.box_outputs": "Allbynnau",
  "p.canvas.box_outcomes": "Canlyniadau",
  "p.canvas.box_impact": "Effaith",
  "p.canvas.box_vulnerabilities": "Gwendidau diogelwch",
  "p.canvas.box_existing_controls": "Rheolaethau presennol",
  "p.canvas.box_residual_risks": "Risgiau gweddilliol",
  "p.canvas.box_goal": "Nod",
  "p.canvas.box_success_measures": "Mesurau llwyddiant",
  "p.canvas.box_actions": "Camau gweithredu",
  "p.canvas.box_obstacles": "Rhwystrau",
  "p.canvas.box_resources": "Adnoddau",
  "p.canvas.box_empty": "Dim byd yma eto.",
  "p.canvas.f_new_item": "Eitem newydd yn {box}",
  "p.canvas.add": "Ychwanegu",
  "p.canvas.added": "Wedi'i ychwanegu.",
  "p.canvas.f_text": "Testun",
  "p.canvas.f_box": "Blwch",
  "p.canvas.save": "Cadw",
  "p.canvas.cancel": "Canslo",
  "p.canvas.saved": "Wedi'i gadw.",
  "p.canvas.unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.canvas.edit": "Golygu",
  "p.canvas.remove": "Tynnu",
  "p.canvas.removed": "Wedi'i dynnu.",
  "p.canvas.confirm_remove_item": "Tynnu “{text}” o'r cynfas?",
  "p.canvas.promote": "Troi'n…",
  "p.canvas.promote_legend": "Troi'r eitem hon yn",
  "p.canvas.target_idea": "syniad",
  "p.canvas.target_objective": "amcan",
  "p.canvas.target_risk": "risg ar y cynllun hwn",
  "p.canvas.promoted": "Wedi'i droi'n {kind}.",
  "p.canvas.promote_once": "Dim ond unwaith y gellir troi eitem yn rhywbeth.",
  "p.canvas.promote_go": "Ei throi'n hyn",
  "p.canvas.no_risk_free_standing":
    "Nid yw'r cynfas hwn ar unrhyw gynllun, felly ni all eitem ddod yn risg.",
  "p.canvas.f_probability": "Tebygolrwydd (1 i 5)",
  "p.canvas.f_impact": "Effaith (1 i 5)",
  "p.canvas.problem_risk_scores":
    "Mae risg angen tebygolrwydd ac effaith, pob un yn rhif cyfan o 1 i 5.",
  "p.canvas.problem_text_blank": "Ysgrifennwch destun yr eitem yn gyntaf.",
  "p.canvas.problem_text_long": "Gall eitem fod yn 2,000 nod ar y mwyaf.",
  "p.canvas.became_idea": "Wedi dod yn syniad",
  "p.canvas.became_risk": "Wedi dod yn risg ar y cynllun hwn",
  "p.canvas.became_objective": "Wedi dod yn amcan",
  "p.canvas.owner": "Perchennog: {owner}",
  "p.canvas.full":
    "Mae'r cynfas hwn yn dal y nifer mwyaf o eitemau y gall ({max}); tynnwch un i ychwanegu un arall.",
  "p.canvas.could_not_load": "Nid oedd modd llwytho'r cynfas hwn.",
  "p.canvas.could_not_add": "Ni ychwanegwyd yr eitem.",
  "p.canvas.could_not_save": "Ni chafodd y newid ei gadw.",
  "p.canvas.could_not_remove": "Ni thynnwyd yr eitem.",
  "p.canvas.could_not_promote": "Ni throwyd yr eitem yn ddim.",
  "p.canvas.remove_canvas_heading": "Tynnu'r cynfas",
  "p.canvas.remove_canvas_says":
    "Mae tynnu'r cynfas yn tynnu ei eitemau. Mae'r syniadau, yr amcanion a'r risgiau y daeth ei eitemau'n rhai yn aros.",
  "p.canvas.remove_canvas": "Tynnu'r cynfas hwn",
  "p.canvas.confirm_remove_canvas": "Tynnu'r cynfas “{title}” a'i eitemau?",
  "p.canvas.could_not_remove_canvas": "Ni thynnwyd y cynfas.",
  "p.plan_templates.title": "Templedi cynllun",
  "p.plan_templates.title_ppm": "Templedi cynllun — PPM",
  "p.plan_templates.intro":
    "Cynllun a'r cynlluniau oddi tano yw templed, wedi'i gadw heb bobl a phob dyddiad yn nifer o ddyddiau ar ôl y dechrau, fel y gall cynlluniau newydd ddechrau ohono.",
  "p.plan_templates.saved_heading": "Templedi wedi'u cadw",
  "p.plan_templates.starters_heading": "Templedi cychwyn adeiledig",
  "p.plan_templates.none_saved":
    "Nid oes templed wedi'i gadw eto. Cadwch un o dudalen cynllun.",
  "p.plan_templates.none_starters": "Nid oes templedi cychwyn adeiledig.",
  "p.plan_templates.plans_count_one": "{count} cynllun",
  "p.plan_templates.plans_count_two": "{count} gynllun",
  "p.plan_templates.plans_count_few": "{count} chynllun",
  "p.plan_templates.plans_count_many": "{count} chynllun",
  "p.plan_templates.plans_count_other": "{count} cynllun",
  "p.plan_templates.needs_start": "angen dyddiad dechrau",
  "p.plan_templates.could_not_load_list": "Nid oedd modd llwytho'r templedi.",
  "p.plan_templates.one_title": "Templed cynllun",
  "p.plan_templates.one_title_ppm": "Templed cynllun — PPM",
  "p.plan_templates.back": "← Yn ôl i'r templedi",
  "p.plan_templates.is_starter":
    "Templed cychwyn adeiledig. Ni ellir ei newid na'i dynnu; dechreuwch gynllun ohono a chadwch hwnnw dan eich enw eich hun.",
  "p.plan_templates.is_saved": "Templed wedi'i gadw, fersiwn {version}.",
  "p.plan_templates.holds_heading": "Beth sydd ynddo",
  "p.plan_templates.holds_says":
    "Pob cynllun, nifer ei dasgau, a'i gerrig milltir fel dyddiau ar ôl y dechrau. Ni chedwir unrhyw berson.",
  "p.plan_templates.tasks_count_one": "{count} dasg",
  "p.plan_templates.tasks_count_two": "{count} dasg",
  "p.plan_templates.tasks_count_many": "{count} thasg",
  "p.plan_templates.tasks_count_other": "{count} tasg",
  "p.plan_templates.milestone_at": "{name}: diwrnod {days}",
  "p.plan_templates.start_heading": "Dechrau cynlluniau ohono",
  "p.plan_templates.start_says":
    "Gwneir cynlluniau newydd o'r templed, gyda dyddiadau wedi'u cyfrif o'r dyddiad dechrau. Mae tasgau'n dechrau ar eu cam cyntaf.",
  "p.plan_templates.f_plan_name": "Enw'r cynllun uchaf (dewisol)",
  "p.plan_templates.f_start": "Dyddiad dechrau",
  "p.plan_templates.no_dates":
    "Nid oes dyddiadau yn y templed hwn, felly nid oes angen dyddiad dechrau.",
  "p.plan_templates.f_parent": "Ei roi o dan",
  "p.plan_templates.no_parent": "Dim cynllun: cynllun lefel uchaf newydd",
  "p.plan_templates.start": "Dechrau'r cynlluniau",
  "p.plan_templates.started":
    "Wedi'u gwneud. Cynlluniau: {plans}; tasgau: {tasks}; cerrig milltir: {milestones}.",
  "p.plan_templates.open_new": "Agor y cynllun newydd",
  "p.plan_templates.could_not_load": "Nid oedd modd llwytho'r templed hwn.",
  "p.plan_templates.could_not_start": "Ni ddechreuwyd y cynlluniau.",
  "p.plan_templates.problem_plan_name_long":
    "Gall enw cynllun fod yn 1,024 nod ar y mwyaf.",
  "p.plan_templates.problem_start_needed":
    "Dewiswch ddyddiad dechrau: mae dyddiadau yn y templed hwn.",
  "p.plan_templates.problem_start_bad":
    "Ysgrifennwch y dyddiad dechrau fel diwrnod, fel 2027-01-04.",
  "p.plan_templates.remove_heading": "Tynnu'r templed",
  "p.plan_templates.remove_says":
    "Nid yw tynnu'r templed yn newid y cynlluniau a wnaed ohono eisoes.",
  "p.plan_templates.remove": "Tynnu'r templed hwn",
  "p.plan_templates.confirm_remove": "Tynnu'r templed “{name}”?",
  "p.plan_templates.could_not_remove": "Ni thynnwyd y templed.",
  "p.plan_templates.save_title": "Cadw fel templed",
  "p.plan_templates.save_title_ppm": "Cadw fel templed — PPM",
  "p.plan_templates.save_says":
    "Yn cadw'r cynllun hwn a'r cynlluniau oddi tano y gallwch eu darllen, gyda'u tasgau, cydrannau, cerrig milltir a llifoedd gwaith. Ni chedwir unrhyw berson, a daw pob dyddiad yn nifer o ddyddiau ar ôl y dechrau. Nid yw newid y cynllun yn nes ymlaen yn newid y templed.",
  "p.plan_templates.f_name": "Enw'r templed",
  "p.plan_templates.f_description": "Disgrifiad (dewisol)",
  "p.plan_templates.save": "Cadw'r templed",
  "p.plan_templates.saved":
    "Wedi'i gadw. Cynlluniau: {plans}; tasgau: {tasks}; cerrig milltir: {milestones}.",
  "p.plan_templates.omitted_one":
    "Gadawyd {count} cynllun o dan hwn allan, am na allwch ei ddarllen.",
  "p.plan_templates.omitted_two":
    "Gadawyd {count} gynllun o dan hwn allan, am na allwch eu darllen.",
  "p.plan_templates.omitted_few":
    "Gadawyd {count} chynllun o dan hwn allan, am na allwch eu darllen.",
  "p.plan_templates.omitted_many":
    "Gadawyd {count} chynllun o dan hwn allan, am na allwch eu darllen.",
  "p.plan_templates.omitted_other":
    "Gadawyd {count} cynllun o dan hwn allan, am na allwch eu darllen.",
  "p.plan_templates.open_template": "Agor y templed",
  "p.plan_templates.name_taken":
    "Mae templed gyda'r enw hwn yn bodoli eisoes. Dewiswch enw arall.",
  "p.plan_templates.could_not_save": "Ni chadwyd y templed.",
  "p.plan_templates.problem_name_blank": "Rhowch enw i'r templed.",
  "p.plan_templates.problem_name_long":
    "Gall enw templed fod yn 120 nod ar y mwyaf.",
  "p.plan_export.title": "Allforio i Microsoft Project",
  "p.plan_export.title_ppm": "Allforio i Microsoft Project — PPM",
  "p.plan_export.intro":
    "Cadw tasgau'r cynllun hwn fel ffeil XML MSPDI, y fformat y mae Microsoft Project ac offer amserlennu eraill yn ei agor.",
  "p.plan_export.carried_heading": "Beth sydd yn y ffeil",
  "p.plan_export.carried":
    "Pob tasg gyda'i lle o dan ei rhiant, dyddiad dechrau, hyd mewn diwrnodau gwaith, cerrig milltir, cyfyngiadau, dyddiad cau a nodiadau; a yw wedi'i gorffen; y cysylltiadau rhwng tasgau gyda'u math a'u hoedi; a chalendr gwaith y cynllun.",
  "p.plan_export.not_carried_heading": "Beth sy'n cael ei adael allan",
  "p.plan_export.not_carried":
    "Pobl wedi'u neilltuo ac adnoddau; unrhyw statws ond wedi'i gorffen (mae tasg yn 0 neu 100 y cant yn gyflawn); sbrintiau a chydrannau; ymdrech; meysydd personol; sylwadau; llinellau sylfaen; cysylltiadau rhwng tasgau heblaw “yn rhagflaenu”; ac oedi mewn amser a aeth heibio (mae pob oedi mewn diwrnodau gwaith). Mae'r ffeil yn dweud hynny hefyd.",
  "p.plan_export.limit": "Ni ellir allforio cynllun o fwy na 5,000 o dasgau.",
  "p.plan_export.not_checked":
    "Mae mewnforiwr y gwasanaeth hwn wedi darllen y ffeil yn ôl, ond nid yw wedi'i hagor yn Microsoft Project ei hun eto.",
  "p.plan_export.download": "Lawrlwytho'r ffeil MSPDI",
  "p.plan_export.to_import": "Dod â ffeil MSPDI i'r cynllun hwn yn lle hynny",
  "p.confidence.assess_heading": "Ychwanegu asesiad",
  "p.confidence.assess_says":
    "Gwerth a nodir yw barn person ynghylch a fydd y cynllun yn cyflawni. Caiff ei ychwanegu at yr hanes ac nid yw byth yn disodli un cynharach.",
  "p.confidence.choose_value": "Dewiswch werth",
  "p.confidence.could_not_load":
    "Nid oedd modd llwytho hyder cyflawni'r cynllun hwn.",
  "p.confidence.could_not_save": "Ni ychwanegwyd yr asesiad.",
  "p.confidence.f_assessed_on": "Dyddiad asesu (dewisol; heddiw os yn wag)",
  "p.confidence.f_kind": "Pwy sy'n ei ddweud",
  "p.confidence.f_rationale": "Pam (o leiaf {min} nod)",
  "p.confidence.f_value": "Hyder cyflawni",
  "p.confidence.history_heading": "Hanes, y diweddaraf yn gyntaf",
  "p.confidence.intro":
    "Barn a nodwyd gan berson ynghylch a fydd y cynllun hwn yn cyflawni, wedi'i chadw ochr yn ochr â'r RAG a gyfrifwyd o ddata'r cynllun a heb ei chymysgu ag ef.",
  "p.confidence.kind_independent": "Asesiad annibynnol",
  "p.confidence.kind_self": "Tîm y cynllun ei hun (hunanasesiad)",
  "p.confidence.no_history": "Nid oes asesiad wedi'i nodi eto.",
  "p.confidence.none_yet":
    "Heb ei asesu: nid oes neb wedi nodi barn eto. Nid yw hynny'r un peth â gwyrdd.",
  "p.confidence.opens_exception":
    "Mae ambr/coch neu goch yn agor eithriad ar gyfer y cynllun hwn, neu'n gwaethygu'r un sydd eisoes ar agor. Rhaid i rywun ei gwblhau wedyn.",
  "p.confidence.problem_future": "Ni all dyddiad yr asesiad fod yn y dyfodol.",
  "p.confidence.problem_kind": "Dewiswch pwy sy'n ei ddweud.",
  "p.confidence.problem_rationale": "Dywedwch pam, mewn o leiaf {min} nod.",
  "p.confidence.problem_value": "Dewiswch werth.",
  "p.confidence.refused_independent":
    "Mae angen hawl asesydd annibynnol ar gyfer asesiad annibynnol. Gallwch ychwanegu hunanasesiad.",
  "p.confidence.save": "Ychwanegu'r asesiad",
  "p.confidence.saved_exception_one":
    "Wedi'i ychwanegu. Mae gan y cynllun hwn eithriad agored nawr: mae i'w gwblhau o fewn {hours} awr.",
  "p.confidence.saved_exception_other":
    "Wedi'i ychwanegu. Mae gan y cynllun hwn eithriad agored nawr: mae i'w gwblhau o fewn {hours} awr.",
  "p.confidence.saved": "Wedi'i ychwanegu.",
  "p.confidence.shown_heading": "Beth mae map y portffolio yn ei ddangos",
  "p.confidence.shown_independent": "Asesiad annibynnol ar {when}.",
  "p.confidence.shown_self":
    "Hunanasesiad ar {when}; byddai asesiad annibynnol yn cael ei ddangos yn lle hynny.",
  "p.confidence.stale": "hen: yn hŷn na'r mis hwn",
  "p.confidence.title_ppm": "Hyder cyflawni — PPM",
  "p.confidence.title": "Hyder cyflawni",
  "p.exceptions.a_plan": "Cynllun",
  "p.exceptions.breached_one":
    "Wedi'i dorri: heb ei gwblhau o fewn {hours} awr i'w agor.",
  "p.exceptions.breached_other":
    "Wedi'i dorri: heb ei gwblhau o fewn {hours} awr i'w agor.",
  "p.exceptions.cancel": "Canslo",
  "p.thresholds.could_not_load": "Ni ellid llwytho'r brysbennu a'r trothwyon.",
  "p.thresholds.could_not_save": "Ni chadwyd y newid.",
  "p.thresholds.could_not_sweep": "Ni ellid gwirio'r trothwyon.",
  "p.thresholds.decide_says":
    "Mae cofnodi'r penderfyniad yn cau'r eithriad. Mae'n cofnodi'r hyn a benderfynwyd; nid yw'n oedi, ailosod nac atal y rhaglen, sy'n cael ei wneud gan berson drwy statws y rhaglen.",
  "p.thresholds.decide": "Cofnodi'r penderfyniad",
  "p.thresholds.decided_done": "Cofnodwyd y penderfyniad: {action}.",
  "p.thresholds.f_action": "Penderfyniad",
  "p.thresholds.f_amount": "Swm y cap",
  "p.thresholds.f_count":
    "Pecynnau a gyhoeddwyd yn goch yn olynol ({min} i {max})",
  "p.thresholds.f_currency": "Arian cyfred (tair llythyren)",
  "p.thresholds.f_date":
    "Dyddiad gorffen a ragwelir na ddylid mynd heibio iddo",
  "p.thresholds.f_expiry":
    "Diystyru tan (yn y dyfodol, {days} diwrnod ymlaen ar y mwyaf)",
  "p.thresholds.f_outcome": "Canlyniad",
  "p.thresholds.f_reason": "Rheswm (o leiaf {min} nod)",
  "p.thresholds.history_item": "Ar {date}: {outcome}. {reason}",
  "p.thresholds.history": "Brysbennu blaenorol",
  "p.thresholds.not_set": "Heb ei osod",
  "p.thresholds.now_cap": "Croesir pan fo cost P80 yn uwch na {amount}.",
  "p.thresholds.now_forecast":
    "Croesir pan fo'r gorffen a ragwelir ar ôl {date}.",
  "p.thresholds.now_red_packs_one":
    "Croesir pan fo hyder yn goch mewn {n} pecyn a gyhoeddwyd yn olynol.",
  "p.thresholds.now_red_packs_other":
    "Croesir pan fo hyder yn goch mewn {n} o becynnau a gyhoeddwyd yn olynol.",
  "p.thresholds.opened_by_threshold":
    "Agorwyd am fod un o drothwyon y rhaglen wedi'i groesi.",
  "p.thresholds.problem_action": "Dewiswch oedi, ailosod, atal neu ddiystyru.",
  "p.thresholds.problem_cap": "Rhaid i'r cap fod yn swm uwch na sero.",
  "p.thresholds.problem_count":
    "Rhaid i nifer y pecynnau fod yn rhif cyfan o {min} i {max}.",
  "p.thresholds.problem_currency":
    "Rhaid i'r arian cyfred fod yn god ISO 4217 tair llythyren.",
  "p.thresholds.problem_date": "Dewiswch ddyddiad.",
  "p.thresholds.problem_expiry_long":
    "Gall diystyru bara {days} diwrnod ar y mwyaf.",
  "p.thresholds.problem_expiry_needed":
    "Mae angen dyddiad ar ddiystyru hyd at pryd y mae'n dal.",
  "p.thresholds.problem_expiry_past":
    "Rhaid i ddyddiad diystyru fod yn y dyfodol.",
  "p.thresholds.problem_outcome": "Dewiswch orffen, trwsio, oedi neu atal.",
  "p.thresholds.problem_reason": "Rhaid i'r rheswm fod yn o leiaf {min} nod.",
  "p.thresholds.remove_threshold": "Tynnu'r trothwy",
  "p.thresholds.save_threshold": "Cadw'r trothwy",
  "p.thresholds.save_triage": "Cofnodi'r brysbennu",
  "p.thresholds.sweep_done_one":
    "Gwiriwyd {checked} trothwy; agorwyd {n} eithriad.",
  "p.thresholds.sweep_done_other":
    "Gwiriwyd {checked} trothwy; agorwyd {n} o eithriadau.",
  "p.thresholds.sweep_item": "{programme} — {kind}: {outcome}",
  "p.thresholds.sweep_list": "Trothwyon a groeswyd",
  "p.thresholds.sweep_unknown_list": "Trothwyon na ellid eu gwirio",
  "p.thresholds.sweep_not_computed": "ni ellid ei gyfrifo",
  "p.thresholds.sweep_says":
    "Mae gwirio'n agor eithriad cyflawni ar gyfer pob trothwy a groeswyd, neu'n ychwanegu at yr un sydd eisoes ar agor; nid yw'n oedi, ailosod nac atal dim.",
  "p.thresholds.sweep": "Gwirio'r trothwyon nawr",
  "p.thresholds.threshold_removed": "Tynnwyd y trothwy: {kind}.",
  "p.thresholds.threshold_saved": "Cadwyd y trothwy: {kind}.",
  "p.thresholds.thresholds_heading": "Trothwyon",
  "p.thresholds.thresholds_says":
    "Mae croesi trothwy'n agor eithriad cyflawni, y mae person yn ei ateb ag oedi, ailosod, atal neu ddiystyru gyda dyddiad dod i ben. Nid oes dim yn cael ei oedi, ei ailosod na'i atal yn awtomatig.",
  "p.thresholds.triage_heading": "Brysbennu",
  "p.thresholds.triage_latest":
    "Brysbennu diweddaraf, {date}: {outcome}. {reason}",
  "p.thresholds.triage_none": "Ni chofnodwyd brysbennu eto.",
  "p.thresholds.triage_saved": "Cofnodwyd y brysbennu.",
  "p.thresholds.triage_says":
    "Mae brysbennu'n farn ddyddiedig am ble y dylai'r rhaglen fynd, gyda'r rheswm. Mae'n cofnodi'r farn; nid yw'n newid dim am y rhaglen.",
  "p.thresholds.unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.thresholds.action_pause": "Oedi",
  "p.thresholds.action_reset": "Ailosod",
  "p.thresholds.action_stop": "Atal",
  "p.thresholds.action_override": "Diystyru",
  "p.thresholds.kind_confidence_red_packs": "Hyder yn goch am sawl pecyn",
  "p.thresholds.kind_forecast_past": "Gorffen a ragwelir heibio dyddiad",
  "p.thresholds.kind_p80_cap": "Cost P80 uwchlaw cap",
  "p.thresholds.outcome_finish": "Gorffen",
  "p.thresholds.outcome_fix": "Trwsio",
  "p.thresholds.outcome_pause": "Oedi",
  "p.thresholds.outcome_stop": "Atal",
  "p.thresholds.sweep_opened": "agorwyd eithriad",
  "p.thresholds.sweep_already_open": "eithriad eisoes ar agor",
  "p.thresholds.sweep_attached_to_open_exception":
    "ychwanegwyd at yr eithriad agored",
  "p.thresholds.sweep_suppressed_by_override":
    "heb ei agor: mae diystyru mewn grym",
  "p.exceptions.closed_done":
    "Cofnodwyd y penderfyniad; mae'r eithriad ar gau.",
  "p.exceptions.complete_it": "Ei gwblhau",
  "p.exceptions.complete_says":
    "Mae eithriad yn gyflawn pan fo'i achos, y penderfyniad sydd ei angen, perchennog a dyddiad penderfynu i gyd yno. Mae rhan a adewir yn wag yn cadw'r hyn oedd ganddi.",
  "p.exceptions.complete":
    "Cyflawn: mae ganddo ei achos, y penderfyniad sydd ei angen, perchennog a dyddiad penderfynu.",
  "p.exceptions.conflict_closed": "Mae'r eithriad hwn eisoes ar gau.",
  "p.exceptions.could_not_load": "Nid oedd modd llwytho'r eithriadau.",
  "p.exceptions.could_not_save": "Ni chadwyd y newid.",
  "p.exceptions.decide_it": "Cofnodi'r penderfyniad",
  "p.exceptions.decide_says":
    "Mae cofnodi'r penderfyniad yn cau'r eithriad. Nid yw gwella hyder byth yn ei gau ar ei ben ei hun.",
  "p.exceptions.decide": "Cofnodi'r penderfyniad a chau",
  "p.exceptions.f_breached": "Wedi'u torri yn unig",
  "p.exceptions.f_decision": "Penderfyniad (o leiaf {min} nod)",
  "p.exceptions.f_owner_ref": "Perchennog (cyfeirnod person)",
  "p.exceptions.f_owner_role":
    "Rôl y perchennog (yr hyn a ddangosir mewn pecyn)",
  "p.exceptions.f_status": "Dangos",
  "p.exceptions.intro_one":
    "Mae eithriad yn agor pan fo hyder cyflawni cynllun yn cyrraedd ambr/coch neu goch. Mae i'w gwblhau o fewn {hours} awr ac fe'i caeir dim ond gan benderfyniad a gofnodwyd.",
  "p.exceptions.intro_other":
    "Mae eithriad yn agor pan fo hyder cyflawni cynllun yn cyrraedd ambr/coch neu goch. Mae i'w gwblhau o fewn {hours} awr ac fe'i caeir dim ond gan benderfyniad a gofnodwyd.",
  "p.exceptions.is_closed": "ar gau {when}",
  "p.exceptions.is_open": "ar agor",
  "p.exceptions.missing": "Dal ei angen: {parts}.",
  "p.exceptions.none": "Nid oes eithriad yn cyfateb.",
  "p.exceptions.opened": "Agorwyd {when}",
  "p.exceptions.part_cause": "Achos",
  "p.exceptions.part_decide_by": "Penderfynu erbyn",
  "p.exceptions.part_decision_needed": "Penderfyniad sydd ei angen",
  "p.exceptions.part_decision": "Penderfyniad",
  "p.exceptions.part_owner": "Perchennog",
  "p.exceptions.problem_decision":
    "Ysgrifennwch y penderfyniad mewn o leiaf {min} nod.",
  "p.exceptions.problem_part_short":
    "Mae angen o leiaf {min} nod ar achos, penderfyniad sydd ei angen neu berchennog i gyfrif.",
  "p.exceptions.refused_threshold":
    "Agorwyd yr eithriad hwn gan drothwy, felly caiff ei gau gan saib, ailosod, stop neu ddiystyru a gofnodwyd, nid gan benderfyniad yma.",
  "p.exceptions.save": "Cadw",
  "p.exceptions.saved": "Wedi'i gadw.",
  "p.exceptions.see_register": "Agor y gofrestr eithriadau",
  "p.exceptions.status_all": "Pob eithriad",
  "p.exceptions.status_closed": "Ar gau",
  "p.exceptions.status_open": "Ar agor",
  "p.exceptions.title_ppm": "Eithriadau — PPM",
  "p.exceptions.title": "Eithriadau",
  "p.exceptions.unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.exceptions.worsened_one": "Wedi gwaethygu {count} waith ers ei agor",
  "p.exceptions.worsened_two": "Wedi gwaethygu {count} waith ers ei agor",
  "p.exceptions.worsened_other": "Wedi gwaethygu {count} gwaith ers ei agor",
  "p.exceptions.worst": "Hyder gwaethaf: {value}",
  "p.aims.aims_heading": "Nodau strategol",
  "p.aims.aims_legend": "Amcanion sy'n nodau strategol",
  "p.aims.aims_says":
    "Amcan y mae'r portffolio wedi'i drefnu o'i amgylch yw nod strategol. Mae dad-nodi un hefyd yn ei atal rhag bod yn brif nod unrhyw raglen.",
  "p.aims.choose_aim": "Dewiswch nod",
  "p.aims.choose_programme": "Dewiswch raglen",
  "p.aims.could_not_load": "Nid oedd modd llwytho map y portffolio.",
  "p.aims.could_not_save": "Ni chadwyd y newid.",
  "p.aims.f_aim": "Prif nod",
  "p.aims.f_period": "Mis (gwag ar gyfer y mis hwn)",
  "p.aims.f_programme": "Rhaglen",
  "p.aims.intro":
    "Y rhaglenni y gallwch eu darllen, pob un unwaith o dan ei phrif nod strategol. Hyder cyflawni yw'r gwerth a nodwyd, a ddangosir ochr yn ochr â'r RAG a gyfrifwyd o'r data, heb ei gymysgu ag ef; nid yw heb ei asesu yn wyrdd.",
  "p.aims.map_heading": "Map y portffolio, {period}",
  "p.aims.marked": "Wedi'i nodi fel nod strategol.",
  "p.aims.no_aims":
    "Nid oes amcan yn nod strategol eto; nodwch un uchod yn gyntaf.",
  "p.aims.no_objectives": "Nid oes amcanion eto.",
  "p.aims.no_programmes":
    "Nid oes rhaglenni ar y map: rhaglen yw cynllun o fath Rhaglen.",
  "p.aims.primary_heading": "Prif nod rhaglen",
  "p.aims.primary_says":
    "Mae rhaglen yn ymddangos ar y map o dan ei hunig brif nod; enwir unrhyw nodau eraill y mae'n eu gwasanaethu wrth ei hochr. Mae dewis prif nod newydd yn gwneud yr un cynharach yn ddolen gyffredin.",
  "p.aims.primary_set": "Gosodwyd y prif nod.",
  "p.aims.problem_already_primary": "Dyna brif nod y rhaglen hon eisoes.",
  "p.aims.problem_choose": "Dewiswch raglen a nod.",
  "p.aims.problem_period":
    "Dewiswch y mis fel BBBB-MM, neu gadewch yn wag ar gyfer y mis hwn.",
  "p.aims.set_primary": "Gosod y prif nod",
  "p.aims.show": "Dangos",
  "p.aims.title_ppm": "Map y portffolio — PPM",
  "p.aims.title": "Map y portffolio",
  "p.aims.to_objectives": "Agor yr amcanion",
  "p.aims.unmarked": "Nid yw'n nod strategol mwyach.",
  "p.programme.cited_exception": "Deilliodd o eithriad cyflawni'r rhaglen hon.",
  "p.programme.cited_review": "Deilliodd o adolygiad porth o'r rhaglen hon.",
  "p.programme.cites_none": "Dim un",
  "p.programme.conflict_status":
    "Mae gan y rhaglen y statws hwnnw eisoes, neu mae wedi'i stopio ac yn aros felly.",
  "p.programme.could_not_decide": "Ni chofnodwyd y penderfyniad.",
  "p.programme.could_not_load":
    "Nid oedd modd llwytho pyrth a statws y cynllun hwn.",
  "p.programme.could_not_save_gates":
    "Ni chadwyd pob dyddiad porth; y dyddiadau a ddangosir yw'r rhai sydd gan y gwasanaeth.",
  "p.programme.decide": "Cofnodi'r penderfyniad",
  "p.programme.decided": "Wedi'i gofnodi: mae'r rhaglen nawr yn {status}.",
  "p.programme.do_pause": "Oedi'r rhaglen",
  "p.programme.do_resume": "Ailddechrau'r rhaglen",
  "p.programme.do_stop": "Stopio'r rhaglen",
  "p.programme.f_change": "Newid y rhaglen i",
  "p.programme.f_exception": "Mae'n deillio o eithriad (dewisol)",
  "p.programme.f_reason": "Rheswm (o leiaf {min} nod)",
  "p.programme.f_review": "Mae'n deillio o adolygiad porth (dewisol)",
  "p.programme.gates_heading": "Dyddiadau porth arfaethedig",
  "p.programme.gates_says":
    "Y dyddiad y mae'r cynllun hwn yn disgwyl ei adolygiad wrth bob porth. Ni ellir clirio dyddiad unwaith y'i gosodwyd, dim ond ei symud.",
  "p.programme.gates_saved": "Cadwyd dyddiadau'r pyrth.",
  "p.programme.gates_unchanged":
    "Ni newidiodd unrhyw ddyddiad porth, felly ni anfonwyd dim.",
  "p.programme.held_allocations_one":
    "Mae {count} dyraniad wedi'i nodi, nid wedi'i ddileu.",
  "p.programme.held_allocations_two":
    "Mae {count} ddyraniad wedi'u nodi, nid wedi'u dileu.",
  "p.programme.held_allocations_other":
    "Mae {count} dyraniad wedi'u nodi, nid wedi'u dileu.",
  "p.programme.held_benefits_one":
    "Mae {count} budd yn cael ei gadw ar gofnod.",
  "p.programme.held_benefits_two":
    "Mae {count} fudd yn cael eu cadw ar gofnod.",
  "p.programme.held_benefits_other":
    "Mae {count} budd yn cael eu cadw ar gofnod.",
  "p.programme.held_heading": "Beth mae'r rhaglen yn dal i'w ddal",
  "p.programme.held_money":
    "Arian: wedi'i gynllunio {planned}, gwirioneddol {actual}.",
  "p.programme.history_heading": "Penderfyniadau, y diweddaraf yn gyntaf",
  "p.programme.no_history":
    "Dim penderfyniad eto: mae'r rhaglen yn weithredol.",
  "p.programme.not_a_programme":
    "Dim ond cynllun o fath Rhaglen sydd â statws rhaglen. Gellir dal cynllunio dyddiadau ei byrth uchod.",
  "p.programme.problem_reason": "Rhowch y rheswm mewn o leiaf {min} nod.",
  "p.programme.problem_status": "Dewiswch y newid.",
  "p.programme.refused_decider":
    "Mae angen hawl penderfynwr rhaglen i oedi, ailddechrau neu stopio rhaglen.",
  "p.programme.refused_not_programme":
    "Dim ond cynllun o fath Rhaglen sydd â statws, a rhaid i adolygiad neu eithriad a nodir fod yn un y rhaglen hon.",
  "p.programme.save_gates": "Cadw dyddiadau'r pyrth",
  "p.programme.status_heading": "Statws y rhaglen",
  "p.programme.status_is": "Statws: {status}",
  "p.programme.status_says":
    "Mae rhaglen yn weithredol nes bod penderfyniad a gofnodwyd yn ei hoedi neu'n ei stopio. Mae oedi'n nodi ei dyraniadau ac nid yw'n dileu dim.",
  "p.programme.stop_warns":
    "Mae stopio'n derfynol: mae'r rhaglen yn aros wedi'i stopio ac yn cadw ei chofnod.",
  "p.programme.stopped_final":
    "Mae'r rhaglen hon wedi'i stopio. Mae hynny'n derfynol; cedwir ei chofnod.",
  "p.programme.title_ppm": "Pyrth a statws rhaglen — PPM",
  "p.programme.title": "Pyrth a statws rhaglen",
  "p.programme.buffer_by_days": "Nifer o ddiwrnodau gwaith",
  "p.programme.buffer_by_rule":
    "Hanner y gwaith critigol yn y llinell sylfaen, wedi'i dalgrynnu i fyny",
  "p.programme.buffer_declared_one":
    "Wedi'i ddatgan: byffer o {days} diwrnod gwaith.",
  "p.programme.buffer_declared_two":
    "Wedi'i ddatgan: byffer o {days} ddiwrnod gwaith.",
  "p.programme.buffer_declared_other":
    "Wedi'i ddatgan: byffer o {days} diwrnod gwaith.",
  "p.programme.buffer_heading": "Byffer prosiect",
  "p.programme.buffer_says":
    "Yr amser a gedwir yn ôl ar ddiwedd y rhaglen i amsugno oedi. Mae'r siart yn gosod faint ohono a ddefnyddiwyd yn erbyn faint o'r gwaith critigol sydd wedi'i wneud. Nid yw datganiad byth yn disodli un cynharach; y diweddaraf yw'r byffer. Defnyddir cynllun byffer cadwyn gritigol yn lle hynny, lle mae un.",
  "p.programme.buffer_history": "Datganiadau, y diweddaraf yn gyntaf",
  "p.programme.buffer_was_days_one": "{days} diwrnod gwaith, wedi'i ddatgan",
  "p.programme.buffer_was_days_two": "{days} ddiwrnod gwaith, wedi'u datgan",
  "p.programme.buffer_was_days_other": "{days} diwrnod gwaith, wedi'u datgan",
  "p.programme.buffer_was_rule_one": "{days} diwrnod gwaith, yn ôl y rheol",
  "p.programme.buffer_was_rule_two": "{days} ddiwrnod gwaith, yn ôl y rheol",
  "p.programme.buffer_was_rule_other": "{days} diwrnod gwaith, yn ôl y rheol",
  "p.programme.could_not_declare_buffer": "Ni ddatganwyd y byffer.",
  "p.programme.could_not_load_buffer":
    "Nid oedd modd darllen byffer y prosiect.",
  "p.programme.declare_buffer": "Datgan y byffer",
  "p.programme.f_buffer_days": "Diwrnodau gwaith (1 i {max})",
  "p.programme.f_buffer_how": "Pa mor hir yw'r byffer",
  "p.programme.f_buffer_note": "Nodyn (dewisol)",
  "p.programme.problem_buffer_days":
    "Ysgrifennwch y byffer fel nifer cyfan o ddiwrnodau gwaith o 1 i 2000.",
  "p.programme.refused_buffer_rule":
    "Mae angen llinell sylfaen amserlen gyda gwaith critigol sydd â hyd ar y rheol; gosodwch linell sylfaen yn gyntaf, neu rhowch nifer o ddiwrnodau.",
  "p.programme.refused_not_programme_buffer":
    "Dim ond cynllun o fath Rhaglen sydd â byffer prosiect.",
  "p.programme.profile_heading": "Model cyflawni ac adrodd",
  "p.programme.f_model": "Model cyflawni",
  "p.programme.f_owner": "Sefydliad perchennog",
  "p.programme.no_owner": "Dim sefydliad perchennog",
  "p.programme.model_says":
    "Mae'r model cyflawni'n dweud pwy sy'n adeiladu a phwy sy'n defnyddio; mae pecyn y cyfarwyddwr yn ei ddangos wrth ymyl y rhaglen. Cedwir y model a'r perchennog gyda'i gilydd.",
  "p.programme.save_model": "Cadw'r model cyflawni",
  "p.programme.model_saved": "Cadwyd y model cyflawni.",
  "p.programme.f_method": "Sut mae'r rhaglen yn adrodd ar gynnydd",
  "p.programme.method_evm": "Gwerth a enillwyd (perfformiad cost ac amserlen)",
  "p.programme.method_product": "Llosgi i fyny a llif (rhaglen cynnyrch)",
  "p.programme.save_method": "Cadw'r dull adrodd",
  "p.programme.method_saved_evm":
    "Mae'r rhaglen bellach yn adrodd yn ôl gwerth a enillwyd.",
  "p.programme.method_saved_product":
    "Mae'r rhaglen bellach yn adrodd yn ôl llosgi i fyny a llif.",
  "p.programme.profile_unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.programme.could_not_load_profile": "Ni ellid llwytho'r model cyflawni.",
  "p.programme.could_not_save_profile": "Ni chadwyd y newid.",
  "p.benefits.classified": "Cadwyd y dosbarthiad.",
  "p.benefits.classify_says":
    "Mae cadw'n anfon y dosbarthiad cyfan: mae dewis a adewir heb ei nodi yn ei glirio.",
  "p.benefits.could_not_load": "Nid oedd modd llwytho buddion y cynllun hwn.",
  "p.benefits.could_not_save": "Ni chadwyd y dosbarthiad.",
  "p.benefits.could_not_validate": "Ni chofnodwyd y dilysiad.",
  "p.benefits.f_annual": "Swm blynyddol ({currency})",
  "p.benefits.f_classification": "Dosbarthiad",
  "p.benefits.f_kpi": "DPA sy'n ei fesur",
  "p.benefits.f_note": "Nodyn (dewisol)",
  "p.benefits.f_recurrence": "Yn ailadrodd",
  "p.benefits.f_validated": "Swm a ddilyswyd hyd yma ({currency})",
  "p.benefits.intro":
    "Hawliad yw swm a wireddwyd. Caiff ei ddilysu dim ond drwy ddilysiad a gofnodwyd gan rywun y tu allan i'r rhaglen; mae pob un yn nodi'r swm a ddilyswyd hyd yma, a'r diweddaraf sy'n cyfrif.",
  "p.benefits.measured_by_kpi":
    "Caiff budd anariannol ei fesur gan ei DPA, nid ei ddilysu fel swm.",
  "p.benefits.money_line":
    "Targed {target}; wedi'i wireddu (wedi'i hawlio) {realized}.",
  "p.benefits.no_kpi": "Dim DPA",
  "p.benefits.non_financial": "Budd anariannol.",
  "p.benefits.none": "Nid oes gan y cynllun hwn fuddion eto.",
  "p.benefits.problem_annual_amount":
    "Ysgrifennwch y swm blynyddol fel rhif, nid o dan 0.",
  "p.benefits.problem_annual_financial":
    "Dim ond budd ariannol, un ag arian cyfred, sydd â swm blynyddol.",
  "p.benefits.problem_annual_recurring":
    "Dim ond budd sy'n ailadrodd sydd â swm blynyddol: dewiswch yn ailadrodd yn gyntaf.",
  "p.benefits.problem_validated_amount":
    "Ysgrifennwch y swm a ddilyswyd hyd yma fel rhif, nid o dan 0.",
  "p.benefits.refused_member":
    "Ni chaiff dilyswr fod yn aelod o'r rhaglen: gofynnwch i rywun y tu allan iddi ddilysu.",
  "p.benefits.save": "Cadw'r dosbarthiad",
  "p.benefits.standing_claimed": "Wedi'i hawlio, heb ei ddilysu eto",
  "p.benefits.standing_not_claimed": "Dim wedi'i hawlio eto",
  "p.benefits.standing_partly_validated": "Wedi'i ddilysu'n rhannol",
  "p.benefits.standing_validated": "Wedi'i ddilysu",
  "p.benefits.title_ppm": "Buddion — PPM",
  "p.benefits.title": "Buddion: dosbarthiad a dilysu",
  "p.benefits.validate": "Cofnodi'r dilysiad",
  "p.benefits.validated_done": "Cofnodwyd y dilysiad.",
  "p.benefits.validated_to_date": "{amount} wedi'i ddilysu hyd yma",
  "p.benefits.validation_heading": "Dilysiad",
  "p.benefits.validation_says":
    "Cedwir dilysiadau fel y'u cofnodwyd; mae un newydd yn nodi'r swm a ddilyswyd hyd yma ac nid yw'n disodli dim.",
  "p.funding.add": "Ychwanegu'r ffynhonnell",
  "p.funding.added": "Ychwanegwyd y ffynhonnell gyllid.",
  "p.funding.choose_plan": "Dewiswch gynllun",
  "p.funding.could_not_load_lines":
    "Nid oedd modd llwytho llinellau cyllideb y cynllun hwn.",
  "p.funding.could_not_load_money":
    "Nid oedd modd llwytho'r arian yn ôl ffynhonnell gyllid.",
  "p.funding.could_not_load": "Nid oedd modd llwytho'r ffynonellau cyllid.",
  "p.funding.could_not_save": "Ni chadwyd y newid.",
  "p.funding.f_combine": "Cyfuno cyfalaf a refeniw",
  "p.funding.f_fy":
    "Blwyddyn ariannol (y flwyddyn y mae'n dechrau; gwag ar gyfer yr un hon)",
  "p.funding.f_name": "Ffynhonnell gyllid newydd",
  "p.funding.f_plan": "Cynllun",
  "p.funding.f_source": "Ffynhonnell gyllid",
  "p.funding.intro":
    "O ble y daw arian pob rhaglen. Caiff llinell gyllideb heb ffynhonnell gyllid ei chyfrif a'i rhestru, byth ei chuddio.",
  "p.funding.is_active": "gweithredol",
  "p.funding.is_retired": "wedi'i hymddeol",
  "p.funding.line_cleared": "Nid oes gan y llinell ffynhonnell gyllid mwyach.",
  "p.funding.line_set": "Mae ffynhonnell gyllid y llinell wedi'i gosod.",
  "p.funding.lines_heading": "Llinellau cyllideb a'u ffynhonnell gyllid",
  "p.funding.lines_says":
    "Dewiswch gynllun i weld ei linellau cyllideb a rhoi ffynhonnell gyllid i bob un.",
  "p.funding.money_heading": "Arian yn ôl ffynhonnell gyllid",
  "p.funding.no_lines": "Nid oes gan y cynllun hwn linellau cyllideb.",
  "p.funding.no_source": "Dim ffynhonnell gyllid",
  "p.funding.no_sources": "Nid oes ffynhonnell gyllid wedi'i hychwanegu eto.",
  "p.funding.problem_fy":
    "Ysgrifennwch y flwyddyn ariannol fel y flwyddyn y mae'n dechrau, o 2000 i 2100.",
  "p.funding.problem_name_taken":
    "Mae ffynhonnell gyllid gyda'r enw hwnnw yn bodoli eisoes.",
  "p.funding.problem_name": "Mae enw ffynhonnell gyllid rhwng 2 a 120 nod.",
  "p.funding.refused_inactive":
    "Mae'r ffynhonnell gyllid honno wedi'i hymddeol, felly ni ellir ei rhoi i linell.",
  "p.funding.restore": "Adfer",
  "p.funding.restored": "Adferwyd y ffynhonnell gyllid.",
  "p.funding.retire_says":
    "Ni ellir rhoi ffynhonnell wedi'i hymddeol i linell mwyach, ond mae'r llinellau sydd â hi yn ei chadw.",
  "p.funding.retire": "Ymddeol",
  "p.funding.retired_option": "{name} (wedi'i hymddeol)",
  "p.funding.retired": "Ymddeolwyd y ffynhonnell gyllid.",
  "p.funding.show": "Dangos",
  "p.funding.sources_heading": "Ffynonellau cyllid",
  "p.funding.title_ppm": "Cyllid — PPM",
  "p.funding.title": "Cyllid",
  "p.director_pack.actions_heading": "Adolygu, cyhoeddi neu ailgyhoeddi",
  "p.director_pack.aud_board": "Bwrdd",
  "p.director_pack.aud_escalation_board": "Bwrdd uwchgyfeirio",
  "p.director_pack.aud_executive": "Gweithredol",
  "p.director_pack.aud_org": "Sefydliad: {name}",
  "p.director_pack.aud_partner": "Partneriaid",
  "p.director_pack.choose_audience": "Dewiswch gynulleidfa",
  "p.director_pack.conflict_draft":
    "Mae pecyn eisoes ar gyfer y gynulleidfa honno yn y cyfnod hwn. Agorwch ef: cyhoeddwch ei ddrafft, neu ei ailgyhoeddi gyda nodyn newid.",
  "p.director_pack.conflict_issue":
    "Ni ellir cyhoeddi'r pecyn hwn nawr: mae eisoes wedi'i gyhoeddi, neu mae'n ddrafft wedi'i amserlennu nad yw'r swyddfa bortffolio wedi'i adolygu.",
  "p.director_pack.conflict_reissue":
    "Dim ond y fersiwn ddiweddaraf a gyhoeddwyd sy'n cael ei hailgyhoeddi, ac mae fersiwn ddiweddarach yn bodoli eisoes.",
  "p.director_pack.conflict_review":
    "Mae'r drafft hwn eisoes wedi'i adolygu, neu nid yw'n ddrafft mwyach.",
  "p.director_pack.could_not_act": "Ni wnaed y newid.",
  "p.director_pack.could_not_draft": "Ni ddrafftiwyd y pecyn.",
  "p.director_pack.cut_off_says":
    "Gadewch yn wag i ddefnyddio'r amser nawr. Mae'r pecyn yn darllen y cynlluniau fel yr oeddent ar y dyddiad terfyn; ni all fod yn y dyfodol na mwy na 400 diwrnod yn ôl.",
  "p.director_pack.draft_heading": "Drafftio pecyn",
  "p.director_pack.draft_says":
    "Mae drafftio'n darllen y cynlluniau y cewch eu rhannu fel y maent ar y dyddiad terfyn ac yn cadw'r canlyniad fel drafft. Nid anfonir dim i'r gynulleidfa nes bod rhywun yn ei gyhoeddi.",
  "p.director_pack.draft": "Drafftio'r pecyn",
  "p.director_pack.f_audience": "Cynulleidfa",
  "p.director_pack.f_change_note": "Nodyn newid",
  "p.director_pack.f_cut_off": "Dyddiad terfyn (dewisol)",
  "p.director_pack.f_period": "Cyfnod (mis)",
  "p.director_pack.from_schedule": "wedi'i wneud gan yr amserlen fisol",
  "p.director_pack.is_reviewed": "Wedi'i adolygu gan y swyddfa bortffolio.",
  "p.director_pack.is_stale":
    "hen: mae ei ddyddiad terfyn cyn diwedd ei gyfnod",
  "p.director_pack.issue_says":
    "Mae cyhoeddi'n rhewi'r pecyn ac yn dweud wrth ei gynulleidfa. Ni ellir ei ddadwneud; ailgyhoeddiad yw newid diweddarach.",
  "p.director_pack.issue_waits":
    "Gwnaeth yr amserlen fisol y drafft hwn, felly mae'r swyddfa bortffolio'n ei adolygu cyn y gellir ei gyhoeddi.",
  "p.director_pack.issue": "Cyhoeddi'r pecyn",
  "p.director_pack.issued_done": "Wedi'i gyhoeddi.",
  "p.director_pack.not_reviewed": "Heb ei adolygu eto.",
  "p.director_pack.problem_audience": "Dewiswch gynulleidfa.",
  "p.director_pack.problem_cut_off_bad":
    "Ysgrifennwch y dyddiad terfyn fel dyddiad ac amser.",
  "p.director_pack.problem_cut_off_future":
    "Ni all y dyddiad terfyn fod yn y dyfodol.",
  "p.director_pack.problem_cut_off_old":
    "Ni all y dyddiad terfyn fod yn fwy na 400 diwrnod yn ôl.",
  "p.director_pack.problem_note":
    "Dywedwch pam mae fersiwn newydd, mewn o leiaf {min} nod.",
  "p.director_pack.problem_period": "Dewiswch y cyfnod fel mis.",
  "p.director_pack.refused_edit":
    "Mae angen mynediad golygydd pecyn cyfarwyddwyr i ddrafftio, adolygu ac ailgyhoeddi pecyn.",
  "p.director_pack.refused_issue":
    "Mae angen mynediad cyhoeddwr pecyn cyfarwyddwyr i gyhoeddi pecyn.",
  "p.director_pack.reissue_says":
    "Mae ailgyhoeddi'n drafftio'r fersiwn nesaf gyda'ch nodyn; mae'r fersiwn hon yn aros yn ddarllenadwy fel y mae. Ysgrifennwch o leiaf {min} nod.",
  "p.director_pack.reissue": "Ailgyhoeddi gyda nodyn newid",
  "p.director_pack.review": "Nodi ei fod wedi'i adolygu",
  "p.director_pack.reviewed_done": "Wedi'i nodi fel wedi'i adolygu.",
  "p.director_pack.add_schedule_heading": "Ychwanegu amserlen",
  "p.director_pack.add_schedule": "Ychwanegu'r amserlen",
  "p.director_pack.conflict_schedule":
    "Mae gan y gynulleidfa honno amserlen eisoes; newidiwch ei diwrnod yn lle hynny.",
  "p.director_pack.could_not_change_schedule": "Ni newidiwyd yr amserlen.",
  "p.director_pack.could_not_load_schedules":
    "Nid oedd modd llwytho'r amserlenni.",
  "p.director_pack.could_not_load_subscriptions":
    "Nid oedd modd llwytho pa becynnau y cewch wybod amdanynt.",
  "p.director_pack.could_not_subscribe": "Ni chadwyd y newid.",
  "p.director_pack.day_says":
    "Diwrnod o 1 i 28, fel bod pob mis yn ei gynnwys. Y rhediad cyntaf yw'r diwrnod hwnnw nesaf.",
  "p.director_pack.f_day": "Diwrnod o'r mis",
  "p.director_pack.last_drafted":
    "Rhediad olaf {when}: drafftiwyd y pecyn ar gyfer {period}.",
  "p.director_pack.last_run": "Rhediad olaf {when}.",
  "p.director_pack.last_skipped":
    "Rhediad olaf {when}: hepgorwyd {period}, a oedd â phecyn eisoes.",
  "p.director_pack.move_day": "Symud i'r diwrnod hwn",
  "p.director_pack.no_schedules":
    "Nid oes pecyn yn cael ei ddrafftio ar amserlen eto.",
  "p.director_pack.problem_day": "Dewiswch ddiwrnod o'r mis o 1 i 28.",
  "p.director_pack.refused_subscribe":
    "Dim ond am y cynulleidfaoedd y cewch ddarllen eu pecynnau y gallwch gael gwybod.",
  "p.director_pack.schedule_added": "Ychwanegwyd yr amserlen.",
  "p.director_pack.schedule_off":
    "Wedi'i diffodd. Byddai'n drafftio ar ddiwrnod {day} o bob mis.",
  "p.director_pack.schedule_on":
    "Yn drafftio ar ddiwrnod {day} o bob mis; nesaf ar {next}.",
  "p.director_pack.schedule_saved": "Wedi'i chadw.",
  "p.director_pack.schedule_switched_off": "Wedi'i diffodd.",
  "p.director_pack.schedule_switched_on": "Wedi'i throi ymlaen.",
  "p.director_pack.schedule_unchanged":
    "Dyna ei diwrnod eisoes, felly ni anfonwyd dim.",
  "p.director_pack.schedules_intro":
    "Mae pob amserlen yn drafftio pecyn cynulleidfa ar ddiwrnod o bob mis. Nid yw byth yn cyhoeddi un: mae'r swyddfa bortffolio'n adolygu'r drafft a pherson yn ei gyhoeddi.",
  "p.director_pack.schedules_link": "Amserlenni misol",
  "p.director_pack.schedules_title_ppm": "Amserlenni misol — PPM",
  "p.director_pack.schedules_title": "Amserlenni misol",
  "p.director_pack.subs_heading": "Dywedwch wrthyf pan gyhoeddir pecyn",
  "p.director_pack.subs_legend": "Pecynnau i gael gwybod amdanynt",
  "p.director_pack.subs_says":
    "Cewch wybod yn y gwasanaeth, gyda dolen, pan gyhoeddir pecyn ar gyfer cynulleidfa a ddewiswch. Nid yw'r hysbysiad byth yn cynnwys y pecyn ei hun.",
  "p.director_pack.subscribed": "Cewch wybod.",
  "p.director_pack.sweep_heading": "Rhedeg yr hyn sy'n ddyledus nawr",
  "p.director_pack.sweep_result":
    "Wedi'u drafftio: {drafted}; wedi'u hepgor am fod pecyn eisoes: {skipped}.",
  "p.director_pack.sweep_says":
    "Yn drafftio pob pecyn y mae ei ddiwrnod wedi dod ac nad oes ganddo un eto. Ni chyhoeddir dim.",
  "p.director_pack.sweep": "Rhedeg yr amserlenni dyledus",
  "p.director_pack.switch_off": "Diffodd",
  "p.director_pack.switch_on": "Troi ymlaen",
  "p.director_pack.unsubscribed": "Ni chewch wybod mwyach.",
  "p.plans.pid.modules_failed":
    "Nid oedd modd gwirio pa offer y mae'r cynllun hwn yn eu defnyddio, felly rhestrir pob offeryn.",
  "p._layout_svelte.handling_mark": "Marc trin: {mark}",
  "p._layout_svelte.handling_mark_unknown":
    "Marc trin: ni ellid ei wirio. Trinwch y cynllun hwn fel un wedi'i farcio nes ei fod wedi'i wirio.",
  "l.enum.cr_status.draft": "drafft",
  "l.enum.cr_status.submitted": "cyflwynwyd",
  "l.enum.cr_status.under_review": "dan adolygiad",
  "l.enum.cr_status.approved": "cymeradwywyd",
  "l.enum.cr_status.rejected": "gwrthodwyd",
  "l.enum.cr_status.implemented": "gweithredwyd",
  "l.enum.cr_status.withdrawn": "tynnwyd yn ôl",
  "l.enum.cr_kind.scope": "cwmpas",
  "l.enum.cr_kind.schedule": "amserlen",
  "l.enum.cr_kind.cost": "cost",
  "l.enum.cr_kind.quality": "ansawdd",
  "l.enum.cr_kind.other": "arall",
  "p.plan_change_requests.title_ppm": "Ceisiadau newid y cynllun — PPM",
  "p.plan_change_requests.title": "Ceisiadau newid y cynllun",
  "p.plan_change_requests.intro":
    "Y ceisiadau newid ar y cynllun hwn, y mwyaf newydd yn gyntaf. Drafftiwch un a'i olygu tra ei fod yn ddrafft; cyflwynwch ef i gymeradwywr a enwir, nad yw'n chi; mae'r cymeradwywr yn ei adolygu ac yn cofnodi'r penderfyniad gyda rheswm. Gellir tynnu cais agored yn ôl.",
  "p.plan_change_requests.register_link":
    "Ceisiadau newid ar draws pob cynllun",
  "p.plan_change_requests.could_not_load":
    "Methu llwytho ceisiadau newid y cynllun",
  "p.plan_change_requests.could_not_save": "Methu cadw'r cais newid",
  "p.plan_change_requests.steps": "Camau",
  "p.plan_change_requests.draft_heading": "Drafftio cais newid",
  "p.plan_change_requests.edit_heading": "Golygu'r drafft",
  "p.plan_change_requests.f_description": "Disgrifiad (beth sydd i newid)",
  "p.plan_change_requests.f_reason": "Rheswm (pam mae angen y newid)",
  "p.plan_change_requests.f_days":
    "Effaith ar yr amserlen mewn diwrnodau gwaith (mae negatif yn dod â'r diwedd ymlaen; gadewch yn wag os nad yw wedi'i asesu)",
  "p.plan_change_requests.f_cost":
    "Effaith ar y gost (gadewch yn wag os nad yw wedi'i asesu)",
  "p.plan_change_requests.f_currency":
    "Arian cyfred y gost (tair llythyren, er enghraifft EUR)",
  "p.plan_change_requests.f_summary": "Crynodeb o'r effaith",
  "p.plan_change_requests.save_draft": "Cadw'r drafft",
  "p.plan_change_requests.drafted": "Drafftiwyd y cais newid.",
  "p.plan_change_requests.saved": "Cadwyd y drafft.",
  "p.plan_change_requests.problem_title_required":
    "Rhowch deitl i'r cais newid.",
  "p.plan_change_requests.problem_description_required":
    "Dywedwch beth sydd i newid.",
  "p.plan_change_requests.problem_reason_required":
    "Dywedwch pam mae angen y newid.",
  "p.plan_change_requests.problem_days_not_whole":
    "Mae'r effaith ar yr amserlen yn nifer cyfan o ddiwrnodau gwaith.",
  "p.plan_change_requests.problem_days_out_of_range":
    "Rhaid i'r effaith ar yr amserlen fod rhwng -3650 a 3650 diwrnod gwaith.",
  "p.plan_change_requests.problem_cost_not_amount":
    "Nid yw'r effaith ar y gost yn swm.",
  "p.plan_change_requests.problem_cost_needs_currency":
    "Mae angen arian cyfred ar effaith ar y gost.",
  "p.plan_change_requests.problem_currency_needs_cost":
    "Mae angen effaith ar y gost gydag arian cyfred.",
  "p.plan_change_requests.problem_currency_invalid":
    "Cod tair llythyren yw'r arian cyfred, er enghraifft EUR, JPY neu GBP.",
  "p.plan_change_requests.steps_heading": "Camau ar gyfer {title}",
  "p.plan_change_requests.status_now": "Mae bellach yn {status}.",
  "p.plan_change_requests.decided": "Penderfynwyd gan {who} ar {on}: {reason}",
  "p.plan_change_requests.no_steps":
    "Ni ellir cymryd cam arall ar y cais newid hwn.",
  "p.plan_change_requests.who_note":
    "Y gwasanaeth sy'n penderfynu pwy all gymryd pob cam: dim ond y sawl a'i drafftiodd sy'n ei olygu, ei gyflwyno neu ei dynnu'n ôl (gall gweinyddwr hefyd ei dynnu'n ôl), a dim ond y cymeradwywr a enwir sy'n adolygu neu'n penderfynu.",
  "p.plan_change_requests.submit_heading": "Cyflwyno am benderfyniad",
  "p.plan_change_requests.f_approver":
    "Cymeradwywr (cyfeirnod person: neu worker:, nid y sawl a'i drafftiodd)",
  "p.plan_change_requests.submit": "Cyflwyno",
  "p.plan_change_requests.submitted": "Cyflwynwyd y cais newid.",
  "p.plan_change_requests.problem_approver_not_reference":
    "Enwch y cymeradwywr fel cyfeirnod person: neu worker:.",
  "p.plan_change_requests.problem_approver_is_requester":
    "Ni all y cymeradwywr fod y sawl a ofynnodd am y newid.",
  "p.plan_change_requests.review": "Dechrau'r adolygiad",
  "p.plan_change_requests.review_started": "Mae'r adolygiad wedi dechrau.",
  "p.plan_change_requests.decide_heading": "Cofnodi'r penderfyniad",
  "p.plan_change_requests.f_decision": "Penderfyniad",
  "p.plan_change_requests.approve": "Cymeradwyo",
  "p.plan_change_requests.reject": "Gwrthod",
  "p.plan_change_requests.f_decision_reason":
    "Rheswm dros y penderfyniad (o leiaf 10 nod)",
  "p.plan_change_requests.decide": "Cofnodi penderfyniad",
  "p.plan_change_requests.decision_recorded": "Cofnodwyd y penderfyniad.",
  "p.plan_change_requests.problem_decision_reason":
    "Mae angen rheswm o leiaf 10 nod ar benderfyniad.",
  "p.plan_change_requests.withdraw": "Tynnu'r cais newid yn ôl",
  "p.plan_change_requests.withdrawn": "Tynnwyd y cais newid yn ôl.",
  "p.plan_change_requests.close_steps": "Cau'r camau",
  "p.plan_change_requests.refused_requester":
    "Dim ond y sawl a ddrafftiodd y cais newid hwn all wneud hynny.",
  "p.plan_change_requests.refused_withdraw":
    "Dim ond y sawl a ddrafftiodd y cais newid hwn, neu weinyddwr, all ei dynnu'n ôl.",
  "p.plan_change_requests.refused_approver":
    "Dim ond y cymeradwywr a enwir all adolygu neu benderfynu ar y cais newid hwn.",
  "p.plan_change_requests.refused_state":
    "Mae'r cais newid hwn wedi symud ymlaen ac nid yw'r cam hwnnw ar gael iddo mwyach; darllenwyd y rhestr eto.",
  "p.plan_change_requests.refused_invalid":
    "Ni dderbyniodd y gwasanaeth yr hyn a roddwyd: gwiriwch y meysydd a rhowch gynnig arall arni.",
  "p.change_requests.change_requests_ppm": "Ceisiadau newid — PPM",
  "p.change_requests.change_requests": "Ceisiadau newid",
  "p.change_requests.intro":
    "Cynnig rheoledig i newid llinell sylfaen gymeradwy yw cais newid. Mae un cymeradwywr a enwyd, nad yw'n gwneud y cais, yn penderfynu ac yn rhoi rheswm. Yr effeithiau yw'r hyn a nododd y ceisydd; dangosir rhagolwg dim ond pan fydd golygiadau beth-os ynghlwm.",
  "p.change_requests.could_not_load": "Methu llwytho'r ceisiadau newid",
  "p.change_requests.by_status": "Ceisiadau newid yn ôl statws",
  "p.change_requests.awaiting": "Yn aros am benderfyniad",
  "p.change_requests.oldest_open":
    "Yr hynaf sydd ar agor: {title} ({days} diwrnod calendr)",
  "p.change_requests.show": "Dangos",
  "p.change_requests.all_statuses": "Pob statws",
  "p.change_requests.open_only": "Y rhai agored yn unig",
  "p.change_requests.none": "Dim ceisiadau newid wedi'u cofnodi.",
  "p.change_requests.none_match": "Nid oes unrhyw geisiadau newid yn cyfateb.",
  "p.change_requests.loading": "Yn llwytho…",
  "p.change_requests.count_one": "{n} cais newid, y diweddaraf yn gyntaf",
  "p.change_requests.count_two": "{n} gais newid, y diweddaraf yn gyntaf",
  "p.change_requests.count_few": "{n} chais newid, y diweddaraf yn gyntaf",
  "p.change_requests.count_many": "{n} chais newid, y diweddaraf yn gyntaf",
  "p.change_requests.count_other": "{n} cais newid, y diweddaraf yn gyntaf",
  "p.change_requests.title_col": "Cais newid",
  "p.change_requests.kind_col": "Math",
  "p.change_requests.status_col": "Statws",
  "p.change_requests.impact_col": "Effaith a nodwyd",
  "p.change_requests.age_col": "Oedran (diwrnodau calendr)",
  "p.change_requests.approver_col": "Cymeradwywr",
  "p.change_requests.no_approver": "Heb ei enwi eto",
  "p.change_requests.no_impact": "Dim effaith wedi'i nodi",
  "p.change_requests.impact_days": "{days} diwrnod gwaith",
  "p.change_requests.plan_link": "Agor ceisiadau newid y cynllun",
  "p.director_pack.director_packs_ppm": "Pecynnau cyfarwyddwyr — PPM",
  "p.director_pack.director_packs": "Pecynnau cyfarwyddwyr",
  "p.director_pack.intro":
    "Pecyn cyfarwyddwyr yw adroddiad y mis i gyfarwyddwyr, wedi'i ddrafftio unwaith, ei gyhoeddi gan unigolyn a enwir ac yna ei rewi: nid yw pecyn a gyhoeddwyd byth yn newid, a chywiriad yw fersiwn newydd gyda nodyn. Darllenir pob ffigur isod o'r pecyn a gyhoeddwyd; nid oes dim yn cael ei ailgyfrifo yma.",
  "p.director_pack.could_not_load": "Methwyd llwytho'r pecynnau cyfarwyddwyr",
  "p.director_pack.could_not_load_one":
    "Methwyd llwytho'r pecyn cyfarwyddwyr hwn",
  "p.director_pack.loading": "Wrthi'n llwytho…",
  "p.director_pack.none": "Nid oes pecyn cyfarwyddwyr ar gael i chi.",
  "p.director_pack.col_period": "Cyfnod",
  "p.director_pack.col_audience": "Cynulleidfa",
  "p.director_pack.col_version": "Fersiwn",
  "p.director_pack.col_status": "Statws",
  "p.director_pack.col_issued": "Cyhoeddwyd",
  "p.director_pack.status_draft": "drafft",
  "p.director_pack.status_issued": "cyhoeddwyd",
  "p.director_pack.open_pack":
    "Agor y pecyn ar gyfer {period}, {audience}, fersiwn {version}",
  "p.director_pack.all_packs": "Pob pecyn cyfarwyddwyr",
  "p.director_pack.pack_heading": "Pecyn cyfarwyddwyr {period} — {audience}",
  "p.director_pack.version_line":
    "Fersiwn {version} · {status} · toriad {cutoff}",
  "p.director_pack.issued_on": "Cyhoeddwyd {when}",
  "p.director_pack.draft_note":
    "Drafft yw hwn. Nid yw wedi'i gyhoeddi eto, felly nid yw wedi'i rewi.",
  "p.director_pack.change_note": "Nodyn newid: {note}",
  "p.director_pack.previous_pack":
    "O'i gymharu â phecyn {period}, fersiwn {version}.",
  "p.director_pack.download_pdf": "Lawrlwytho fel PDF",
  "p.director_pack.pdf_note":
    "Mae gan y PDF yr un ffigurau ond mae ei eiriau sefydlog yn Saesneg. I gadw iaith arall, argraffwch y dudalen hon.",
  "p.director_pack.basis":
    "Mae'r cofnodion fel yr oeddent pan ddrafftiwyd y pecyn, wedi'u dyddio ar neu cyn y toriad. Nid oes hanes statws gan faterion a cheisiadau newid, felly mae un a gaewyd ar ôl y toriad ond cyn drafftio yn ymddangos fel un caeedig. Mae adran heb ddim i'w ddangos yn dweud hynny; ni ddangosir absenoldeb byth fel sero na gwyrdd.",
  "p.director_pack.s_quality": "Ansawdd data",
  "p.director_pack.s_changed": "Beth sydd wedi newid",
  "p.director_pack.s_map": "Map y portffolio",
  "p.director_pack.s_exceptions": "Eithriadau",
  "p.director_pack.s_gates": "Penderfyniadau porth",
  "p.director_pack.s_funding": "Cyllid",
  "p.director_pack.s_fever": "Siart twymyn clustog",
  "p.director_pack.s_evm": "Gwerth enilledig",
  "p.director_pack.s_benefits": "Buddion",
  "p.director_pack.s_capacity": "Capasiti",
  "p.director_pack.s_issues": "Materion",
  "p.director_pack.s_changes": "Ceisiadau newid",
  "p.director_pack.plans_included": "Cynlluniau a gynhwyswyd: {n}",
  "p.director_pack.plans_left_out":
    "Cynlluniau a adawyd allan am eu bod yn breifat neu wedi'u marcio: {n}",
  "p.director_pack.sections_missing": "Adrannau heb eu hadeiladu eto: {list}",
  "p.director_pack.all_sections": "Mae pob adran o'r pecyn yn bresennol.",
  "p.director_pack.nothing_here": "Dim i'w ddangos yn yr adran hon.",
  "p.director_pack.changed_issues": "Materion agored: {now}, {change}",
  "p.director_pack.changed_changes":
    "Ceisiadau newid yn aros am benderfyniad: {now}, {change}",
  "p.director_pack.changed_was": "oedd {before}",
  "p.director_pack.changed_unchanged": "dim newid",
  "p.director_pack.changed_first": "dim pecyn cynharach i'w gymharu ag ef",
  "p.director_pack.c_programme": "Rhaglen",
  "p.director_pack.c_aim": "Nod strategol",
  "p.director_pack.c_status": "Statws",
  "p.director_pack.c_stage": "Cam",
  "p.director_pack.c_phase": "Cyfnod",
  "p.director_pack.c_confidence": "Hyder cyflawni",
  "p.director_pack.c_trend": "Tuedd",
  "p.director_pack.self_assessed": "hunanasesiad",
  "p.director_pack.stale": "hen",
  "p.director_pack.no_aim": "Dim nod strategol",
  "p.director_pack.c_plan": "Cynllun",
  "p.director_pack.c_worst": "Sgôr waethaf",
  "p.director_pack.c_need": "Penderfyniad sydd ei angen",
  "p.director_pack.c_owner_role": "Perchennog (rôl)",
  "p.director_pack.c_decide_by": "Penderfynu erbyn",
  "p.director_pack.c_hours_open": "Oriau ar agor",
  "p.director_pack.ex_window":
    "Mae eithriad nad yw'n gyflawn o fewn {hours} awr i agor wedi'i dorri.",
  "p.director_pack.ex_open": "Ar agor: {n}",
  "p.director_pack.ex_breached": "Wedi'u torri: {n}",
  "p.director_pack.ex_closed": "Wedi'u cau yn y cyfnod: {n}",
  "p.director_pack.g_passed": "Wedi'u pasio: {n}",
  "p.director_pack.g_failed": "Wedi methu: {n}",
  "p.director_pack.g_deferred": "Wedi'u gohirio: {n}",
  "p.director_pack.g_paused": "Rhaglenni wedi'u hoedi: {n}",
  "p.director_pack.g_stopped": "Rhaglenni wedi'u hatal: {n}",
  "p.director_pack.c_gate": "Porth",
  "p.director_pack.c_decided": "Penderfynwyd",
  "p.director_pack.c_planned": "Wedi'i gynllunio",
  "p.director_pack.c_reason": "Rheswm",
  "p.director_pack.c_days_late": "Diwrnodau'n hwyr",
  "p.director_pack.c_since": "Ers",
  "p.director_pack.c_allocs": "Dyraniadau wedi'u nodi",
  "p.director_pack.reason_hold": "adolygwyd fel dal",
  "p.director_pack.reason_no_review":
    "aeth y dyddiad a gynlluniwyd heibio heb adolygiad",
  "p.director_pack.fy_line":
    "Blwyddyn ariannol {label}, {start} i {end}. Dangosir cyfalaf a refeniw ar wahân, ac ni chaiff arian cyfred byth eu hadio at ei gilydd.",
  "p.director_pack.c_source": "Ffynhonnell ariannu",
  "p.director_pack.c_class": "Dosbarth",
  "p.director_pack.c_budget": "Cyllideb",
  "p.director_pack.c_spend": "Gwariant hyd yma",
  "p.director_pack.c_variance": "Amrywiant",
  "p.director_pack.no_funding_source": "dim ffynhonnell ariannu",
  "p.director_pack.forecast_line":
    "Rhagolwg oes gyfan mewn {currency}: gwirioneddol {actual}, amcangyfrif wrth gwblhau {eac}",
  "p.director_pack.unfunded_lines":
    "Llinellau heb ffynhonnell ariannu: {n}. Llinellau heb ddyddiadau: {dated}.",
  "p.director_pack.c_chain": "Cadwyn wedi'i chwblhau (%)",
  "p.director_pack.c_buffer": "Clustog wedi'i ddefnyddio (%)",
  "p.director_pack.c_zone": "Parth",
  "p.director_pack.c_slip": "Llithriad (diwrnodau)",
  "p.director_pack.c_buffer_days": "Clustog (diwrnodau)",
  "p.director_pack.c_previous": "Pecyn blaenorol",
  "p.director_pack.edge_below": "adferiad: wedi'i dynnu ar yr ymyl isaf",
  "p.director_pack.edge_above": "gorwario: wedi'i dynnu ar yr ymyl uchaf",
  "p.director_pack.fever_none_no_buffer":
    "dim pwynt siart twymyn: nid oes clustog prosiect wedi'i ddatgan",
  "p.director_pack.fever_none_no_baseline":
    "dim pwynt siart twymyn: dim llinell sylfaen amserlen",
  "p.director_pack.fever_none_no_chain":
    "dim pwynt siart twymyn: dim gwaith critigol â hyd i'w fesur",
  "p.director_pack.fever_none_no_forecast":
    "dim pwynt siart twymyn: ni ellir rhagweld yr amserlen nawr",
  "p.director_pack.fever_lines":
    "Llinellau parth (% clustog a ddefnyddiwyd ar 0 % ac ar 100 % o'r gadwyn wedi'i chwblhau): gwyrdd i ambr {ga0} i {ga1}; ambr i goch {ar0} i {ar1}.",
  "p.director_pack.c_bac": "Cyllideb wrth gwblhau",
  "p.director_pack.c_ev": "Gwerth enilledig",
  "p.director_pack.c_ac": "Cost gwirioneddol",
  "p.director_pack.c_spi": "SPI",
  "p.director_pack.c_cpi": "CPI",
  "p.director_pack.below_threshold":
    "O dan y trothwy gwerth enilledig: cyllideb wrth gwblhau {bac}",
  "p.director_pack.no_baseline": "dim llinell sylfaen",
  "p.director_pack.evm_ratio_note":
    "Dangosir SPI a CPI i ddau le; mae gwag yn golygu heb ei ddiffinio, nid sero.",
  "p.director_pack.c_recurrence": "Cylchedd",
  "p.director_pack.c_classification": "Dosbarthiad",
  "p.director_pack.c_claimed": "Hawliwyd",
  "p.director_pack.c_validated": "Wedi'u dilysu",
  "p.director_pack.c_unvalidated": "Hawliwyd, heb eu dilysu",
  "p.director_pack.benefits_note":
    "Hawliad yw'r hyn a wireddwyd ond na chafodd ei ddilysu, nid budd wedi'i ddilysu. Mae symiau cylchol yn flynyddol ac ni chânt byth eu hadio at symiau untro.",
  "p.director_pack.c_pool": "Cronfa sgiliau",
  "p.director_pack.c_demand": "Galw (FTE)",
  "p.director_pack.c_supply": "Cyflenwad (FTE)",
  "p.director_pack.c_gap": "Bwlch (FTE)",
  "p.director_pack.c_month": "Mis",
  "p.director_pack.c_reading": "Darlleniad",
  "p.director_pack.no_pool": "dim cronfa wedi'i neilltuo",
  "p.director_pack.capacity_note":
    "Mae gan bob cell air a symbol yn ogystal â lliw. Nid yw dim cyflenwad wedi'i gofnodi yr un peth â dim capasiti.",
  "p.director_pack.partners_short": "darpariaeth partner o dan yr ymrwymiad",
  "p.director_pack.open_issues": "Materion agored: {n}",
  "p.director_pack.awaiting": "Ceisiadau newid yn aros am benderfyniad: {n}",
  "p.director_pack.dash": "heb ei gofnodi",
  "l.enum.pk_conf.green": "gwyrdd",
  "l.enum.pk_conf.amber_green": "ambr/gwyrdd",
  "l.enum.pk_conf.amber": "ambr",
  "l.enum.pk_conf.amber_red": "ambr/coch",
  "l.enum.pk_conf.red": "coch",
  "l.enum.pk_conf.not_assessed": "heb ei asesu",
  "l.enum.pk_trend.up": "gwella",
  "l.enum.pk_trend.down": "gwaethygu",
  "l.enum.pk_trend.same": "dim newid",
  "l.enum.pk_trend.new": "newydd ei asesu",
  "l.enum.pk_trend.not_assessed": "heb ei asesu",
  "l.enum.pk_trend.no_earlier_pack": "dim pecyn cynharach",
  "l.enum.pk_status.active": "gweithredol",
  "l.enum.pk_status.paused": "wedi'i oedi",
  "l.enum.pk_status.stopped": "wedi'i atal",
  "l.enum.pk_zone.green": "gwyrdd",
  "l.enum.pk_zone.amber": "ambr",
  "l.enum.pk_zone.red": "coch",
  "l.enum.pk_heat.shortfall": "diffyg",
  "l.enum.pk_heat.tight": "tynn",
  "l.enum.pk_heat.enough": "digon",
  "l.enum.pk_heat.no_supply_recorded": "dim cyflenwad wedi'i gofnodi",
  "l.enum.pk_heat.no_demand": "dim galw",
  "l.enum.pk_heat.nothing_recorded": "dim wedi'i gofnodi",
  "l.enum.pk_class.capex": "cyfalaf",
  "l.enum.pk_class.opex": "refeniw",
  "l.enum.pk_class.all": "cyfalaf a refeniw wedi'u cyfuno",
  "l.enum.pk_recur.recurring": "cylchol",
  "l.enum.pk_recur.one_off": "untro",
  "l.enum.pk_recur.not_stated": "heb ei nodi",
  "l.enum.pk_cls.cash_releasing": "yn rhyddhau arian parod",
  "l.enum.pk_cls.non_cash_releasing": "nad yw'n rhyddhau arian parod",
  "l.enum.pk_cls.societal": "cymdeithasol",
  "l.enum.pk_cls.not_stated": "heb ei nodi",
  "l.enum.pk_gate.g0_concept": "G0 cysyniad",
  "l.enum.pk_gate.g1_feasibility": "G1 dichonoldeb",
  "l.enum.pk_gate.g2_definition": "G2 diffiniad",
  "l.enum.pk_gate.g3_delivery": "G3 cyflawni",
  "l.enum.pk_gate.g4_launch": "G4 lansio",
  "l.enum.pk_gate.g5_benefits": "G5 buddion",
  "l.enum.work_class.value_adding": "yn ychwanegu gwerth",
  "l.enum.work_class.necessary_non_value_adding":
    "angenrheidiol, heb ychwanegu gwerth",
  "l.enum.work_class.unnecessary_non_value_adding": "aros neu wastraff",
  "l.enum.kind.unspecified": "dim math",
  "l.enum.gate_decision.merged": "wedi'i gyfuno",
  "l.enum.decision_kind.scenario_commit": "Ymrwymo i senario",
  "l.enum.decision_kind.merge": "Cyfuno cofnodion",
  "l.enum.decision_kind.tranche_release": "Rhyddhau cyllid",
  "l.enum.benefit_status.planned": "wedi'i gynllunio",
  "l.enum.benefit_status.realized": "wedi'i wireddu",
  "l.enum.benefit_status.missed": "wedi'i golli",
  "l.enum.risk_category.delivery": "cyflawni",
  "l.enum.risk_category.tech_debt": "dyled dechnegol",
  "l.enum.risk_category.security": "diogelwch",
  "l.enum.milestone_kind.milestone": "carreg filltir",
  "l.enum.milestone_kind.demo": "arddangosiad",
  "l.enum.milestone_kind.release": "rhyddhau",
  "l.enum.milestone_kind.checkpoint": "pwynt gwirio",
  "l.enum.trigger_kind.plan_phase_changed": "cyfnod y cynllun wedi newid",
  "l.enum.trigger_kind.milestone_due": "carreg filltir yn ddyledus",
  "l.enum.trigger_kind.plan_timeframe_changed":
    "dyddiad gorffen y cynllun wedi newid",
  "l.enum.trigger_kind.milestone_due_changed":
    "dyddiad carreg filltir wedi newid",
  "l.enum.action_kind.propose_reschedule": "cynnig dyddiadau newydd",
  "l.enum.action_kind.shift_dependents": "symud y gwaith sy'n dilyn",
  "l.enum.run_outcome.applied": "wedi'i gymhwyso",
  "l.enum.process_event.step_started": "wedi dechrau",
  "l.enum.process_event.execution_started": "wedi dechrau",
  "l.enum.id_scheme.Uri": "Cyfeiriad gwe neu enw (URI)",
  "l.enum.id_scheme.Uuid": "Dynodwr unigryw (UUID)",
  "l.enum.id_scheme.JiraProjectKey": "Allwedd prosiect Jira",
  "l.enum.id_scheme.AsanaGid": "Rhif Asana",
  "l.enum.id_scheme.TrelloBoardId": "Bwrdd Trello",
  "l.enum.id_scheme.MsProjectId": "Rhif Microsoft Project",
  "l.enum.id_scheme.GitHubProjectId": "Prosiect GitHub",
  "l.enum.id_scheme.LinearId": "Rhif Linear",
  "l.enum.id_scheme.Code": "Cod",
  "l.enum.id_scheme.LocalId": "Rhif lleol",
  "l.enum.calendar_source.plan": "un y cynllun ei hun",
  "l.enum.calendar_source.default": "pob diwrnod o'r wythnos",
  "l.enum.threshold_source.default": "y rhai arferol",
  "l.enum.threshold_source.own": "wedi'u gosod ar gyfer y gwasanaeth hwn",
  "l.enum.health_preset.dcma-default": "gwiriad pedwar pwynt ar ddeg",
  "l.enum.booking.proposed": "wedi'i gynnig",
  "l.enum.booking.committed": "wedi'i ymrwymo",
  "l.enum.radar_ring.adopt": "mabwysiadu",
  "l.enum.radar_ring.trial": "treialu",
  "l.enum.radar_ring.assess": "asesu",
  "l.enum.moscow.must": "rhaid ei gael",
  "l.enum.moscow.should": "dylid ei gael",
  "l.enum.moscow.could": "gellid ei gael",
  "l.enum.moscow.wont": "nid y tro hwn",
  "l.enum.finding.gate_and_release_same_actor":
    "Cofnododd un person adolygiad porth a rhyddhau cyllid ar gyfer yr un cynllun",
  "l.enum.finding.propose_and_decide_same_actor":
    "Gwnaeth un person gynnig a phenderfynu arno",
  "l.enum.finding.merge_without_reason": "Cyfunwyd cofnodion heb roi rheswm",
  "l.enum.finding.overdue_item_without_recent_gate_review":
    "Wedi mynd heibio i'w dyddiad targed, heb adolygiad porth diweddar",
  "l.enum.finding.escalated_risk_without_owner":
    "Nid oes perchennog i risg a uwchgyfeiriwyd",
  "l.enum.finding.risk_past_review_date":
    "Mae risg agored wedi mynd heibio i'w dyddiad adolygu",
  "l.enum.finding.gate_approval_without_approver":
    "Cymeradwywyd porth heb enwi cymeradwywr",
  "l.enum.finding.estate_open_exposure_above_appetite":
    "Mae cyfanswm yr amlygiad agored uwchlaw'r terfyn a ddatganwyd",
  "l.enum.finding.risk_exposure_above_appetite":
    "Mae amlygiad un risg uwchlaw'r terfyn a ddatganwyd",
  "l.enum.constraint.blocked_time": "Amser wedi'i rwystro",
  "l.enum.constraint.status_dominates_wait":
    "Un cyflwr sy'n dal y rhan fwyaf o'r aros",
  "l.enum.constraint.status_wait": "Aros mewn cyflwr",
  "l.enum.constraint.backlog_dwell": "Aros cyn dechrau",
  "l.enum.constraint.rework": "Gwaith wedi'i anfon yn ôl",
  "l.enum.constraint.handoff_heavy": "Llawer o drosglwyddiadau",
  "l.enum.constraint.backfilled_history": "Hanes wedi'i lenwi'n ddiweddarach",
  "p.processes.log_step": "cam {n}: {what}",
  "p.processes.log_run": "y broses: {what}",
  "p.plans.pid.onboarding.open_named": "Agor {title}",
  "p.plans.pid.flow.cycle_time": "O'r dechrau i'r diwedd",
  "p.plans.pid.flow.lead_time": "O'r cais i'r diwedd",
  "p.director_pack.c_currency": "Arian cyfred",
  "p.critical_chain.chain_ppm": "Cadwyn gritigol a byfferau — PPM",
  "p.critical_chain.buffers_ppm": "Rheoli byfferau — PPM",
  "p.critical_chain.pipeline_ppm": "Drwm a phiblinell — PPM",
  "p.critical_chain.loading": "Yn llwytho…",
  "p.critical_chain.yes": "ydy",
  "p.critical_chain.no": "nac ydy",
  "p.critical_chain.zone_green": "gwyrdd",
  "p.critical_chain.zone_amber": "ambr",
  "p.critical_chain.zone_red": "coch",
  "p.critical_chain.zone_none": "dim darlleniad",
  "p.critical_chain.outcome_as_planned": "yn cadw ei ddyddiadau",
  "p.critical_chain.outcome_staggered": "dechrau'n hwyrach",
  "p.critical_chain.outcome_exceeds_drum": "gofyn am fwy nag sydd gan y drwm",
  "p.critical_chain.outcome_no_slot": "dim dechrau'n ffitio",
  "p.critical_chain.advice":
    "Cyngor yw hwn. Nid oes dim wedi'i newid, ac unigolyn sy'n penderfynu beth i'w wneud.",
  "p.critical_chain.link_plan": "Cynllun",
  "p.critical_chain.link_buffers": "Rheoli byfferau",
  "p.critical_chain.link_chain": "Cadwyn gritigol",
  "p.critical_chain.link_critical_path": "Llwybr critigol",
  "p.critical_chain.nav_pipeline": "Drwm a phiblinell",
  "p.critical_chain.chain_h1": "Cadwyn gritigol a byfferau",
  "p.critical_chain.chain_lede":
    "Y gadwyn gritigol yw'r rhediad hiraf o dasgau pan barchir amser pobl: mae'n dilyn dibyniaethau a'r aros am unigolyn sy'n brysur ar dasg arall. Dangosir hi ochr yn ochr â'r llwybr critigol, sy'n dilyn dibyniaethau'n unig; ni chymysgir y ddau byth.",
  "p.critical_chain.chain_h2": "Y gadwyn gritigol",
  "p.critical_chain.no_chain": "Nid oes cadwyn gritigol: {reason}",
  "p.critical_chain.reason_no_assignments":
    "nid oes neb wedi'i neilltuo i dasg anorffenedig, felly nid oes aros am bobl i'w ddilyn",
  "p.critical_chain.reason_no_scheduled_tasks":
    "nid oes amserlen gan unrhyw dasg",
  "p.critical_chain.chain_work": "Diwrnodau gwaith o waith ar y gadwyn: {days}",
  "p.critical_chain.chain_tasks_count": "Tasgau ar y gadwyn: {tasks}",
  "p.critical_chain.chain_finish":
    "Pan barchir amser pobl, mae'r cynllun yn gorffen ar {finish}.",
  "p.critical_chain.chain_delay_none":
    "Nid yw hynny'n hwyrach na diwedd y llwybr critigol.",
  "p.critical_chain.chain_delay":
    "Diwrnodau gwaith yn hwyrach na diwedd y llwybr critigol: {days}",
  "p.critical_chain.crosses_yes":
    "Mae'r gadwyn yn croesi rhwng llwybrau: rhennir unigolyn.",
  "p.critical_chain.crosses_no":
    "Mae'r gadwyn yn aros ar un llwybr: ni rennir unrhyw unigolyn.",
  "p.critical_chain.tied":
    "Mae cadwyn arall yr un mor hir; dangosir y gadwyn hon am ei bod yn dod gyntaf yn y cynllun.",
  "p.critical_chain.timeline_label": "Y gadwyn ar linell amser",
  "p.critical_chain.timeline_caption":
    "Mae pob bar solet yn dasg ar y gadwyn. Bar toredig yw'r byffer prosiect. Mae'r tabl isod yn rhoi'r un ffigurau.",
  "p.critical_chain.col_task": "Tasg",
  "p.critical_chain.col_days": "Diwrnodau gwaith",
  "p.critical_chain.col_start": "Dechrau",
  "p.critical_chain.col_finish": "Gorffen",
  "p.critical_chain.col_held_by": "Wedi'i ddal yn ôl gan",
  "p.critical_chain.col_on_path": "Ar y llwybr critigol",
  "p.critical_chain.held_first": "cyntaf ar y gadwyn",
  "p.critical_chain.held_dep": "dibyniaeth",
  "p.critical_chain.held_person": "unigolyn: {person}",
  "p.critical_chain.held_person_hidden": "unigolyn (cuddiedig)",
  "p.critical_chain.cp_h2": "Y llwybr critigol wrth ei ochr",
  "p.critical_chain.cp_finish": "Mae'r llwybr critigol yn gorffen ar {finish}.",
  "p.critical_chain.cp_none": "Nid oes llwybr critigol i'w ddangos.",
  "p.critical_chain.buffers_h2": "Byfferau",
  "p.critical_chain.buffers_lede":
    "Amserlennir tasgau ar eu hamcangyfrifon ymosodol; cesglir y diogelwch a gymerir o bob tasg yn fyffer. Mae meintiau mewn diwrnodau gwaith. Y rheol: {rule}.",
  "p.critical_chain.rule_cut_and_paste":
    "hanner y diogelwch a dynnwyd (torri a gludo)",
  "p.critical_chain.rule_root_sum_squares":
    "gwreiddyn sgwâr swm sgwariau'r diogelwch a dynnwyd",
  "p.critical_chain.no_buffers": "Nid oes byfferau i'w dangos: {reason}",
  "p.critical_chain.reason_estimates_missing":
    "nid oes amcangyfrif ymosodol a diogel eto gan rai tasgau ar y gadwyn. Cofnodwch hwy drwy'r gwasanaeth amcangyfrifon; nid oes sgrin ar gyfer hynny eto.",
  "p.critical_chain.missing_h3": "Tasgau ar y gadwyn heb y ddau amcangyfrif",
  "p.critical_chain.project_buffer":
    "Byffer prosiect: {days} diwrnod gwaith, yn gwarchod cadwyn sy'n gorffen ar {finish}. Gyda'r byffer y dyddiad yw {with}.",
  "p.critical_chain.project_safety":
    "Diogelwch a dynnwyd o dasgau'r gadwyn: {days} diwrnod gwaith.",
  "p.critical_chain.project_buffer_bar": "Byffer prosiect",
  "p.critical_chain.feeding_h3": "Byfferau bwydo",
  "p.critical_chain.feeding_none":
    "Nid oes cadwyn arall o dasgau'n ymuno â'r gadwyn gritigol.",
  "p.critical_chain.col_feeding_tasks": "Tasgau bwydo",
  "p.critical_chain.col_joins": "Yn ymuno â",
  "p.critical_chain.col_buffer": "Byffer (diwrnodau gwaith)",
  "p.critical_chain.col_room": "Lle cyn yr ymuno (diwrnodau gwaith)",
  "p.critical_chain.col_push": "Byddai'n gwthio'r gadwyn",
  "p.critical_chain.push_yes": "byddai, o {days} diwrnod gwaith",
  "p.critical_chain.unsized": "heb ei feintioli: mae amcangyfrif ar goll",
  "p.critical_chain.resource_h3": "Byfferau adnoddau (rhybuddion parodrwydd)",
  "p.critical_chain.resource_lede":
    "Nid amser yw byffer adnoddau. Nodyn atgoffa ydyw bod yn rhaid i unigolyn fod yn barod cyn i'w dasg ar y gadwyn ddechrau, {lead} diwrnod gwaith ymlaen llaw.",
  "p.critical_chain.col_person": "Unigolyn",
  "p.critical_chain.col_alert_on": "Byddwch yn barod erbyn",
  "p.critical_chain.col_task_starts": "Mae'r dasg yn dechrau",
  "p.critical_chain.hidden": "(cuddiedig)",
  "p.critical_chain.likely_h3":
    "Wedi'u hamserlennu ar eu hyd tebygol (dim amcangyfrif ymosodol)",
  "p.critical_chain.could_not_load_chain": "Methu llwytho'r gadwyn gritigol",
  "p.critical_chain.buffers_h1": "Rheoli byfferau",
  "p.critical_chain.buffers_lede2":
    "Darllenir pob byffer yn erbyn yr amserlen fyw: faint o'r gadwyn sydd wedi'i wneud a faint o'r byffer y mae'r llithriad a ragwelir wedi'i ddefnyddio. Mae byffer yn y coch angen gweithred adfer, y mae unigolyn yn cytuno arni ac yn ei chofnodi.",
  "p.critical_chain.no_plan":
    "Nid oes cynllun byfferau wedi'i rewi ar gyfer y cynllun hwn. Rhewch un pan gytunir ar y gadwyn a'r byfferau; mesurir darlleniadau diweddarach yn ei erbyn.",
  "p.critical_chain.freeze_confirm":
    "Rwyf wedi darllen y gadwyn a'r byfferau ac eisiau eu rhewi fel y cynllun",
  "p.critical_chain.freeze_button": "Rhewi'r cynllun byfferau",
  "p.critical_chain.frozen_on":
    "Mesurir yn erbyn y cynllun byfferau a rewyd ar {date}.",
  "p.critical_chain.alerts_h2": "Rhybuddion",
  "p.critical_chain.alerts_none": "Nid oes unrhyw fyffer yn y coch.",
  "p.critical_chain.alert_project":
    "Mae'r byffer prosiect yn y coch: {consumed}% wedi'i ddefnyddio. Cadwyn: {chain}.",
  "p.critical_chain.alert_feeding":
    "Mae byffer bwydo yn y coch: {consumed}% wedi'i ddefnyddio. Cadwyn: {chain}, yn ymuno â {joins}.",
  "p.critical_chain.needs_action":
    "Ni chofnodwyd unrhyw weithred adfer agored ar gyfer: {buffers}.",
  "p.critical_chain.charts_h2": "Siartiau twymyn",
  "p.critical_chain.project_label": "Byffer prosiect",
  "p.critical_chain.feeding_label": "Byffer bwydo: {chain}",
  "p.critical_chain.axis_x": "Cadwyn wedi'i chwblhau (%)",
  "p.critical_chain.axis_y": "Byffer wedi'i ddefnyddio (%)",
  "p.critical_chain.chart_caption":
    "{buffer}: {zone}; {consumed}% o'r byffer wedi'i ddefnyddio; {done}% o'r gadwyn wedi'i wneud.",
  "p.critical_chain.beyond_edge":
    "Mae'r gwir ffigur y tu allan i'r siart, felly tynnir y pwynt ar yr ymyl.",
  "p.critical_chain.table_h2": "Yr un ffigurau fel tabl",
  "p.critical_chain.col_size": "Byffer (diwrnodau gwaith)",
  "p.critical_chain.col_done": "Cadwyn wedi'i gwneud (%)",
  "p.critical_chain.col_used": "Byffer wedi'i ddefnyddio (%)",
  "p.critical_chain.col_slip": "Llithriad a ragwelir (diwrnodau gwaith)",
  "p.critical_chain.col_zone": "Parth",
  "p.critical_chain.no_point": "Dim darlleniad: {reason}",
  "p.critical_chain.actions_h2": "Gweithredoedd adfer",
  "p.critical_chain.actions_none": "Ni chofnodwyd unrhyw weithred adfer.",
  "p.critical_chain.col_buffer_name": "Byffer",
  "p.critical_chain.col_action": "Gweithred",
  "p.critical_chain.col_owner": "Perchennog",
  "p.critical_chain.col_due": "Erbyn",
  "p.critical_chain.col_status": "Statws",
  "p.critical_chain.status_open": "agored",
  "p.critical_chain.status_done": "wedi'i wneud",
  "p.critical_chain.status_dropped": "wedi'i ollwng",
  "p.critical_chain.mark_done": "Nodi wedi'i wneud",
  "p.critical_chain.drop_action": "Gollwng",
  "p.critical_chain.add_action_h3": "Cofnodi gweithred adfer",
  "p.critical_chain.f_buffer": "Byffer",
  "p.critical_chain.f_action": "Beth fydd yn cael ei wneud",
  "p.critical_chain.f_owner": "Perchennog (cyfeirnod unigolyn)",
  "p.critical_chain.f_due": "Erbyn (dewisol)",
  "p.critical_chain.add_button": "Cofnodi'r weithred",
  "p.critical_chain.snap_h2": "Hanes",
  "p.critical_chain.snap_button": "Cofnodi ciplun nawr",
  "p.critical_chain.snap_none": "Ni chofnodwyd unrhyw giplun.",
  "p.critical_chain.col_snap_date": "Cofnodwyd ar",
  "p.critical_chain.could_not_load_buffers": "Methu llwytho rheoli byfferau",
  "p.critical_chain.could_not_save": "Methu cadw hynny",
  "p.critical_chain.pipeline_h1": "Drwm a phiblinell",
  "p.critical_chain.pipeline_lede":
    "Y drwm yw'r gronfa sgiliau y mae'r portffolio'n dibynnu fwyaf arni. Mae prosiectau sydd â'i hangen ar yr un pryd yn cael eu hamrywio: mae'r gwasanaeth yn cynnig dechreuadau hwyrach, gyda byffer capasiti rhwng prosiectau, ac yn esbonio pob un. Nid yw byth yn symud dyddiad.",
  "p.critical_chain.drum_h2": "Y drwm",
  "p.critical_chain.drum_named":
    "Y drwm yw {name}: a enwyd gan y swyddfa portffolio.",
  "p.critical_chain.drum_overloaded":
    "Y drwm yw {name}: ni enwir cronfa, a'r un hon sydd â'r diffyg mwyaf.",
  "p.critical_chain.no_drum": "Nid oes drwm: {why}",
  "p.critical_chain.set_h3": "Enwi'r drwm",
  "p.critical_chain.pick_pool": "Cronfa sgiliau",
  "p.critical_chain.set_button": "Ei enwi'n drwm",
  "p.critical_chain.clear_button": "Clirio'r enwi",
  "p.critical_chain.capacity":
    "Capasiti'r drwm: {fte} FTE. Byffer capasiti rhwng prosiectau: {days} diwrnod.",
  "p.critical_chain.no_capacity":
    "Nid oes cyflenwad wedi'i gofnodi ar gyfer y drwm yn y ffenestr, felly nid oes dim i amrywio yn ei erbyn.",
  "p.critical_chain.projects_h2": "Dechreuadau arfaethedig",
  "p.critical_chain.projects_none":
    "Nid oes angen y drwm ar unrhyw brosiect yn y ffenestr hon.",
  "p.critical_chain.pipeline_timeline":
    "Defnydd o'r drwm nawr ac fel y cynigir",
  "p.critical_chain.pipeline_timeline_caption":
    "Ar gyfer pob prosiect, y bar uchaf yw pryd mae'n defnyddio'r drwm nawr a'r bar isaf yw pryd y byddai, fel y cynigir. Mae'r tabl isod yn rhoi'r un dyddiadau.",
  "p.critical_chain.bar_now": "nawr",
  "p.critical_chain.bar_proposed": "arfaethedig",
  "p.critical_chain.col_project": "Prosiect",
  "p.critical_chain.col_needs": "Angen y drwm",
  "p.critical_chain.col_peak": "Uchafbwynt (FTE)",
  "p.critical_chain.col_proposal": "Cynnig",
  "p.critical_chain.col_proposed": "Defnydd cyntaf arfaethedig",
  "p.critical_chain.col_delay": "Yn hwyrach o (diwrnodau)",
  "p.critical_chain.col_why": "Pam",
  "p.critical_chain.could_not_load_pipeline": "Methu llwytho'r biblinell",
  "p.start_queue.nav": "Ciw dechrau",
  "p.start_queue.title": "Ciw dechrau — PPM",
  "p.start_queue.h1": "Ciw dechrau",
  "p.start_queue.lede":
    "Rhaglenni a ofynnodd i ddechrau cyflawni ac a gafodd eu gwrthod, yn y drefn y gofynasant. Gwrthodir rhaglen pan fo'r terfyn gwaith ar y gweill yn llawn neu pan fo'r gronfa gyfyngedig yn brin o gyflenwad yn y misoedd i ddod. Nid yw'r drefn byth yn newid, a gall cychwyn fynd rhagddo o hyd gyda diystyru wedi'i gofnodi a rheswm.",
  "p.start_queue.loading": "Wrthi'n llwytho'r ciw…",
  "p.start_queue.none": "Nid oes rhaglen yn aros i ddechrau.",
  "p.start_queue.col_pos": "Safle",
  "p.start_queue.col_prog": "Rhaglen",
  "p.start_queue.col_asked": "Gofynnwyd ar",
  "p.start_queue.col_why": "Pam y gwrthodwyd",
  "p.start_queue.col_act": "Gweithred",
  "p.start_queue.limit":
    "Mae pob un o'r {limit} safle wedi'u cymryd: mae {in_delivery} rhaglen ar y gweill.",
  "p.start_queue.pool":
    "Mae'r gronfa gyfyngedig {pool} yn brin o gyflenwad yn: {months}.",
  "p.start_queue.withdraw": "Tynnu'n ôl {name} o'r ciw",
  "p.start_queue.withdraw_short": "Tynnu'n ôl",
  "p.start_queue.could_not_load": "Methu llwytho'r ciw dechrau",
  "p.start_queue.could_not_withdraw": "Methu tynnu'n ôl o'r ciw",
  "p.table.search": "Hidlo rhesi",
  "p.table.export": "Allforio",
  "p.table.find": "Chwilio",
  "p.table.moved": "Symudwyd {header} i safle {position} o {count}",
  "p.table.copy": "Copïo",
  "p.table.copied": "Copïwyd {rows} rhes i'r clipfwrdd",
  "p.table.copy_failed": "Methu copïo i'r clipfwrdd",
  "p.table.matches": "{matches} o {total} yn cael eu dangos",
  "p.table.search_in": "Chwilio yn",
  "p.table.all_columns": "Pob colofn",
  "p.table.pages": "Tudalennau",
  "p.table.export_csv": "CSV",
  "p.table.export_tsv": "TSV",
  "p.table.export_excel": "Excel",
  "p.table.exported": "Allforiwyd {rows} rhes i {file}",
  "p.table.columns": "Colofnau",
  "p.table.show_column": "Dangos {header}",
  "p.table.resize": "Newid maint colofn {header}",
  "p.table.select_all": "Dewis pob rhes",
  "p.table.select_col": "Dewis",
  "p.table.select_row": "Dewis {row}",
  "p.table.prev": "Tudalen flaenorol",
  "p.table.next": "Tudalen nesaf",
  "p.table.page_status": "Tudalen {page} o {pages} ({rows} rhes)",
  "p.table.page_announce": "Tudalen {page} o {pages}",
  "p.table.sorted": "{header} wedi'i drefnu {direction}",
  "p.table.asc": "esgynnol",
  "p.table.desc": "disgynnol",
  "p.table.none": "heb ei drefnu",
  "p.table.filtered": "Mae {matches} o {total} rhes yn cyfateb",
  "p.table.selected": "Dewiswyd {n} rhes",
  "p.table.empty": "Dim i'w ddangos.",
  "p.demo.tour_title": "Taith arddangos — PPM",
  "p.demo.tour_h1": "Taith arddangos",
  "p.demo.tour_lede":
    "Rydych wedi mewngofnodi fel Example Person. Mae popeth yma'n ddychmygol: gwnaed Awdurdod Trafnidiaeth Northgate, ei bobl, ei arian a'i ddyddiadau ar gyfer yr arddangosiad hwn. Dewiswch unrhyw nodwedd isod a'i defnyddio: gallwch newid pethau, ac nid oes dim yn real.",
  "p.demo.tour_story_h2": "Y stori",
  "p.demo.tour_story":
    "Mae Awdurdod Trafnidiaeth Northgate yn moderneiddio ei rwydwaith rheilffyrdd: signalau newydd, gorsafoedd heb risiau a depo digidol. Deg cynllun, wyth person, pedwar sefydliad, ac ychydig o bethau'n mynd o chwith yn fwriadol, fel bod gan y sgriniau rywbeth i'w ddangos.",
  "p.demo.tour_open": "Agor",
  "p.demo.tour_no_plan":
    "Ni chafwyd hyd i gynllun y Llinell Ogleddol, felly mae'r dolenni i'w dudalennau wedi'u cuddio. Rhedwch yr hadu eto.",
  "p.demo.tour_toc": "Nodweddion",
  "p.demo.g_overview": "Y portffolio ar un olwg",
  "p.demo.g_delivery": "Cyflawni un prosiect (cydgloi'r Llinell Ogleddol)",
  "p.demo.g_risk": "Risgiau, materion a newid",
  "p.demo.g_money": "Arian",
  "p.demo.g_people": "Pobl a chapasiti",
  "p.demo.g_strategy": "Strategaeth a derbyn gwaith",
  "p.demo.g_escalation": "Llywodraethu a chynyddu",
  "p.demo.g_chain": "Cadwyn gritigol",
  "p.demo.g_tools": "Offer",
  "p.demo.f_kanban_t": "Fy mwrdd kanban",
  "p.demo.f_kanban_d":
    "Eich tasgau agored eich hun, mewn colofnau yn ôl statws, o bob prosiect. Symudwch un â'r llygoden neu ei ddewislen; mae statws y dasg yn newid i bawb.",
  "p.demo.f_me_t": "Fy ngwaith",
  "p.demo.f_me_d":
    "Yr un tasgau yn ôl dyddiad dyledus yn eich parth amser eich hun: hwyr, heddiw, yr wythnos hon, yn nes ymlaen.",
  "p.demo.f_plans_t": "Cynlluniau",
  "p.demo.f_plans_d":
    "Deg cynllun dychmygol: un portffolio, tair rhaglen a chwe phrosiect ar gyfer Awdurdod Trafnidiaeth Northgate. Agorwch unrhyw un.",
  "p.demo.f_dashboard_t": "Dangosfwrdd y portffolio",
  "p.demo.f_dashboard_d":
    "Statws yn ôl math a cham, gyda chyfrif coch, ambr a gwyrdd.",
  "p.demo.f_gantt_t": "Gantt",
  "p.demo.f_gantt_d": "Amserlen pob prosiect ar un llinell amser.",
  "p.demo.f_milestones_t": "Cerrig milltir",
  "p.demo.f_milestones_d":
    "Cymeradwyo'r dyluniad, danfon yr offer a mynd yn fyw ar gyfer pob prosiect.",
  "p.demo.f_calendar_t": "Calendr",
  "p.demo.f_calendar_d": "Cerrig milltir a dyddiadau cau fesul mis.",
  "p.demo.f_board_t": "Bwrdd tasgau",
  "p.demo.f_board_d":
    "Wyth tasg o'r arolwg i'r trosglwyddo, mewn colofnau yn ôl statws. Mae un wedi'i rhwystro gan y sicrwydd diogelwch.",
  "p.demo.f_critical_path_t": "Llwybr critigol",
  "p.demo.f_critical_path_d":
    "Y gadwyn o dasgau dibynnol sy'n gosod y dyddiad gorffen.",
  "p.demo.f_earned_value_t": "Gwerth enilledig",
  "p.demo.f_earned_value_d":
    "Gwerth a gynlluniwyd, gwerth enilledig a chost, gyda'r mynegeion amserlen a chost.",
  "p.demo.f_schedule_health_t": "Iechyd yr amserlen",
  "p.demo.f_schedule_health_d":
    "Gwiriadau ar resymeg y cynllun: dolenni coll, tasgau hir, cyfyngiadau.",
  "p.demo.f_wbs_t": "Dadansoddiad gwaith",
  "p.demo.f_wbs_d": "Y prosiect wedi'i rannu'n becynnau gwaith.",
  "p.demo.f_risk_t": "Cofrestr risg",
  "p.demo.f_risk_d":
    "Tri risg ar bob prosiect, wedi'u sgorio yn ôl tebygolrwydd ac effaith.",
  "p.demo.f_issues_t": "Materion",
  "p.demo.f_issues_d":
    "Llwybr cebl wedi'i rwystro, rig prawf wedi'i archebu ddwywaith a thrwydded wedi'i gohirio.",
  "p.demo.f_change_requests_t": "Ceisiadau am newid",
  "p.demo.f_change_requests_d":
    "Cais i symud mynd yn fyw bythefnos, gyda'i effaith ar amserlen a chost, yn aros am gyfarwyddwr y rhaglen.",
  "p.demo.f_joint_risk_t": "Risg cost ac amserlen gyda'i gilydd",
  "p.demo.f_joint_risk_d":
    "Beth mae'r risgiau'n ei wneud i'r dyddiad gorffen a'r gost, gyda'i gilydd.",
  "p.demo.f_financials_t": "Cyllid",
  "p.demo.f_financials_d":
    "Cyllideb, gwariant gwirioneddol a gwahaniaeth ar draws y portffolio.",
  "p.demo.f_cost_risk_t": "Risg cost",
  "p.demo.f_cost_risk_d": "Ystod y gost debygol, gyda'r P50 a'r P80.",
  "p.demo.f_ledger_t": "Cyfriflyfr cyllid",
  "p.demo.f_ledger_d":
    "Grant a chronfa wrth gefn, wedi'u holrhain i'r llinellau cyllideb sy'n tynnu arnynt. Dangosir arian heb ei gynllunio eto ar linell fel un heb ei olrhain.",
  "p.demo.f_costs_t": "Costau ar brosiect",
  "p.demo.f_costs_d":
    "Costau llafur o'r tablau cyfraddau, a chostau eraill fesul tasg.",
  "p.demo.f_resources_t": "Adnoddau",
  "p.demo.f_resources_d":
    "Wyth o bobl ddychmygol, eu rolau a'r hyn y maent wedi'u harchebu arno.",
  "p.demo.f_capacity_t": "Map gwres capasiti",
  "p.demo.f_capacity_d":
    "Cyflenwad a galw yn ôl cronfa sgiliau a mis. Mae misoedd coch yn dangos lle mae peirianwyr signalau yn brin.",
  "p.demo.f_key_persons_t": "Pobl allweddol",
  "p.demo.f_key_persons_d":
    "Pwyntiau methiant sengl: un peiriannydd na all neb ei ddisodli eto, a rôl ag olynydd parod.",
  "p.demo.f_objectives_t": "Amcanion",
  "p.demo.f_objectives_d":
    "Tri amcan, pob un wedi'i glymu wrth y cynlluniau sy'n ei wasanaethu.",
  "p.demo.f_okrs_t": "Nodau a chanlyniadau allweddol",
  "p.demo.f_okrs_d": "Canlyniadau allweddol gyda gwiriadau a hyder.",
  "p.demo.f_kpis_t": "Mesurau allweddol",
  "p.demo.f_kpis_d":
    "Munudau oedi, bodlonrwydd teithwyr a gwariant yn erbyn y cynllun, gyda darlleniad bob mis.",
  "p.demo.f_proposals_t": "Derbyn gwaith",
  "p.demo.f_proposals_d":
    "Pum cynnig ar gamau gwahanol, o ddrafftio i gymeradwyo a gwrthod.",
  "p.demo.f_ideas_t": "Syniadau",
  "p.demo.f_ideas_d":
    "Pedwar syniad gyda phleidleisiau. Trosglwyddwch un yn gynnig.",
  "p.demo.f_scenarios_t": "Senarios",
  "p.demo.f_scenarios_d":
    "Beth sy'n ffitio o dan gap cyllideb os daw'r gwaith signalau yn gyntaf.",
  "p.demo.f_director_packs_t": "Pecynnau cyfarwyddwyr",
  "p.demo.f_director_packs_d":
    "Pecynnau gweithredol a bwrdd ar gyfer Medi, wedi'u cydosod o'r data byw. Agorwch un i weld pob adran.",
  "p.demo.f_organizations_t": "Sefydliadau partner",
  "p.demo.f_organizations_d":
    "Yr awdurdod, ei gwmni cyflawni, partner a chyflenwr.",
  "p.demo.f_milestone_signoffs_t": "Llofnodi cerrig milltir",
  "p.demo.f_milestone_signoffs_d":
    "Mae angen i'r partner a'r cyflenwr lofnodi i fynd yn fyw. Mae'r cyflenwr wedi; nid yw'r partner, felly cyflwynwyd mynd yn fyw ond heb ei gwrdd.",
  "p.demo.f_cutover_t": "Mynd/peidio mynd â'r newid",
  "p.demo.f_cutover_d":
    "Tri maen prawf atal, un wedi'i gwrdd, un cyd-lofnod i mewn. Byddai mynd yn cael ei wrthod, ac mae'r sgrin yn dweud pam.",
  "p.demo.f_deployment_moves_t": "Symud lleoliadau",
  "p.demo.f_deployment_moves_d":
    "Cais i symud dechrau'r gosod bythefnos, gyda'r goblygiadau i dasgau eraill a'i gost llafur, yn aros am gymeradwyaeth.",
  "p.demo.f_start_queue_t": "Ciw dechrau",
  "p.demo.f_start_queue_d":
    "Mae dwy raglen ar y gweill a'r terfyn yw dau, felly mae'r drydedd yn aros yn y ciw, mewn trefn.",
  "p.demo.f_critical_chain_t": "Cadwyn gritigol",
  "p.demo.f_critical_chain_d":
    "Y gadwyn drwy'r tasgau dibynnol a'r bobl y maent yn eu rhannu, gydag amcangyfrifon ymosodol a diogel.",
  "p.demo.f_buffers_t": "Rheoli byfferau",
  "p.demo.f_buffers_d":
    "Y cynllun byffer wedi'i rewi, siartiau twymyn a gweithred adfer.",
  "p.demo.f_pipeline_t": "Drwm a phiblinell",
  "p.demo.f_pipeline_d":
    "Y gronfa sgiliau y mae'r portffolio'n dibynnu fwyaf arni, a dechreuadau amrywiol arfaethedig.",
  "p.demo.f_search_t": "Chwilio",
  "p.demo.f_search_d":
    "Teipiwch yn y chwyddwydr yn yr uwchben. Mae'r ddolen hon yn chwilio am “signal”.",
  "p.demo.f_email_deliveries_t": "Negeseuon e-bost a ddanfonwyd",
  "p.demo.f_email_deliveries_d":
    "Pob e-bost a geisiodd y gwasanaeth ei anfon. Ni anfonir dim o'r arddangosiad, felly mae'r rhestr hon yn wag.",
  "p.demo.f_display_t": "Gosodiadau arddangos",
  "p.demo.f_display_d": "Maint testun, themâu, golwg syml ac iaith.",
  "p.kanban.nav": "Fy mwrdd kanban",
  "p.kanban.title": "Fy mwrdd kanban — PPM",
  "p.kanban.h1": "Fy mwrdd kanban",
  "p.kanban.lede":
    "Eich tasgau agored ar draws pob cynllun, mewn colofnau yn ôl statws. Symudwch gerdyn â'r llygoden, neu pwyswch Enter ar gerdyn i ddewis colofn o ddewislen. Mae symud yn newid statws y dasg i bawb.",
  "p.kanban.board_label": "Eich tasgau yn ôl statws",
  "p.kanban.loading": "Wrthi'n llwytho eich bwrdd…",
  "p.kanban.none": "Nid oes gennych unrhyw dasgau agored.",
  "p.kanban.card_count": "{n} cerdyn",
  "p.kanban.move_button": "Symud {title}",
  "p.kanban.move_menu": "Symud i golofn",
  "p.kanban.moved": "Symudwyd {title} i {column}",
  "p.kanban.due": "dyledus {date}",
  "p.kanban.points": "{n} pwynt",
  "p.kanban.sign_in": "Mewngofnodwch i weld eich bwrdd.",
  "p.kanban.could_not_load": "Methu llwytho eich bwrdd",
  "p.kanban.could_not_move": "Methu symud y dasg; mae'r bwrdd fel yr oedd.",
  "p.kanban.hidden":
    "Nid yw {n} tasg yn cael eu dangos oherwydd nad oes modd i chi ddarllen eu cynlluniau.",
  "p.kanban.states_differ":
    "Nid oes gan eich cynlluniau i gyd yr un cyflyrau. Mae colofn nad yw gan bob cynllun yn enwi ei chynlluniau, a dim ond i gyflwr yn ei chynllun ei hun y gall tasg symud.",
  "p.kanban.in_plans": "Cynlluniau: {n}",
  "p.taskboard.not_in_workflow": "nid yn llif gwaith y cynllun",
  "p.taskboard.at_most": "{n} ar y mwyaf",
  "p.taskboard.over_limit": "▲ dros y terfyn: {n} o {limit}",
  "p.taskboard.move_refused": "Ni all {title} symud i {column}",
  "p.taskboard.states_unread":
    "Ni fu modd darllen rhai o gyflyrau'r cynlluniau eu hunain. Dangosir y rhai safonol ar eu cyfer.",
  "p.dashboard.my_home": "Fy Nhudalen Hafan",
  "p.demo.banner":
    "Arddangosiad yw hwn gyda data dychmygol. Nid oes dim yma'n real.",
  "p.demo.banner_tour": "Dilyn y daith",
  "p.demo.signin_h2": "Arddangosiad",
  "p.demo.signin_lede":
    "Arddangosiad yw'r safle hwn. Mewngofnodwch gydag example@example.com i weld pob nodwedd gyda data dychmygol. Ni anfonir unrhyw e-bost.",
  "p.demo.signin_button": "Mewngofnodi i'r arddangosiad",
  "p.demo.signin_wrong":
    "Dim ond example@example.com y mae'r arddangosiad yn ei dderbyn.",
  "p.search.title": "Chwilio — PPM",
  "p.search.h1": "Chwilio cynlluniau",
  "p.search.lede":
    "Cynlluniau y mae eu henw, eu dynodwyr, eu geiriau allweddol neu eu tagiau yn cyfateb i'ch chwiliad. Nid yw cynlluniau na chewch eu darllen yn cael eu rhestru.",
  "p.search.none_asked": "Teipiwch rywbeth yn y blwch chwilio yn yr uwchben.",
  "p.search.searching": "Wrthi'n chwilio…",
  "p.search.results": "Mae {n} cynllun yn cyfateb i “{q}”.",
  "p.search.no_results": "Nid oes cynllun yn cyfateb i “{q}”.",
  "p.search.could_not_search": "Methu chwilio",
  "p.layout.link_picker": "Tudalennau",
  "p.layout.search_picker": "Chwilio cynlluniau",
  "p.layout.search_input": "Termau chwilio",
  "p.layout.search_submit": "Chwilio",
  "p.layout.lp_home": "Hafan",
  "p.layout.lp_plans": "Cynlluniau",
  "p.layout.lp_dashboard": "Dangosfwrdd",
  "p.layout.lp_milestones": "Cerrig milltir",
  "p.layout.lp_proposals": "Cynigion",
  "p.cutover.link": "Mynd/peidio mynd â'r newid",
  "p.cutover.title": "Mynd/peidio mynd â'r newid — PPM",
  "p.cutover.h1": "Mynd/peidio mynd â'r newid",
  "p.cutover.lede":
    "Y penderfyniad i newid system sy'n hanfodol i ddiogelwch. Mae'r meini prawf atal yn cael eu hysgrifennu a'u cyhoeddi yn gyntaf, ac yna'n cael eu rhewi: mae eu newid yn gwneud fersiwn newydd. Mae mynd angen pob maen prawf wedi'i gwrdd a phob cyd-lofnod gofynnol. Mae peidio mynd, neu oedi er diogelwch, yn benderfyniad a wneir ar y meini prawf; nid yw'n llithriad.",
  "p.cutover.loading": "Wrthi'n llwytho'r penderfyniadau…",
  "p.cutover.none": "Ni ddrafftiwyd unrhyw benderfyniad ynghylch newid.",
  "p.cutover.new_h2": "Drafftio penderfyniad ynghylch newid",
  "p.cutover.new_title": "Teitl",
  "p.cutover.new_criteria":
    "Meini prawf atal, un ar bob llinell (5 i 500 nod yr un)",
  "p.cutover.draft": "Drafftio'r penderfyniad",
  "p.cutover.version": "fersiwn {n}",
  "p.cutover.status_draft": "drafft",
  "p.cutover.status_published": "wedi'i gyhoeddi, meini prawf wedi'u rhewi",
  "p.cutover.status_open": "ar agor ar gyfer y penderfyniad",
  "p.cutover.status_decided": "penderfynwyd",
  "p.cutover.status_superseded": "wedi'i ddisodli",
  "p.cutover.outcome_go": "mynd",
  "p.cutover.outcome_no_go": "peidio mynd",
  "p.cutover.outcome_delay_for_safety": "oedi er diogelwch",
  "p.cutover.decided_line": "Penderfynwyd ar {on}: {outcome}. {why}",
  "p.cutover.criteria_h3": "Meini prawf atal",
  "p.cutover.col_n": "Rhif",
  "p.cutover.col_criterion": "Maen prawf",
  "p.cutover.col_met": "Wedi'i gwrdd",
  "p.cutover.col_evidence": "Tystiolaeth",
  "p.cutover.col_mark": "Marcio",
  "p.cutover.met": "wedi'i gwrdd",
  "p.cutover.not_met": "heb ei gwrdd",
  "p.cutover.evidence": "Tystiolaeth",
  "p.cutover.mark_met": "Marcio wedi'i gwrdd: {name}",
  "p.cutover.mark_unmet": "Marcio heb ei gwrdd: {name}",
  "p.cutover.mark_met_short": "Wedi'i gwrdd",
  "p.cutover.mark_unmet_short": "Heb ei gwrdd",
  "p.cutover.cosign_h3": "Cyd-lofnodion",
  "p.cutover.cosign_signed": "Wedi llofnodi: {roles}.",
  "p.cutover.cosign_missing": "Dal ei angen: {roles}.",
  "p.cutover.cosign_stale":
    "Wedi llofnodi ar gyfer tystiolaeth gynharach, felly mae angen llofnodi eto: {roles}.",
  "p.cutover.cosign_none": "dim",
  "p.cutover.sig_caption": "Llofnodion a roddwyd",
  "p.cutover.col_role": "Rôl",
  "p.cutover.col_signed_at": "Llofnodwyd am",
  "p.cutover.col_digest": "Ôl bys y dystiolaeth",
  "p.cutover.col_state": "Cyflwr",
  "p.cutover.sig_current": "cyfredol",
  "p.cutover.sig_stale": "hen: mae'r dystiolaeth wedi newid ers hynny",
  "p.cutover.sig_no_digest": "heb ei gofnodi",
  "p.cutover.cosign_role":
    "Rôl i lofnodi fel hi (rhaid i'ch tocyn ei chynnwys)",
  "p.cutover.cosign": "Cyd-lofnodi",
  "p.cutover.refused_h3": "Byddai mynd yn cael ei wrthod oherwydd",
  "p.cutover.publish": "Cyhoeddi a rhewi'r meini prawf",
  "p.cutover.open": "Agor y penderfyniad",
  "p.cutover.new_version": "Dechrau fersiwn newydd i newid y meini prawf",
  "p.cutover.decide_h3": "Penderfynu",
  "p.cutover.outcome": "Canlyniad",
  "p.cutover.reason": "Rheswm",
  "p.cutover.decide": "Cofnodi'r penderfyniad",
  "p.cutover.could_not_load": "Methu llwytho'r penderfyniadau",
  "p.cutover.could_not_save": "Methu cadw",
  "p.cutover.cancel_edit": "Rhoi'r gorau i olygu",
  "p.cutover.criteria_frozen":
    "Mae'r penderfyniad hwn wedi'i gyhoeddi, felly mae ei feini prawf wedi'u rhewi: gwnewch fersiwn newydd i'w newid.",
  "p.cutover.criteria_rules":
    "Un maen prawf atal i bob llinell: 1 i 30 ohonynt, pob un yn 5 i 500 nod. Gellir eu newid nes cyhoeddi'r penderfyniad.",
  "p.cutover.criteria_saved": "Cadwyd y meini prawf atal.",
  "p.cutover.criteria_unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.cutover.edit_criteria_label": "Meini prawf atal, un i bob llinell",
  "p.cutover.edit_criteria": "Newid y meini prawf atal",
  "p.cutover.problem_count":
    "Mae angen 1 i 30 maen prawf atal ar benderfyniad.",
  "p.cutover.problem_length":
    "Rhaid i faen prawf atal {line} fod yn 5 i 500 nod.",
  "p.cutover.save_criteria": "Cadw'r meini prawf atal",
  "p.moves.link": "Symud lleoliadau",
  "p.moves.title": "Symud lleoliadau — PPM",
  "p.moves.h1": "Symud lleoliadau",
  "p.moves.lede":
    "Cais i symud dechrau tasg. Nid oes dim yn newid nes bod y cymeradwywr yn ei gymeradwyo. Cyfrifwyd y goblygiadau i dasgau eraill, a'r gost lafur, pan ofynnwyd am y symudiad, drwy redeg yr amserlen gyda'r dyddiad newydd.",
  "p.moves.loading": "Wrthi'n llwytho'r symudiadau…",
  "p.moves.none": "Ni ofynnwyd am unrhyw symudiad.",
  "p.moves.request_h2": "Gofyn am symudiad",
  "p.moves.task": "Tasg",
  "p.moves.new_start": "Dechrau newydd",
  "p.moves.reason": "Rheswm",
  "p.moves.approver": "Cymeradwywr (person:<id> neu role:<enw>, dewisol)",
  "p.moves.request": "Gofyn am y symudiad",
  "p.moves.col_task": "Tasg",
  "p.moves.col_dates": "Dechrau",
  "p.moves.col_reason": "Rheswm",
  "p.moves.col_by": "Gofynnwyd gan",
  "p.moves.col_approver": "Cymeradwywr",
  "p.moves.col_status": "Statws",
  "p.moves.col_knock": "Goblygiadau",
  "p.moves.col_act": "Penderfynu",
  "p.moves.status_requested": "yn aros am y cymeradwywr",
  "p.moves.status_approved": "cymeradwywyd",
  "p.moves.status_refused": "gwrthodwyd",
  "p.moves.knock": "Mae {n} tasg arall yn symud; cost llafur {cost}",
  "p.moves.knock_only": "Mae {n} tasg arall yn symud",
  "p.moves.no_cost": "dim newid yn y gost lafur",
  "p.moves.decision_reason": "Rheswm dros y penderfyniad",
  "p.moves.approve": "Cymeradwyo",
  "p.moves.refuse": "Gwrthod",
  "p.moves.approve_for": "Cymeradwyo symud {name}",
  "p.moves.refuse_for": "Gwrthod symud {name}",
  "p.moves.decided": "{by} ar {on}: {why}",
  "p.moves.by_requester_h2": "Cost goblygiadau yn ôl y sawl a ofynnodd",
  "p.moves.requester_row": "{who}: {n} cais; llafur {cost}",
  "p.moves.could_not_load": "Methu llwytho'r symudiadau",
  "p.moves.could_not_save": "Methu cadw",
  "p.ledger.nav": "Cyfriflyfr cyllid",
  "p.ledger.title": "Cyfriflyfr cyllid — PPM",
  "p.ledger.h1": "Cyfriflyfr cyllid",
  "p.ledger.lede":
    "Pob dyraniad cyllid, wedi'i olrhain i'r llinellau cyllideb sy'n tynnu arno, eu pyrth, y cerrig milltir a gyrhaeddwyd a'r buddion a ddilyswyd. Mae arian a ddyrannwyd ond heb ei gynllunio ar unrhyw linell y cewch ei darllen heb ei olrhain, a dangosir ei swm.",
  "p.ledger.scope":
    "Gwneir creu dyraniadau, mapio codau cost a chysoni allforiad cyllid drwy'r API; mae'r sgrin hon yn darllen y cyfriflyfr.",
  "p.ledger.loading": "Wrthi'n llwytho'r cyfriflyfr…",
  "p.ledger.none": "Ni chofnodwyd unrhyw ddyraniad cyllid.",
  "p.ledger.col_source": "Ffynhonnell gyllid",
  "p.ledger.col_ref": "Cyfeirnod",
  "p.ledger.col_on": "Dyrannwyd ar",
  "p.ledger.col_amount": "Dyrannwyd",
  "p.ledger.col_planned": "Wedi'i gynllunio ar linellau",
  "p.ledger.col_untraced": "Heb ei olrhain",
  "p.ledger.col_lines": "Llinellau",
  "p.ledger.col_act": "Olrhain",
  "p.ledger.trace": "Olrhain {name}",
  "p.ledger.trace_short": "Olrhain",
  "p.ledger.trace_h2": "Beth brynodd {name}",
  "p.ledger.money":
    "Dyrannwyd {allocated}, cynlluniwyd ar linellau {planned}, gwariwyd {spent}, heb ei olrhain {untraced} ({currency}).",
  "p.ledger.gates": "Llinellau â phorth: {gated}. Wedi'u rhyddhau: {released}.",
  "p.ledger.milestones_met": "Cerrig milltir a gyrhaeddwyd: {met} o {total}.",
  "p.ledger.benefits": "Buddion a gofnodwyd: {n}.",
  "p.ledger.validated": "Wedi'i ddilysu mewn {currency}: {amount}",
  "p.ledger.lines_h3": "Llinellau cyllideb",
  "p.ledger.line_plan": "Rhaglen",
  "p.ledger.line_desc": "Disgrifiad",
  "p.ledger.line_planned": "Cynlluniwyd",
  "p.ledger.line_actual": "Gwariwyd",
  "p.ledger.line_gate": "Porth",
  "p.ledger.released": "wedi'i ryddhau",
  "p.ledger.held": "wedi'i ddal",
  "p.ledger.no_gate": "dim porth",
  "p.ledger.could_not_load": "Methu llwytho'r cyfriflyfr",
  "p.ledger.could_not_trace": "Methu olrhain y dyraniad",
  "p.ledger.a_line": "llinell gyllideb (dewiswch ei chynllun uchod i'w gweld)",
  "p.ledger.choose_line": "Dewiswch linell",
  "p.ledger.choose_plan_first": "Dewiswch gynllun uchod yn gyntaf",
  "p.ledger.choose_plan": "Dewiswch gynllun",
  "p.ledger.choose_source": "Dewiswch ffynhonnell gyllid",
  "p.ledger.code_mapped": "Mapiwyd y cod cost.",
  "p.ledger.codes_heading": "Codau cost",
  "p.ledger.codes_says":
    "Mae pob cod cost cyllid yn mapio i un llinell gyllideb, fel y gellir gosod allforyn cyllid ochr yn ochr â'r gofrestr. Mae mapio cod sydd eisoes wedi'i fapio yn ei symud.",
  "p.ledger.could_not_load_lines":
    "Nid oedd modd llwytho llinellau cyllideb y cynllun hwn.",
  "p.ledger.could_not_reconcile": "Nid oedd modd cysoni'r allforyn.",
  "p.ledger.could_not_record": "Ni chofnodwyd y dyraniad.",
  "p.ledger.could_not_save": "Ni chadwyd y newid.",
  "p.ledger.f_allocation": "Dyraniad y mae'n tynnu arno",
  "p.ledger.f_amount": "Swm",
  "p.ledger.f_code_line": "Llinell gyllideb (o'r cynllun uchod)",
  "p.ledger.f_code": "Cod cost",
  "p.ledger.f_csv": "Neu gludo'r allforyn (CSV)",
  "p.ledger.f_currency": "Arian cyfred",
  "p.ledger.f_file": "Ffeil allforyn cyllid (CSV)",
  "p.ledger.f_on": "Dyrannwyd ar",
  "p.ledger.f_plan": "Cynllun",
  "p.ledger.f_reference": "Cyfeirnod (dewisol)",
  "p.ledger.f_source": "Ffynhonnell gyllid",
  "p.ledger.line_detached": "Nid yw'r llinell yn tynnu ar ddyraniad mwyach.",
  "p.ledger.line_drawn": "Mae'r llinell nawr yn tynnu ar y dyraniad hwnnw.",
  "p.ledger.lines_heading":
    "Llinellau cyllideb a'r dyraniadau y maent yn tynnu arnynt",
  "p.ledger.lines_says":
    "Mae llinell yn tynnu ar ddyraniad o'i ffynhonnell gyllid a'i harian cyfred ei hun; gosodwch ei ffynhonnell ar y dudalen Cyllid yn gyntaf.",
  "p.ledger.map_code": "Mapio'r cod cost",
  "p.ledger.matched_heading": "Codau cost a gydweddwyd",
  "p.ledger.matched_line":
    "yn yr allforyn {ledger}, yn y gofrestr {register}, gwahaniaeth {difference}",
  "p.ledger.mismatch_heading": "Rhesi mewn arian cyfred gwahanol i'w llinell",
  "p.ledger.mismatch_line":
    "rhes yn {row}, llinell yn {line}: {amount}, heb ei adio",
  "p.ledger.needs_source": "angen ffynhonnell gyllid yn gyntaf",
  "p.ledger.no_allocation": "Nid yw'n tynnu ar unrhyw ddyraniad",
  "p.ledger.no_codes": "Nid oes cod cost wedi'i fapio eto.",
  "p.ledger.no_lines": "Nid oes gan y cynllun hwn linellau cyllideb.",
  "p.ledger.no_matching_allocation":
    "Dim dyraniad o ffynhonnell ac arian cyfred y llinell hon eto",
  "p.ledger.no_source": "dim ffynhonnell gyllid",
  "p.ledger.not_reconciled":
    "Heb ei gysoni: nid yw rhywbeth yn cyfateb. Ni ysgrifennwyd dim.",
  "p.ledger.problem_amount": "Ysgrifennwch y swm fel rhif uwchlaw 0.",
  "p.ledger.problem_code_line": "Dewiswch y llinell gyllideb ar gyfer y cod.",
  "p.ledger.problem_code": "Mae cod cost rhwng 1 a 60 nod.",
  "p.ledger.problem_currency":
    "Ysgrifennwch yr arian cyfred fel tair llythyren, fel GBP.",
  "p.ledger.problem_date_future": "Ni all dyddiad y dyraniad fod yn y dyfodol.",
  "p.ledger.problem_date": "Dewiswch y dyddiad y'i dyrannwyd.",
  "p.ledger.problem_export_empty":
    "Dewiswch ffeil neu gludo'r allforyn yn gyntaf.",
  "p.ledger.problem_export_header":
    "Rhaid i linell gyntaf yr allforyn enwi cost_code, amount_minor a currency.",
  "p.ledger.problem_export_large": "Mae'r allforyn dros 1 MB: rhannwch ef.",
  "p.ledger.problem_reference": "Gall cyfeirnod fod yn 120 nod ar y mwyaf.",
  "p.ledger.problem_source": "Dewiswch ffynhonnell gyllid.",
  "p.ledger.reconcile_heading": "Cysoni allforyn cyllid",
  "p.ledger.reconcile_says":
    "Edrychir am god cost pob rhes yn y map ac adio ei symiau ochr yn ochr â'r hyn y mae'r gofrestr yn ei ddal fel wedi'i wario ar y llinell. Ni ysgrifennir dim.",
  "p.ledger.reconcile": "Cysoni",
  "p.ledger.reconciled":
    "Wedi'i gysoni: cydweddodd pob rhes â llinell, yn ei harian cyfred, heb wahaniaeth.",
  "p.ledger.record_heading": "Cofnodi dyraniad",
  "p.ledger.record_says":
    "Arian a ddyrannwyd gan ffynhonnell gyllid. Cedwir dyraniadau fel y'u cofnodwyd ac ni chânt byth eu newid.",
  "p.ledger.record": "Cofnodi'r dyraniad",
  "p.ledger.recorded": "Cofnodwyd y dyraniad.",
  "p.ledger.refused_export":
    "Nid oedd modd darllen yr allforyn: mae angen cod cost, swm cyfan mewn unedau lleiaf ac arian cyfred ar bob rhes, heb fwy nag y mae'r gwasanaeth yn ei dderbyn.",
  "p.ledger.refused_line":
    "Ni all y llinell dynnu ar y dyraniad hwnnw: rhaid iddynt fod â'r un ffynhonnell gyllid a'r un arian cyfred.",
  "p.ledger.rows_read_one": "Darllenwyd {n} rhes.",
  "p.ledger.rows_read_two": "Darllenwyd {n} res.",
  "p.ledger.rows_read_other": "Darllenwyd {n} rhes.",
  "p.ledger.to_funding": "Ychwanegu ffynonellau cyllid ar y dudalen Cyllid",
  "p.ledger.unmatched_heading":
    "Codau cost heb eu mapio i linell y gallwch ei darllen",
  "p.signoffs.nav": "Llofnodi cerrig milltir",
  "p.signoffs.title": "Llofnodi cerrig milltir — PPM",
  "p.signoffs.h1": "Llofnodi cerrig milltir",
  "p.signoffs.lede":
    "Mae rhai cerrig milltir yn cael eu cwrdd dim ond pan fydd y sefydliadau partner a enwir wedi'u llofnodi. Cyflwynwyd yw'r sefydliad cyflawni'n dweud ei fod wedi'i wneud; cwrddwyd yw cyflwynwyd gyda phob llofnod mewn grym. Mae llofnod a dynnir yn ôl yn cyfrif fel un sy'n weddill eto.",
  "p.signoffs.loading": "Wrthi'n llwytho'r llofnodion…",
  "p.signoffs.none": "Nid oes angen llofnod partner ar unrhyw garreg filltir.",
  "p.signoffs.totals":
    "Angen llofnod: {n}. Cyflwynwyd: {delivered}. Cwrddwyd: {met}. Cyflwynwyd ond heb ei gwrdd: {gap}. Cwrddwyd, fel cyfran o'r rhai a gyflwynwyd: {share}.",
  "p.signoffs.no_share": "heb ei fesur",
  "p.signoffs.col_milestone": "Carreg filltir",
  "p.signoffs.col_due": "Dyledus",
  "p.signoffs.col_state": "Cyflwr",
  "p.signoffs.col_delivered": "Cyflwynwyd ar",
  "p.signoffs.col_met": "Cwrddwyd ar",
  "p.signoffs.col_outstanding": "Yn aros am",
  "p.signoffs.col_act": "Llofnodi neu dynnu'n ôl",
  "p.signoffs.state_met": "wedi'i gwrdd",
  "p.signoffs.state_delivered_not_met": "cyflwynwyd, heb ei gwrdd",
  "p.signoffs.state_not_delivered": "heb ei gyflwyno",
  "p.signoffs.organization": "Sefydliad",
  "p.signoffs.reason": "Rheswm (ar gyfer tynnu'n ôl)",
  "p.signoffs.sign": "Llofnodi",
  "p.signoffs.withdraw": "Tynnu'n ôl",
  "p.signoffs.sign_for": "Llofnodi {name} fel y sefydliad a ddewiswyd",
  "p.signoffs.withdraw_for": "Tynnu'n ôl llofnod {name}",
  "p.signoffs.not_built":
    "Dewisir pa sefydliadau sydd eu hangen ar garreg filltir ar dudalen lywodraethu pob cynllun; mae'r sgrin hon yn dangos ac yn cofnodi'r llofnodion.",
  "p.signoffs.problem_inactive":
    "Nid yw {name} yn weithredol mwyach, felly ni ellir ei gwneud yn ofynnol: dad-diciwch hi i gadw.",
  "p.signoffs.problem_too_many":
    "Gall carreg filltir ofyn am {max} sefydliad ar y mwyaf.",
  "p.signoffs.required_cancel": "Canslo",
  "p.signoffs.required_change_for": "Newid pwy sy'n gorfod llofnodi {name}",
  "p.signoffs.required_change": "Newid pwy sy'n gorfod llofnodi",
  "p.signoffs.required_cleared":
    "Nid oes angen llofnod partner ar {name} mwyach.",
  "p.signoffs.required_heading": "Llofnod partner",
  "p.signoffs.required_inactive": "{name} (nid yw'n weithredol mwyach)",
  "p.signoffs.required_legend":
    "Sefydliadau sy'n gorfod llofnodi {name} (ar y mwyaf {max})",
  "p.signoffs.required_link": "Cofnodi llofnod",
  "p.signoffs.required_no_orgs": "Nid oes sefydliad gweithredol i'w ddewis.",
  "p.signoffs.required_none": "nid oes angen llofnod partner",
  "p.signoffs.required_save": "Cadw pwy sy'n gorfod llofnodi",
  "p.signoffs.required_saved": "Cadwyd pwy sy'n gorfod llofnodi {name}.",
  "p.signoffs.required_says":
    "Dim ond pan fo pob sefydliad isod wedi llofnodi y mae carreg filltir sydd angen llofnod partner wedi'i chyflawni; mae cyflwyno a chyflawni'n ddyddiadau gwahanol.",
  "p.signoffs.required_signed": "Llofnododd {name} ar {date}",
  "p.signoffs.required_unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.signoffs.required_waiting": "Nid yw {name} wedi llofnodi eto",
  "p.signoffs.could_not_load": "Methu llwytho'r llofnodion",
  "p.signoffs.could_not_save": "Methu cofnodi'r llofnod",
  "p.key_persons.nav": "Pobl allweddol",
  "p.key_persons.title": "Pobl allweddol — PPM",
  "p.key_persons.h1": "Pobl allweddol a phwyntiau methiant sengl",
  "p.key_persons.lede":
    "Y bobl a'r rolau na all y portffolio eu colli heb niwed, pwy fyddai'n cymryd drosodd, a pha mor barod ydynt. Gall rheolwyr adnoddau yn unig ddarllen hwn, oherwydd mae'n ymwneud â phobl a enwir.",
  "p.key_persons.loading": "Wrthi'n llwytho…",
  "p.key_persons.none": "Ni chofnodwyd unrhyw berson na rôl allweddol.",
  "p.key_persons.not_allowed":
    "Gall rheolwyr adnoddau yn unig ddarllen y bobl allweddol.",
  "p.key_persons.add_h2": "Cofnodi person neu rôl allweddol",
  "p.key_persons.subject_kind": "Person neu rôl",
  "p.key_persons.kind_person": "person",
  "p.key_persons.kind_role": "rôl",
  "p.key_persons.subject": "Enw neu rôl",
  "p.key_persons.successor": "Olynydd",
  "p.key_persons.readiness": "Parodrwydd yr olynydd",
  "p.key_persons.ready_ready": "yn barod",
  "p.key_persons.ready_partly": "yn rhannol barod",
  "p.key_persons.ready_none": "ddim yn barod",
  "p.key_persons.note": "Nodyn",
  "p.key_persons.add": "Cofnodi",
  "p.key_persons.col_subject": "Person neu rôl",
  "p.key_persons.col_successor": "Olynydd",
  "p.key_persons.col_ready": "Parodrwydd",
  "p.key_persons.col_note": "Nodyn",
  "p.key_persons.col_act": "Gweithred",
  "p.key_persons.remove": "Dileu {name}",
  "p.key_persons.remove_short": "Dileu",
  "p.key_persons.no_successor": "dim olynydd a enwyd",
  "p.key_persons.contingent_h2": "Gweithwyr wrth gefn",
  "p.key_persons.contingent_note":
    "Pobl a nodir fel llafur wrth gefn, a all adael ar fyr rybudd.",
  "p.key_persons.contingent_none": "Nid oes neb wedi'i nodi fel un wrth gefn.",
  "p.key_persons.contingent_person": "Cyfeirnod person",
  "p.key_persons.contingent_unmark": "Dad-nodi {name}",
  "p.key_persons.mark": "Nodi",
  "p.key_persons.unmark": "Dad-nodi",
  "p.key_persons.could_not_load": "Methu llwytho'r bobl allweddol",
  "p.key_persons.could_not_save": "Methu cadw",
  "p.organizations.nav": "Sefydliadau",
  "p.organizations.title": "Sefydliadau — PPM",
  "p.organizations.h1": "Sefydliadau partner",
  "p.organizations.lede":
    "Y sefydliadau sy'n cyflawni, noddi, cyflenwi neu'n bartner ar y portffolio. Gellir cyfeirio pecyn at sefydliad, gall carreg filltir fod angen ei lofnod, a gall ymrwymo capasiti. Mae ymddeol sefydliad yn cadw ei hanes.",
  "p.organizations.loading": "Wrthi'n llwytho'r sefydliadau…",
  "p.organizations.none": "Nid oes sefydliad wedi'i ychwanegu eto.",
  "p.organizations.add_h2": "Ychwanegu sefydliad",
  "p.organizations.name": "Enw",
  "p.organizations.kind": "Math",
  "p.organizations.add": "Ychwanegu",
  "p.organizations.col_name": "Enw",
  "p.organizations.col_kind": "Math",
  "p.organizations.col_state": "Cyflwr",
  "p.organizations.col_audience": "Cynulleidfa'r pecyn",
  "p.organizations.col_act": "Gweithred",
  "p.organizations.kind_delivery": "cyflawni",
  "p.organizations.kind_partner": "partner cydweithredol",
  "p.organizations.kind_sponsor": "noddwr",
  "p.organizations.kind_supplier": "cyflenwr",
  "p.organizations.active": "gweithredol",
  "p.organizations.retired": "wedi ymddeol",
  "p.organizations.retire": "Ymddeol {name}",
  "p.organizations.restore": "Adfer {name}",
  "p.organizations.retire_short": "Ymddeol",
  "p.organizations.restore_short": "Adfer",
  "p.organizations.could_not_load": "Methu llwytho'r sefydliadau",
  "p.organizations.could_not_save": "Methu cadw'r sefydliad",
  "p.email_deliveries.nav": "Negeseuon e-bost a ddanfonwyd",
  "p.email_deliveries.title": "Negeseuon e-bost a ddanfonwyd — PPM",
  "p.email_deliveries.h1": "Negeseuon e-bost a ddanfonwyd",
  "p.email_deliveries.lede":
    "Pob e-bost a geisiodd y gwasanaeth ei anfon, un rhes ar gyfer pob derbynnydd: a anfonwyd, a yw'n aros i roi cynnig arall arni, neu a fethodd am byth, sawl ymgais a wnaed, a'r gwall diwethaf. Gall gweinyddwyr yn unig ddarllen hwn, oherwydd mae'n cynnwys cyfeiriadau e-bost.",
  "p.email_deliveries.loading": "Wrthi'n llwytho'r negeseuon…",
  "p.email_deliveries.none":
    "Ni anfonwyd nac ymdrechwyd i anfon unrhyw e-bost.",
  "p.email_deliveries.counts":
    "Anfonwyd: {sent}. Yn aros i roi cynnig arall: {retry}. Wedi methu am byth: {failed}.",
  "p.email_deliveries.filter": "Dangos",
  "p.email_deliveries.all": "Pob un",
  "p.email_deliveries.col_recipient": "Derbynnydd",
  "p.email_deliveries.col_subject": "Pwnc",
  "p.email_deliveries.col_status": "Statws",
  "p.email_deliveries.col_attempts": "Ymdrechion",
  "p.email_deliveries.col_error": "Gwall diwethaf",
  "p.email_deliveries.col_next": "Ymgais nesaf",
  "p.email_deliveries.col_sent": "Anfonwyd am",
  "p.email_deliveries.status_queued": "yn y ciw",
  "p.email_deliveries.status_retry": "bydd yn ceisio eto",
  "p.email_deliveries.status_sent": "anfonwyd",
  "p.email_deliveries.status_failed": "methwyd",
  "p.email_deliveries.not_allowed":
    "Gall gweinyddwyr yn unig ddarllen negeseuon e-bost a ddanfonwyd.",
  "p.email_deliveries.could_not_load":
    "Methu llwytho'r negeseuon e-bost a ddanfonwyd",
  "p.director_pack.s_signoffs": "Llofnodi cerrig milltir",
  "p.director_pack.signoffs_note":
    "Mae rhai cerrig milltir yn cael eu cwrdd dim ond pan fydd y sefydliadau partner a enwir wedi'u llofnodi. Cyflwynwyd yw'r sefydliad cyflawni'n dweud ei fod wedi'i wneud; cwrddwyd yw cyflwynwyd gyda phob llofnod mewn grym. Mae llofnod a dynnir yn ôl yn cyfrif fel un sy'n weddill.",
  "p.director_pack.signoffs_totals":
    "Angen llofnod: {n}. Cyflwynwyd: {delivered}. Cwrddwyd: {met}. Cyflwynwyd ond heb ei gwrdd: {gap}. Cwrddwyd, fel cyfran o'r rhai a gyflwynwyd: {share}.",
  "p.director_pack.so_met": "wedi'i gwrdd",
  "p.director_pack.so_delivered_not_met": "wedi'i gyflwyno, heb ei gwrdd",
  "p.director_pack.so_not_delivered": "heb ei gyflwyno",
  "p.director_pack.so_no_share": "dim wedi'i gyflwyno eto",
  "p.director_pack.c_milestone": "Carreg filltir",
  "p.director_pack.c_due": "Erbyn",
  "p.director_pack.c_delivered_on": "Cyflwynwyd ar",
  "p.director_pack.c_met_on": "Cwrddwyd ar",
  "p.director_pack.c_outstanding": "Llofnod yn weddill gan",
  "p.director_pack.c_delivery": "Cyflawni",
  "p.director_pack.dm_not_stated": "heb ei nodi",
  "p.director_pack.dm_central_product": "cynnyrch canolog",
  "p.director_pack.dm_central_platform_local_deployment":
    "platfform canolog, lleoli lleol",
  "p.director_pack.dm_local_programme_central_standards":
    "rhaglen leol, safonau canolog",
  "p.director_pack.dm_owner": "perchennog: {name}",
  "p.director_pack.dm_not_ours": "heb ei gyflawni gan y sefydliad",
  "p.director_pack.s_flow": "Llosgi i fyny a llif (rhaglenni cynnyrch)",
  "p.director_pack.c_scope": "Tasgau a grëwyd",
  "p.director_pack.c_finished": "Tasgau wedi'u gorffen",
  "p.director_pack.c_open": "Tasgau agored",
  "p.director_pack.c_throughput":
    "Wedi'u gorffen yr wythnos (pedair wythnos ddiwethaf)",
  "p.director_pack.c_burnup":
    "Wedi'u gorffen, wythnos wrth wythnos (hynaf yn gyntaf)",
  "p.director_pack.no_flow":
    "{name}: rhaglen cynnyrch heb unrhyw dasgau eto, felly dim llosgi i fyny na llif.",
  "p.director_pack.s_asks": "Ceisiadau allanol a'u cyfaddawdau",
  "p.director_pack.asks_note":
    "Ni ellir cymeradwyo cais gan y noddwr nes iddo enwi'r hyn y mae'n ei ddisodli. Mae hyn yn rhestru'r ceisiadau a godwyd yn y cyfnod.",
  "p.director_pack.asks_count":
    "Ceisiadau a godwyd yn y cyfnod: {n}. Heb gyfaddawd a enwyd eto: {without}.",
  "p.director_pack.ask_none": "dim cyfaddawd wedi'i enwi eto",
  "p.director_pack.c_ask": "Cais",
  "p.director_pack.c_tradeoff": "Yr hyn y mae'n ei ddisodli",
  "p.director_pack.register_line":
    "Rhaglenni â chofrestr gyflawn: {complete} o {n}.",
  "p.director_pack.register_enforced":
    "Ni ryddheir llinell gyllideb, ac ni archebir dyraniad cadarn, ar raglen â chofrestr anghyflawn.",
  "p.director_pack.register_not_enforced":
    "Rhybudd yw cofrestr anghyflawn, nid rhwystr: gall arian symud o hyd, ac archwilir y rhybudd.",
  "p.director_pack.s_register": "Rhaglenni â chofrestr anghyflawn",
  "p.director_pack.c_score": "Cyflawn",
  "p.director_pack.c_missing": "Ar goll",
  "p.director_pack.rf_sro": "uwch berchennog cyfrifol",
  "p.director_pack.rf_partners": "partneriaid",
  "p.director_pack.rf_stage": "cam",
  "p.director_pack.rf_baseline": "llinell sylfaen amserlen",
  "p.director_pack.rf_target_date": "dyddiad targed",
  "p.director_pack.rf_budget": "cyllideb",
  "p.director_pack.rf_funding_source": "ffynhonnell gyllid",
  "p.director_pack.rf_confidence": "hyder cyflawni",
  "p.director_pack.rf_top_risks": "prif risgiau",
  "p.director_pack.rf_dependencies": "dibyniaethau",
  "p.director_pack.s_watermelon": "Mesurau melon dŵr",
  "p.director_pack.wm_note":
    "Gwyrdd ar y tu allan, coch y tu mewn. Darllenir y rhain o'r pecyn hwn a'r pecyn blaenorol a gyhoeddwyd fel y'u storiwyd, heb eu hailgyfrifo. Mae mesur heb ddim i'w fesur yn dweud pam; nid yw'n sero.",
  "p.director_pack.wm_gap": "Hyder hunanasesu ac annibynnol yn anghytuno",
  "p.director_pack.wm_late":
    "Darganfod hwyr: coch neu ambr-coch nawr, gwyrdd yn y pecyn blaenorol",
  "p.director_pack.wm_red":
    "Coch heb unrhyw benderfyniad wedi'i gofnodi yn y cyfnod",
  "p.director_pack.wm_signoff":
    "Cerrig milltir wedi'u cwrdd â llofnod, o'r rhai a gyflwynwyd",
  "p.director_pack.wm_signoff_of":
    "{met} wedi'u cwrdd o {delivered} wedi'u cyflwyno",
  "p.director_pack.wm_not_measured": "heb ei fesur",
  "p.director_pack.c_measure": "Mesur",
  "p.director_pack.c_programmes": "Rhaglenni, neu pam na fesurwyd",
  "p.director_pack.wm_count": "Rhaglenni: {n}",
  "p.director_pack.s_keypeople": "Pobl allweddol a llafur wrth gefn",
  "p.director_pack.kp_note":
    "Cyfrifir pwyntiau methiant sengl yma ac ni chânt eu henwi byth; mae'r gofrestr ei hun ar gyfer rheolwyr adnoddau.",
  "p.director_pack.kp_counts":
    "Pwyntiau methiant sengl: {n} ({people} o bobl, {roles} o rolau). Heb olynydd: {nosucc}. Olynydd yn barod: {ready}; yn rhannol barod: {partly}; ddim yn barod: {none}.",
  "p.director_pack.kp_no_people": "neb yn y gronfa hon",
  "p.director_pack.c_headcount": "Pobl",
  "p.director_pack.c_contingent": "Wrth gefn",
  "p.director_pack.c_contingent_share": "Cyfran wrth gefn",
  "p.director_pack.s_triage": "Didoli a throthwyon",
  "p.director_pack.tr_note":
    "Dangosir didoli diweddaraf pob rhaglen. Mae croesi trothwy yn agor eithriad sydd angen oedi, ailosod, atal neu ddiystyru gyda dyddiad dod i ben; ni chaiff dim ei oedi na'i atal yn awtomatig.",
  "p.director_pack.tr_decisions":
    "Penderfyniadau y cyfnod hwn: oedi {pause}, ailosod {reset}, atal {stop}, diystyru {override}.",
  "p.director_pack.tr_open": "Eithriadau trothwy yn aros am benderfyniad: {n}.",
  "p.director_pack.tr_override_line":
    "Diystyru mewn grym ar gyfer {programme} tan {expiry}.",
  "p.director_pack.tr_finish": "gorffen",
  "p.director_pack.tr_fix": "trwsio",
  "p.director_pack.tr_pause": "oedi",
  "p.director_pack.tr_stop": "atal",
  "p.director_pack.c_outcome": "Didoli",
  "p.director_pack.c_triaged_on": "Didolwyd ar",
  "l.enum.pk_conf.threshold": "trothwy wedi'i groesi",
  "p.director_pack.s_cutovers": "Penderfyniadau newid drosodd",
  "p.director_pack.co_note":
    "Penderfynir ar newid drosodd yn erbyn meini prawf atal a gyhoeddwyd cyn y penderfyniad. Penderfyniad a wneir ar y meini prawf hynny yw na-fynd neu oedi am resymau diogelwch, ac ni chaiff ei gyfrif fel llithriad.",
  "p.director_pack.co_counts":
    "Penderfynwyd yn y cyfnod: mynd {go}, na-fynd {nogo}, oedi am resymau diogelwch {delay}.",
  "p.director_pack.co_go": "mynd ymlaen",
  "p.director_pack.co_no_go": "na-fynd",
  "p.director_pack.co_delay_for_safety": "oedi am resymau diogelwch",
  "p.director_pack.c_cutover": "Newid drosodd",
  "p.director_pack.c_decision": "Penderfyniad",
  "p.director_pack.c_decided_on": "Penderfynwyd ar",
  "p.director_pack.c_signatures": "Llofnodion",
  "p.director_pack.co_sig": "{role}, {at}, ôl bys y dystiolaeth {digest}",
  "p.director_pack.co_sig_stale":
    "{role}, {at}, ôl bys y dystiolaeth {digest} (hen: llofnodwyd cyn i'r dystiolaeth newid)",
  "p.director_pack.co_sig_note":
    "Mae pob llofnod yn dangos nodau cyntaf ôl bys ei dystiolaeth: mae codau sy'n cyfateb yn golygu'r un dystiolaeth. Hen: fe'i rhoddwyd cyn i'r dystiolaeth y seiliwyd y penderfyniad arni newid.",
  "p.director_pack.co_sig_none": "dim",
  "p.director_pack.s_outcomes": "Canlyniadau a dad-ddwysáu",
  "p.director_pack.oc_note":
    "Y lefel ddwysáu yw'r hyn a osododd y noddwr, ac ni chaiff ei gweithio allan yma byth. Mae'r rhediad isod yn cyfrif chwarteri gorffenedig lle mae pob mesur cerdyn sgorio a phob maen prawf wedi'i fodloni; fe'i cynigir i'r sawl sy'n penderfynu.",
  "p.director_pack.oc_level": "Lefel ddwysáu: {level}, wedi'i gosod ar {on}.",
  "p.director_pack.oc_no_level": "Ni chofnodwyd lefel ddwysáu.",
  "p.director_pack.oc_run":
    "Chwarteri olynol wedi'u bodloni: {n}. Mae'r rheol yn gofyn am {need}.",
  "p.director_pack.oc_rule_yes":
    "Mae'r rheol wedi'i bodloni. Mater i'r noddwr yw penderfynu a ddylid disgyn lefel.",
  "p.director_pack.oc_rule_no": "Nid yw'r rheol wedi'i bodloni eto.",
  "p.director_pack.oc_met": "wedi'i fodloni",
  "p.director_pack.oc_not_met": "heb ei fodloni",
  "p.director_pack.oc_missing": "ar goll",
  "p.director_pack.c_quarter": "Chwarter",
  "p.director_pack.c_why": "Pam",
  "p.balance.balance": "Cydbwysedd y portffolio",
  "p.balance.balance_ppm": "Cydbwysedd y portffolio — PPM",
  "p.balance.intro":
    "Ble mae cost arfaethedig, gwerth buddion targed a risg agored pob portffolio o'i gymharu ag eraill, a'r anghydbwysedd sy'n dilyn o'r ffigurau.",
  "p.balance.loading": "Wrthi'n llwytho…",
  "p.balance.could_not_load": "Methu llwytho cydbwysedd y portffolio",
  "p.balance.none":
    "Nid oes cost, gwerth buddion na risg wedi'i gofnodi yn erbyn portffolio eto.",
  "p.balance.currency": "Arian cyfred",
  "p.balance.unassigned": "Dim portffolio",
  "p.balance.caption":
    "Mae pob swigen yn bortffolio. Ar draws: cost arfaethedig mewn {currency}. I fyny: gwerth buddion targed mewn {currency}. Arwynebedd: amlygiad risg agored.",
  "p.balance.axis_cost": "Cost arfaethedig ({currency})",
  "p.balance.axis_value": "Gwerth buddion targed ({currency})",
  "p.balance.imbalances": "Anghydbwysedd",
  "p.balance.no_imbalance":
    "Nid yw'r un o'r rheolau isod yn nodi anghydbwysedd yn y ffigurau hyn.",
  "p.balance.rules":
    "Codir baner pan fydd portffolio yn dal {concentration}% neu fwy o'r gost arfaethedig neu o'r risg agored (gydag o leiaf dau bortffolio), pan fydd ei gyfran o'r gost arfaethedig neu o'r risg {gap} pwynt canran neu fwy uwchlaw ei gyfran o'r gwerth targed, neu pan fydd ganddo gost arfaethedig a dim gwerth targed yn yr arian cyfred a ddewiswyd. Anogaeth i edrych yw baner, nid dyfarniad.",
  "p.balance.flag_cost_concentration":
    "Mae {name} yn dal {percent}% o'r gost arfaethedig.",
  "p.balance.flag_risk_concentration":
    "Mae {name} yn dal {percent}% o'r amlygiad risg agored.",
  "p.balance.flag_cost_ahead_of_value":
    "Mae cyfran {name} o'r gost arfaethedig ymhell uwchlaw ei gyfran o {percent}% o'r gwerth targed.",
  "p.balance.flag_risk_ahead_of_value":
    "Mae cyfran {name} o'r risg agored ymhell uwchlaw ei gyfran o {percent}% o'r gwerth targed.",
  "p.balance.flag_no_value":
    "Mae gan {name} gost arfaethedig ond dim gwerth targed wedi'i gofnodi mewn {currency}.",
  "p.balance.table": "Yr un ffigurau ar ffurf tabl",
  "p.balance.portfolio": "Portffolio",
  "p.balance.cost": "Cost arfaethedig ({currency})",
  "p.balance.value": "Gwerth targed ({currency})",
  "p.balance.risk": "Amlygiad risg agored",
  "p.balance.cost_share": "Cyfran o'r gost",
  "p.balance.value_share": "Cyfran o'r gwerth",
  "p.balance.risk_share": "Cyfran o'r risg",
  "p.balance.flags": "Baneri",
  "p.balance.no_flag": "dim",
  "p.balance.notes":
    "Wedi'i grwpio yn ôl portffolio, nid yn ôl categori na nod strategol: portffolio yw'r unig grwpio y mae cost, gwerth buddion a risg i gyd yn cael eu hadrodd arno. Cost yw'r swm arfaethedig ar linellau cyllideb, gwerth yw targed y buddion a gofnodwyd, a risg yw'r sgôr amlygiad agored; ni chaiff arian mewn gwahanol arian cyfred byth ei adio at ei gilydd.",
  "p.roadmap.title":
    "Map ffordd — effaith, ymdrech a Nawr / Nesaf / Yn ddiweddarach",
  "p.roadmap.h1":
    "Map ffordd: effaith, ymdrech a Nawr / Nesaf / Yn ddiweddarach",
  "p.roadmap.lede":
    "Syniadau agored a chynigion sy'n dal i gael eu penderfynu, wedi'u gosod yn ôl faint maen nhw'n bwysig (effaith) a faint o waith sydd ei angen (ymdrech). Nid oes gan y gwasanaeth effaith nac ymdrech ar gyfer syniad na chynnig, felly rydych chi'n graddio pob un yma; cedwir eich graddau yn y porwr hwn yn unig ac nid ydynt yn cael eu rhannu na'u hanfon i'r gwasanaeth. Ni osodir eitem heb y ddwy radd.",
  "p.roadmap.loading": "Wrthi'n llwytho'r syniadau a'r cynigion…",
  "p.roadmap.matrix_h2": "Matrics effaith ac ymdrech",
  "p.roadmap.matrix_caption":
    "Effaith mewn rhesi, ymdrech mewn colofnau. Mae pob cell yn rhestru'r eitemau a raddiwyd felly.",
  "p.roadmap.impact": "Effaith",
  "p.roadmap.effort": "Ymdrech",
  "p.roadmap.impact_level": "Effaith {level}",
  "p.roadmap.effort_level": "Ymdrech {level}",
  "p.roadmap.level_low": "Isel",
  "p.roadmap.level_medium": "Canolig",
  "p.roadmap.level_high": "Uchel",
  "p.roadmap.rate_h2": "Graddio'r eitemau",
  "p.roadmap.rate_hint":
    "Y tabl hon yw'r ffordd bysellfwrdd i'r fatrics: dewiswch effaith ac ymdrech ar gyfer pob eitem a bydd yn symud yn y fatrics ac yn y rhestrau Nawr / Nesaf / Yn ddiweddarach.",
  "p.roadmap.col_item": "Eitem",
  "p.roadmap.col_type": "Math",
  "p.roadmap.col_horizon": "Pryd",
  "p.roadmap.kind_idea": "Syniad",
  "p.roadmap.kind_proposal": "Cynnig",
  "p.roadmap.not_rated": "Heb ei raddio",
  "p.roadmap.rate_impact": "Effaith {title}",
  "p.roadmap.rate_effort": "Ymdrech {title}",
  "p.roadmap.no_items": "Nid oes syniadau agored na chynigion i'w graddio.",
  "p.roadmap.horizons_h2": "Nawr / Nesaf / Yn ddiweddarach",
  "p.roadmap.horizon_rule":
    "Nawr: mae'r effaith yn uwch na'r ymdrech. Nesaf: mae'r effaith yn hafal i'r ymdrech ac o leiaf canolig. Yn ddiweddarach: popeth arall a raddiwyd. Heb eu graddio eto: dim effaith neu ddim ymdrech wedi'i ddewis.",
  "p.roadmap.h_now": "Nawr",
  "p.roadmap.h_next": "Nesaf",
  "p.roadmap.h_later": "Yn ddiweddarach",
  "p.roadmap.h_unrated": "Heb eu graddio eto",
  "p.roadmap.nothing_here": "Dim byd yma.",
  "p.roadmap.see_ideas": "Gweld syniadau a chynigion ar y map ffordd",
  "p.people_impact.title": "Effaith ar bobl (o'r gwasanaeth gweithlu)",
  "p.people_impact.intro":
    "Cyfrifon yn unig, o'r gwasanaeth gweithlu (WPM), wedi'u gofyn dan eich mewngofnod eich hun. Nid enwir neb ac ni adiir dim.",
  "p.people_impact.ask": "Gofyn i'r gwasanaeth gweithlu",
  "p.people_impact.asking": "Yn gofyn…",
  "p.people_impact.failed": "Nid oedd modd llwytho'r effaith ar bobl.",
  "p.people_impact.not_known": "Ddim yn hysbys.",
  "p.people_impact.source": "O'r gwasanaeth gweithlu, ar {date}.",
  "p.people_impact.unknown": "Ddim yn hysbys: {reason}",
  "p.people_impact.end_sent":
    "Dyddiad gorffen a anfonwyd: {date} (dyddiad targed y cynllun hwn).",
  "p.people_impact.committed": "Pobl wedi'u hymrwymo, fesul cronfa",
  "p.people_impact.ending":
    "Ymrwymiadau cyfnod penodol a chontract sy'n dod i ben cyn y diwedd",
  "p.people_impact.in_no_pool": "Mewn dim cronfa",
  "p.people_impact.end_not_recorded":
    "Dim diwedd wedi'i gofnodi (heb ei gyfrif fel yn dod i ben)",
  "p.people_impact.hidden": "cudd (llai na {floor})",
  "p.people_impact.no_pools": "Dim cronfa i'w dangos.",
  "p.people_impact.part_unknown": "Ddim yn hysbys: {reason}",
  "p.people_impact.over": "Misoedd cronfa wedi'u gor-ymrwymo",
  "p.people_impact.over_counts":
    "Mae {over} o {considered} mis cronfa dros y terfyn; ni ellir dweud am {unknown}.",
  "p.people_impact.no_total":
    "Ni roddir cyfanswm: gall person gyfrif mewn mwy nag un gronfa.",
  "l.enum.pk_heat.supply_undeclared": "argaeledd heb ei ddatgan",
  "l.enum.pk_heat.supply_unknown": "cyflenwad anhysbys",
  "p.capacity_heatmap.nav": "Map gwres capasiti",
  "p.capacity_heatmap.title": "Map gwres capasiti — PPM",
  "p.capacity_heatmap.h1": "Capasiti fesul cronfa sgiliau a mis",
  "p.capacity_heatmap.lede":
    "Mae pob sgwâr yn cymharu'r gwaith a ofynnir gan gronfa sgiliau mewn mis â'r bobl sydd ar gael ar ei gyfer, mewn cyfwerth ag amser llawn (FTE).",
  "p.capacity_heatmap.bridge_note":
    "Mae cronfa sydd wedi'i chysylltu â'r gwasanaeth gweithlu yn cymryd ei chyflenwad oddi yno. Dangosir yr hyn a gofnodwyd yma ar gyfer y gronfa honno wrth ei ochr ac ni chaiff byth ei adio ato. Dangosir mis heb ffigur gan y gwasanaeth gweithlu fel anhysbys, byth fel sero.",
  "p.capacity_heatmap.from": "Mis cyntaf",
  "p.capacity_heatmap.months": "Nifer y misoedd",
  "p.capacity_heatmap.show": "Dangos",
  "p.capacity_heatmap.loading": "Yn llwytho'r map gwres…",
  "p.capacity_heatmap.could_not_load":
    "Nid oedd modd llwytho'r map gwres capasiti.",
  "p.capacity_heatmap.none": "Dim cronfa sgiliau a dim galw i'w dangos.",
  "p.capacity_heatmap.caption":
    "Galw a chyflenwad mewn cyfwerth ag amser llawn, fesul cronfa sgiliau a mis",
  "p.capacity_heatmap.col_pool": "Cronfa sgiliau",
  "p.capacity_heatmap.linked_to": "Wedi'i chysylltu â'r gwasanaeth gweithlu",
  "p.capacity_heatmap.demand": "Galw: {fte}",
  "p.capacity_heatmap.supply": "Cyflenwad: {fte}",
  "p.capacity_heatmap.gap": "Bwlch: {fte}",
  "p.capacity_heatmap.unknown": "anhysbys",
  "p.capacity_heatmap.not_declared": "heb ei ddatgan",
  "p.capacity_heatmap.none_recorded": "dim wedi'i gofnodi",
  "p.capacity_heatmap.source_wpm": "Cyflenwad o'r gwasanaeth gweithlu",
  "p.capacity_heatmap.source_here": "Cyflenwad a gofnodwyd yma",
  "p.capacity_heatmap.peer_live": "Byw, wedi'i gymryd {when}.",
  "p.capacity_heatmap.peer_live_no_time": "Byw.",
  "p.capacity_heatmap.peer_last":
    "Derbyniwyd ddiwethaf {age} (wedi'i gymryd {when}); ddim yn fyw nawr: {reason}",
  "p.capacity_heatmap.peer_hidden":
    "Cudd: mae'r gwasanaeth gweithlu yn cuddio mis sy'n cynnwys llai o weithwyr na'i isafswm.",
  "p.capacity_heatmap.peer_unknown": "Anhysbys: {reason}",
  "p.capacity_heatmap.no_reason":
    "dim ffigur wedi'i dderbyn gan y gwasanaeth gweithlu",
  "p.capacity_heatmap.entered_here":
    "Cofnodwyd yma: {fte} (wedi'i ddangos wrth ei ochr, heb ei adio)",
  "p.capacity_heatmap.entered_here_none": "Cofnodwyd yma: dim",
  "p.capacity_heatmap.partners_short":
    "cyflwynodd partneriaid lai nag a addawyd ganddynt",
  "p.capacity_heatmap.no_pool": "Dim cronfa wedi'i neilltuo",
  "p.capacity_heatmap.key":
    "▲ diffyg · ◆ tynn · ● digon · ○ dim galw · – dim cyflenwad wedi'i gofnodi · ? cyflenwad anhysbys. Mae'r gair bob amser wedi'i ysgrifennu hefyd.",
  "p.capacity_heatmap.every_figure": "Pob ffigur fel tabl",
  "p.capacity_heatmap.table_label": "Capasiti fesul cronfa sgiliau a mis",
  "p.capacity_heatmap.c_pool": "Cronfa sgiliau",
  "p.capacity_heatmap.c_month": "Mis",
  "p.capacity_heatmap.c_reading": "Darlleniad",
  "p.capacity_heatmap.c_demand": "Galw (cyfwerth ag amser llawn)",
  "p.capacity_heatmap.c_supply": "Cyflenwad (cyfwerth ag amser llawn)",
  "p.capacity_heatmap.c_source": "Cyflenwad o",
  "p.capacity_heatmap.c_status": "Darlleniad y gwasanaeth gweithlu",
  "p.capacity_heatmap.c_entered_here": "Cofnodwyd yma",
  "p.capacity_heatmap.see_pools":
    "Cysylltu cronfeydd sgiliau â'r gwasanaeth gweithlu",
  "p.skill_pools.nav": "Cronfeydd sgiliau",
  "p.skill_pools.title": "Cronfeydd sgiliau — PPM",
  "p.skill_pools.h1": "Cronfeydd sgiliau",
  "p.skill_pools.lede":
    "Mae cronfa sgiliau yn grwpio'r rolau a'r sgiliau sy'n gallu gwneud yr un gwaith. Yma gallwch gysylltu cronfa â'r gronfa gyfatebol yn y gwasanaeth gweithlu.",
  "p.skill_pools.rule":
    "Rhaid gosod y cysylltiad ar y ddwy ochr, yma ac yn y gwasanaeth gweithlu, gan berson sy'n gallu gweld y ddau. Nid yw byth yn cael ei baru yn ôl enw. Tra bo cronfa wedi'i chysylltu, daw ei chyflenwad ar y map gwres capasiti o'r gwasanaeth gweithlu ac anfonir ei galw yno.",
  "p.skill_pools.loading": "Yn llwytho'r cronfeydd sgiliau…",
  "p.skill_pools.could_not_load": "Nid oedd modd llwytho'r cronfeydd sgiliau.",
  "p.skill_pools.none": "Nid oes cronfa sgiliau wedi'i chreu eto.",
  "p.skill_pools.col_name": "Enw",
  "p.skill_pools.col_roles": "Rolau",
  "p.skill_pools.col_skills": "Sgiliau",
  "p.skill_pools.col_state": "Cyflwr",
  "p.skill_pools.col_link": "Cronfa'r gwasanaeth gweithlu",
  "p.skill_pools.col_act": "Newid",
  "p.skill_pools.active": "gweithredol",
  "p.skill_pools.retired": "wedi'i hymddeol",
  "p.skill_pools.not_linked": "heb ei chysylltu",
  "p.skill_pools.change_short": "Newid cysylltiad",
  "p.skill_pools.change": "Newid cysylltiad ar gyfer {name}",
  "p.skill_pools.edit_h2": "Cysylltu {name} â'r gwasanaeth gweithlu",
  "p.skill_pools.ref_label": "Rhif adnabod cronfa'r gwasanaeth gweithlu",
  "p.skill_pools.ref_hint":
    "Copïwch ef o'r gronfa yn y gwasanaeth gweithlu: 36 nod, llythrennau bach, gyda chysylltnodau, fel 3f2a8c1e-0b4d-4e6f-9a7b-1c2d3e4f5a6b.",
  "p.skill_pools.ref_invalid":
    "Nid yw hwnnw'n rhif adnabod cronfa'r gwasanaeth gweithlu: rhaid iddo fod yn 36 nod, llythrennau bach, gyda chysylltnodau.",
  "p.skill_pools.save": "Cadw'r cysylltiad",
  "p.skill_pools.clear": "Dileu'r cysylltiad",
  "p.skill_pools.cancel": "Canslo",
  "p.skill_pools.confirm_clear":
    "Dileu'r cysylltiad rhwng {name} a'r gwasanaeth gweithlu? Bydd ei chyflenwad ar y map gwres unwaith eto'n cynnwys yr hyn a gofnodwyd yma. Bydd pob ffigur galw a anfonwyd eisoes i'r gwasanaeth gweithlu ar gyfer y gronfa hon yn cael ei dynnu'n ôl yno (wedi'i anfon fel sero).",
  "p.skill_pools.saved":
    "Mae {name} bellach wedi'i chysylltu â chronfa'r gwasanaeth gweithlu {ref}.",
  "p.skill_pools.cleared":
    "Nid yw {name} wedi'i chysylltu â'r gwasanaeth gweithlu mwyach.",
  "p.skill_pools.taken":
    "Mae cronfa arall yma eisoes wedi'i chysylltu â chronfa'r gwasanaeth gweithlu honno. Dilëwch y cysylltiad hwnnw yn gyntaf: un gronfa yma i bob cronfa yno.",
  "p.skill_pools.invalid":
    "Ni dderbyniodd y gwasanaeth y rhif adnabod hwnnw. Rhaid iddo fod yn rhif adnabod cronfa'r gwasanaeth gweithlu: 36 nod, llythrennau bach, gyda chysylltnodau.",
  "p.skill_pools.missing":
    "Nid yw'r gronfa honno'n bodoli mwyach. Mae'r rhestr wedi'i llwytho eto.",
  "p.skill_pools.could_not_save": "Nid oedd modd newid y cysylltiad.",
  "p.skill_pools.see_heatmap": "Gweld y map gwres capasiti",
  "p.skill_pools.withdrawing":
    "Ffigurau galw sy'n cael eu tynnu'n ôl o gronfa'r gwasanaeth gweithlu yr oedd wedi'i chysylltu â hi: {n}.",
  "p.skill_pools.add_heading": "Ychwanegu cronfa",
  "p.skill_pools.add_says":
    "Mae cronfa'n grwpio rolau adnoddau a sgiliau, fel bod map gwres y capasiti yn cyfrif eu galw a'u cyflenwad unwaith. Mae rôl neu sgìl mewn un gronfa ar y mwyaf.",
  "p.skill_pools.add": "Ychwanegu'r gronfa",
  "p.skill_pools.added": "Ychwanegwyd cronfa {name}.",
  "p.skill_pools.choose_pool": "Dewiswch gronfa",
  "p.skill_pools.clash_item": "{value} (yn {pool})",
  "p.skill_pools.conflict_members":
    "Mae cronfa gyda'r enw hwnnw yn bodoli, neu mae un o'r rolau neu'r sgiliau hyn eisoes mewn cronfa arall.",
  "p.skill_pools.could_not_add": "Ni ychwanegwyd y gronfa.",
  "p.skill_pools.f_name": "Enw'r gronfa",
  "p.skill_pools.f_pool": "Cronfa",
  "p.skill_pools.f_roles": "Rolau",
  "p.skill_pools.f_skills": "Sgiliau",
  "p.skill_pools.list_says":
    "Gwahanwch y rolau neu'r sgiliau â chomas neu linellau newydd; cedwir ailadroddiad unwaith.",
  "p.skill_pools.members_heading": "Newid cronfa",
  "p.skill_pools.members_saved": "Cadwyd rolau a sgiliau {name}.",
  "p.skill_pools.problem_clash": "Eisoes mewn cronfa arall: {list}.",
  "p.skill_pools.problem_name_taken":
    "Mae cronfa gyda'r enw hwnnw yn bodoli eisoes.",
  "p.skill_pools.problem_name": "Mae enw cronfa rhwng 2 a 120 nod.",
  "p.skill_pools.restore": "Adfer y gronfa",
  "p.skill_pools.restored": "Adferwyd cronfa {name}.",
  "p.skill_pools.retire_says":
    "Mae cronfa wedi'i hymddeol yn aros ar y cofnod ac yn cadw ei rolau a'i sgiliau; mae ei hadfer yn ei chyfrif eto.",
  "p.skill_pools.retire": "Ymddeol y gronfa",
  "p.skill_pools.retired_done": "Ymddeolwyd cronfa {name}.",
  "p.skill_pools.save_members": "Cadw'r rolau a'r sgiliau",
  "p.skill_pools.unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.capacity_heatmap.set_commitment": "Gosod ymrwymiad capasiti",
  "p.commitments.title": "Ymrwymiadau capasiti — PPM",
  "p.commitments.h1": "Ymrwymiadau capasiti",
  "p.commitments.lede":
    "Cofnodi capasiti a addawyd i raglen (cyflenwad) neu waith sydd ei angen ar raglen gan gronfa sgiliau (galw), am un mis, mewn cyfwerth ag amser llawn.",
  "p.commitments.bridge_note":
    "Ar gyfer cronfa sydd wedi'i chysylltu â'r gwasanaeth gweithlu, mae ymrwymiad galw hefyd yn anfon cyfanswm galw'r rhaglen ar gyfer y gronfa a'r mis hwnnw yno. Mae cyfanswm o sero yn tynnu'r ffigur yn ôl yno. Nid oes dim yn cael ei ailgynnig: cadwch eto i anfon eto.",
  "p.commitments.see_heatmap": "Gweld y map gwres capasiti",
  "p.commitments.from_plan": "Ymrwymiadau capasiti ar gyfer y rhaglen hon",
  "p.commitments.form_h2": "Gosod ymrwymiad",
  "p.commitments.choose": "Dewiswch…",
  "p.commitments.pool": "Cronfa sgiliau",
  "p.commitments.pool_linked":
    "{name} (wedi'i chysylltu â'r gwasanaeth gweithlu)",
  "p.commitments.pool_hint": "Dim ond cronfeydd gweithredol a restrir.",
  "p.commitments.pool_missing": "Dewiswch gronfa sgiliau.",
  "p.commitments.plan": "Rhaglen",
  "p.commitments.plan_hint":
    "Rhaid i'r cynllun fod yn rhaglen (cynllun o'r math Program).",
  "p.commitments.plan_missing": "Dewiswch raglen.",
  "p.commitments.kind": "Beth sy'n cael ei ymrwymo",
  "p.commitments.kind_demand":
    "Galw: gwaith sydd ei angen ar y rhaglen gan y gronfa",
  "p.commitments.kind_supply": "Cyflenwad: capasiti a addawyd i'r rhaglen",
  "p.commitments.organization": "Sefydliad partner (dewisol)",
  "p.commitments.organization_hint":
    "Gadewch yn wag ar gyfer eich sefydliad eich hun.",
  "p.commitments.month": "Mis",
  "p.commitments.month_hint": "Un mis: blwyddyn a mis.",
  "p.commitments.month_invalid": "Rhowch fis fel blwyddyn a mis.",
  "p.commitments.committed": "Wedi'i ymrwymo (cyfwerth ag amser llawn)",
  "p.commitments.committed_hint":
    "Rhif o 0 i 1000, wedi'i ysgrifennu fel rydych chi'n ysgrifennu rhifau. Mae sero yn tynnu'n ôl ffigur galw a anfonwyd i'r gwasanaeth gweithlu.",
  "p.commitments.delivered":
    "Wedi'i gyflawni (cyfwerth ag amser llawn, dewisol)",
  "p.commitments.delivered_hint":
    "Yr hyn a gyflawnwyd mewn gwirionedd, os yw'n hysbys. Os caiff ei adael yn wag, cedwir ffigur sydd eisoes wedi'i gadw.",
  "p.commitments.fte_invalid":
    "Rhif o 0 i 1000, wedi'i ysgrifennu fel rydych chi'n ysgrifennu rhifau.",
  "p.commitments.note": "Nodyn (dewisol)",
  "p.commitments.note_hint":
    "Os caiff ei adael yn wag, cedwir nodyn sydd eisoes wedi'i gadw.",
  "p.commitments.clear_delivered": "Dileu'r ffigur cyflawni sydd wedi'i gadw",
  "p.commitments.clear_note": "Dileu'r nodyn sydd wedi'i gadw",
  "p.commitments.save": "Cadw'r ymrwymiad",
  "p.commitments.saved": "Wedi'i gadw: {pool}, {plan}, {month}.",
  "p.commitments.not_found":
    "Ni chafwyd hyd i'r rhaglen honno, neu ni allwch ei darllen.",
  "p.commitments.refused":
    "Ni dderbyniodd y gwasanaeth hyn. Rhaid i'r cynllun fod yn rhaglen, y gronfa'n un weithredol, a phob ffigur o 0 i 1000.",
  "p.commitments.could_not_save": "Nid oedd modd cadw'r ymrwymiad.",
  "p.commitments.could_not_load":
    "Nid oedd modd llwytho'r ymrwymiadau capasiti.",
  "p.commitments.loading": "Yn llwytho'r anfoniadau diweddar…",
  "p.commitments.sends_h2": "Anfoniadau diweddar i'r gwasanaeth gweithlu",
  "p.commitments.sends_note":
    "Yr anfoniad diweddaraf ar gyfer pob rhaglen, cronfa a mis, y mwyaf newydd yn gyntaf. Mae anfoniad a ddechreuwyd yn dangos ei ateb yma pan fydd yn cyrraedd: adnewyddwch i'w weld.",
  "p.commitments.refresh": "Adnewyddu",
  "p.commitments.no_sends":
    "Nid oes dim wedi'i anfon i'r gwasanaeth gweithlu eto.",
  "p.commitments.c_pool": "Cronfa sgiliau",
  "p.commitments.c_programme": "Rhaglen",
  "p.commitments.c_month": "Mis",
  "p.commitments.c_sent": "Anfonwyd",
  "p.commitments.c_outcome": "Beth ddigwyddodd",
  "p.commitments.c_at": "Pryd",
  "p.commitments.sent_fte": "{fte} cyfwerth ag amser llawn",
  "p.commitments.sent_withdrawal": "tynnu'n ôl (sero)",
  "p.commitments.sent_nothing": "dim",
  "p.commitments.out_not_sent_at_all":
    "Nid yw'r ymrwymiad hwn yn cael ei anfon i'r gwasanaeth gweithlu: dim ond galw ar gronfa sydd wedi'i chysylltu ag ef sy'n cael ei anfon.",
  "p.commitments.out_none_yet":
    "Nid oes dim wedi'i anfon i'r gwasanaeth gweithlu ar gyfer y rhaglen, y gronfa a'r mis hwn eto.",
  "p.commitments.out_started":
    "Yn anfon {fte} cyfwerth ag amser llawn (cyfanswm y rhaglen ar gyfer y gronfa a'r mis hwn) i'r gwasanaeth gweithlu. Mae ei ateb yn ymddangos o dan Anfoniadau diweddar.",
  "p.commitments.out_started_zero":
    "Yn tynnu ffigur y rhaglen hon ar gyfer y gronfa a'r mis hwn yn ôl o'r gwasanaeth gweithlu, gan fod y cyfanswm bellach yn sero. Mae ei ateb yn ymddangos o dan Anfoniadau diweddar.",
  "p.commitments.out_sent":
    "Cymerodd y gwasanaeth gweithlu {fte} cyfwerth ag amser llawn.",
  "p.commitments.out_sent_zero":
    "Tynnodd y gwasanaeth gweithlu ei ffigur yn ôl ar gyfer y rhaglen, y gronfa a'r mis hwn.",
  "p.commitments.out_duplicate":
    "Roedd y ffigur hwn gan y gwasanaeth gweithlu eisoes; ni newidiodd dim yno.",
  "p.commitments.out_refused":
    "Gwrthododd y gwasanaeth gweithlu hyn. Nid oes dim yn cael ei ailgynnig; cadwch eto i anfon eto.",
  "p.commitments.out_unreachable":
    "Nid oedd modd cyrraedd y gwasanaeth gweithlu, neu ni atebodd mewn pryd. Nid oes dim yn cael ei ailgynnig; cadwch eto i anfon eto.",
  "p.commitments.out_not_configured":
    "Heb ei anfon: nid yw'r gwasanaeth hwn wedi'i osod i gyrraedd y gwasanaeth gweithlu.",
  "p.commitments.out_no_token":
    "Heb ei anfon: nid oedd mewngofnodi i'w drosglwyddo i'r gwasanaeth gweithlu.",
  "p.commitments.out_too_large":
    "Heb ei anfon: mae'r gwasanaeth gweithlu yn cymryd 10 000 cyfwerth ag amser llawn ar y mwyaf.",
  "p.commitments.out_old_zero":
    "Heb ei anfon: sero a gofnodwyd cyn i seroau gael eu hanfon, felly cadwodd y gwasanaeth gweithlu ei ffigur olaf. Cadwch eto i'w dynnu'n ôl.",
  "p.commitments.out_other": "Cofnododd y gwasanaeth: {outcome}.",
  "p.discussion.heading": "Trafodaeth",
  "p.discussion.loading": "Wrthi'n llwytho…",
  "p.discussion.could_not_load_comments": "Nid oedd modd llwytho'r sylwadau.",
  "p.discussion.could_not_load_reactions": "Nid oedd modd llwytho'r ymatebion.",
  "p.discussion.could_not_load_files": "Nid oedd modd llwytho'r ffeiliau.",
  "p.discussion.could_not_load_watch":
    "Nid oedd modd darllen a ydych yn dilyn hwn.",
  "p.discussion.sign_in_to_follow":
    "Mewngofnodwch i ddilyn hwn a chael gwybod am sylwadau a newidiadau newydd.",
  "p.discussion.you_follow":
    "Rydych yn dilyn hwn: cewch wybod am sylwadau a newidiadau newydd.",
  "p.discussion.you_do_not_follow": "Nid ydych yn dilyn hwn.",
  "p.discussion.followers_one": "Mae {n} person yn ei ddilyn.",
  "p.discussion.followers_other": "Mae {n} o bobl yn ei ddilyn.",
  "p.discussion.follow": "Dilyn",
  "p.discussion.unfollow": "Peidio â dilyn",
  "p.discussion.followed": "Rydych bellach yn dilyn hwn.",
  "p.discussion.unfollowed": "Nid ydych yn dilyn hwn mwyach.",
  "p.discussion.reactions_label": "Ymatebion",
  "p.discussion.reaction_named_one": "{reaction}: {n} unigolyn",
  "p.discussion.reaction_named_other": "{reaction}: {n} o bobl",
  "p.discussion.r_thumbs_up": "Bawd i fyny",
  "p.discussion.r_heart": "Calon",
  "p.discussion.r_celebrate": "Dathlu",
  "p.discussion.r_eyes": "Yn edrych arno",
  "p.discussion.r_question": "Cwestiwn",
  "p.discussion.comments_heading": "Sylwadau",
  "p.discussion.no_comments": "Dim sylwadau eto.",
  "p.discussion.no_author": "rhywun heb fewngofnodi",
  "p.discussion.by_at": "Gan {who}, {when}",
  "p.discussion.edited_at": "golygwyd {when}",
  "p.discussion.edit": "Golygu",
  "p.discussion.edit_named": "Golygu'r sylw gan {who}, {when}",
  "p.discussion.delete": "Dileu",
  "p.discussion.delete_named": "Dileu'r sylw gan {who}, {when}",
  "p.discussion.confirm_delete_comment":
    "Dileu'r sylw hwn? Cedwir ei fersiynau cynharach, ond ni fydd neb yn ei weld ar y dudalen eto.",
  "p.discussion.earlier": "Fersiynau cynharach",
  "p.discussion.no_earlier": "Ni chedwir fersiwn cynharach.",
  "p.discussion.replaced_at": "Disodlwyd {when}",
  "p.discussion.f_edit": "Newid y sylw",
  "p.discussion.save_edit": "Cadw'r sylw",
  "p.discussion.cancel": "Canslo",
  "p.discussion.f_comment": "Eich sylw",
  "p.discussion.chars_left": "{n} o {max} nod ar ôl.",
  "p.discussion.chars_over": "{n} nod dros y terfyn o {max}.",
  "p.discussion.post": "Postio'r sylw",
  "p.discussion.posted": "Postiwyd y sylw.",
  "p.discussion.edited": "Newidiwyd y sylw; cedwir ei fersiwn cynharach.",
  "p.discussion.deleted": "Dilëwyd y sylw.",
  "p.discussion.problem_blank": "Ysgrifennwch y sylw yn gyntaf.",
  "p.discussion.problem_too_long": "Gall sylw fod yn 4000 nod ar y mwyaf.",
  "p.discussion.files_heading": "Ffeiliau",
  "p.discussion.files_intro":
    "Caiff ffeiliau a atodir yma eu cadw ar eich cyfrifiadur pan fyddwch yn eu hagor; ni chânt fyth eu dangos y tu mewn i'r dudalen hon.",
  "p.discussion.no_files": "Dim ffeiliau wedi'u hatodi.",
  "p.discussion.file_facts": "{type}, {size}, ychwanegwyd gan {who}, {when}",
  "p.discussion.remove_file": "Tynnu",
  "p.discussion.remove_file_named": "Tynnu'r ffeil {name}",
  "p.discussion.confirm_remove_file":
    "Tynnu'r ffeil {name}? Ni all neb ei lawrlwytho o'r fan hon eto.",
  "p.discussion.removed_file": "Tynnwyd y ffeil {name}.",
  "p.discussion.f_file": "Ffeil i'w hatodi",
  "p.discussion.files_rules":
    "PDF, delwedd (PNG, JPEG, GIF neu WebP), testun plaen, CSV, Markdown, JSON, neu ffeil Word, Excel neu PowerPoint, o 10 MB ar y mwyaf. Gwrthodir tudalennau gwe, lluniadau SVG, archifau a rhaglenni.",
  "p.discussion.attach": "Atodi'r ffeil",
  "p.discussion.attached": "Atodwyd y ffeil {name}.",
  "p.discussion.problem_choose_file": "Dewiswch ffeil yn gyntaf.",
  "p.discussion.problem_empty": "Mae'r ffeil honno'n wag.",
  "p.discussion.problem_too_large":
    "Mae'r ffeil honno dros 10 MB, y terfyn ar gyfer un ffeil.",
  "p.discussion.problem_type":
    "Ni ellir atodi'r math hwnnw o ffeil. Mae'r rhestr isod yn dweud pa fathau a all.",
  "p.discussion.type_pdf": "Dogfen PDF",
  "p.discussion.type_png": "Delwedd PNG",
  "p.discussion.type_jpeg": "Delwedd JPEG",
  "p.discussion.type_gif": "Delwedd GIF",
  "p.discussion.type_webp": "Delwedd WebP",
  "p.discussion.type_text": "testun plaen",
  "p.discussion.type_csv": "tabl CSV",
  "p.discussion.type_markdown": "testun Markdown",
  "p.discussion.type_json": "data JSON",
  "p.discussion.type_word": "dogfen Word",
  "p.discussion.type_excel": "llyfr gwaith Excel",
  "p.discussion.type_powerpoint": "sleidiau PowerPoint",
  "p.discussion.size_b": "{n} beit",
  "p.discussion.size_kb": "{n} cilobeit",
  "p.discussion.size_mb": "{n} megabeit",
  "p.discussion.refused_sign_in":
    "Mewngofnodwch yn gyntaf: nid yw'r gwasanaeth yn gwybod pwy ydych chi.",
  "p.discussion.refused_not_author":
    "Dim ond y person a ysgrifennodd sylw a gaiff ei newid neu ei ddileu.",
  "p.discussion.refused_not_uploader":
    "Dim ond y person a atododd ffeil, neu weinyddwr, a gaiff ei thynnu.",
  "p.discussion.refused_forbidden": "Ni chewch ddarllen na newid hwn.",
  "p.discussion.refused_comment_gone":
    "Mae'r sylw hwnnw wedi mynd; darllenwyd y sylwadau eto.",
  "p.discussion.refused_file_gone":
    "Roedd y ffeil honno eisoes wedi'i thynnu; darllenwyd y ffeiliau eto.",
  "p.discussion.refused_gone":
    "Nid oedd modd dod o hyd i hwn: efallai ei fod wedi'i dynnu, neu na chewch ei weld.",
  "p.discussion.refused_comment_invalid":
    "Ni dderbyniodd y gwasanaeth y sylw: ni chaiff fod yn wag, a gall fod yn 4000 nod ar y mwyaf.",
  "p.discussion.refused_file_invalid":
    "Ni dderbyniodd y gwasanaeth y ffeil: ni phasiodd ei math, ei maint, neu ei chynnwys y gwiriadau (rhaid i ffeil fod yr hyn y mae ei math yn ei ddweud, ac ni dderbynnir rhaglen).",
  "p.discussion.refused_too_large": "Mae'r ffeil yn rhy fawr i'w hanfon.",
  "p.discussion.refused_scan_unavailable":
    "Ni atodwyd y ffeil: ni atebodd y sganiwr maleiswedd. Rhowch gynnig arall arni yn nes ymlaen.",
  "p.me.timesheet_link": "Fy nhaflen amser",
  "p.me.timesheet_note":
    "— eich amser fesul diwrnod a chynllun, wythnos wrth wythnos, ac anfon wythnos i'w chymeradwyo.",
  "p.timesheet.title_ppm": "Fy nhaflen amser — PPM",
  "p.timesheet.heading": "Fy nhaflen amser",
  "p.timesheet.back": "← Fy ngwaith",
  "p.timesheet.intro":
    "Yr amser a gofnodwyd gennych am un wythnos, fesul diwrnod a chynllun, mewn oriau a munudau, gydag amser y gellir ei filio ac amser na ellir ei filio bob amser ar wahân. Anfonwch wythnos orffenedig i'w chymeradwyo; unwaith y caiff ei chymeradwyo mae'n derfynol, ac ni ellir cofnodi rhagor o amser ynddi.",
  "p.timesheet.loading": "Yn llwytho…",
  "p.timesheet.week_nav": "Dewis yr wythnos",
  "p.timesheet.previous_week": "Yr wythnos flaenorol",
  "p.timesheet.this_week": "Yr wythnos hon",
  "p.timesheet.next_week": "Yr wythnos nesaf",
  "p.timesheet.f_week": "Wythnos, fel 2026-W46",
  "p.timesheet.show_week": "Dangos yr wythnos",
  "p.timesheet.week_hint":
    "Mae wythnosau'n rhedeg o ddydd Llun i ddydd Sul ac wedi'u rhifo yn ôl y safon ryngwladol, beth bynnag yw diwrnod cyntaf eich wythnos. Heddiw yw {today} yn eich cylchfa amser chi, {tz}.",
  "p.timesheet.problem_week":
    "Nid wythnos yw honno: ysgrifennwch y flwyddyn, ‘-W’ a rhif yr wythnos, fel 2026-W46.",
  "p.timesheet.mine_heading": "Eich wythnos {week}",
  "p.timesheet.mine_caption":
    "Eich amser yn wythnos {week}, fesul cynllun a diwrnod",
  "p.timesheet.status_open": "Ar agor: heb ei hanfon i'w chymeradwyo eto",
  "p.timesheet.status_submitted":
    "Wedi'i hanfon i'w chymeradwyo: yn aros am benderfyniad",
  "p.timesheet.status_approved":
    "Wedi'i chymeradwyo: terfynol, ac wedi'i chloi rhag amser newydd",
  "p.timesheet.status_rejected":
    "Wedi'i hanfon yn ôl: newidiwch hi a'i hanfon eto",
  "p.timesheet.rejected_because": "meddai'r cymeradwywr: {comment}",
  "p.timesheet.decision_comment": "gyda'r nodyn: {comment}",
  "p.timesheet.no_entries":
    "Does dim amser wedi'i gofnodi yn yr wythnos hon, felly does dim cyfanswm.",
  "p.timesheet.col_plan": "Enw'r cynllun",
  "p.timesheet.col_total": "Cyfanswm",
  "p.timesheet.col_billable": "Gellir ei filio",
  "p.timesheet.col_non_billable": "Ni ellir ei filio",
  "p.timesheet.row_day_totals": "Pob diwrnod",
  "p.timesheet.plan_unnamed": "Cynllun {id}… (enw heb ei ddangos)",
  "p.timesheet.split_line":
    "Gellir ei filio {billable}, ni ellir ei filio {non_billable}: {total} i gyd.",
  "p.timesheet.omitted":
    "Cofnodion a adawyd allan am eu bod mewn cynlluniau na allwch eu darllen: {n}.",
  "p.timesheet.hours_one": "{n} awr",
  "p.timesheet.hours_other": "{n} awr",
  "p.timesheet.minutes_one": "{n} munud",
  "p.timesheet.minutes_two": "{n} funud",
  "p.timesheet.minutes_other": "{n} munud",
  "p.timesheet.duration_hm": "{h} {m}",
  "p.timesheet.submit": "Anfon yr wythnos hon i'w chymeradwyo",
  "p.timesheet.submit_again": "Anfon yr wythnos hon i'w chymeradwyo eto",
  "p.timesheet.submitted_notice": "Anfonwyd wythnos {week} i'w chymeradwyo.",
  "p.timesheet.nothing_to_submit":
    "Ni ellir anfon wythnos heb amser wedi'i gofnodi i'w chymeradwyo.",
  "p.timesheet.waiting":
    "Mae'r wythnos hon yn aros am benderfyniad cymeradwywr.",
  "p.timesheet.locked":
    "Mae wythnos wedi'i chymeradwyo'n derfynol: ni ellir cofnodi rhagor o amser ynddi.",
  "p.timesheet.could_not_load": "Methu llwytho eich wythnos.",
  "p.timesheet.could_not_submit": "Methu anfon yr wythnos i'w chymeradwyo.",
  "p.timesheet.other_heading": "Wythnos rhywun arall, i gymeradwywyr",
  "p.timesheet.other_intro":
    "Os cewch chi gymeradwyo taflenni amser, rhowch gyfeirnod yr unigolyn i ddarllen ei wythnos ar gyfer yr wythnos a ddewiswyd uchod, yna ei chymeradwyo neu ei hanfon yn ôl. Does neb yn penderfynu ar ei wythnos ei hun, mae angen rheswm i anfon un yn ôl, ac mae cymeradwyaeth yn derfynol.",
  "p.timesheet.f_person": "Unigolyn: ‘person:’ neu ‘worker:’ a'i ddynodydd",
  "p.timesheet.show_person": "Dangos ei wythnos",
  "p.timesheet.problem_person":
    "Rhowch yr unigolyn fel ‘person:’ neu ‘worker:’ ac yna ei ddynodydd, heb ddim byd arall.",
  "p.timesheet.other_week_heading": "Wythnos {week} {person}",
  "p.timesheet.other_caption":
    "Amser {person} yn wythnos {week}, fesul cynllun a diwrnod",
  "p.timesheet.decision_legend": "Eich penderfyniad",
  "p.timesheet.approve": "Cymeradwyo",
  "p.timesheet.reject": "Anfon yn ôl",
  "p.timesheet.f_comment": "Nodyn, os ydych am un",
  "p.timesheet.f_comment_required":
    "Pam y caiff ei hanfon yn ôl (angenrheidiol)",
  "p.timesheet.approve_final":
    "Mae cymeradwyaeth yn derfynol: caiff yr wythnos ei chloi wedyn, ac ni all neb ei hanfon yn ôl.",
  "p.timesheet.record_decision": "Cofnodi'r penderfyniad",
  "p.timesheet.approved_notice":
    "Mae wythnos {week} {person} wedi'i chymeradwyo.",
  "p.timesheet.rejected_notice": "Anfonwyd wythnos {week} {person} yn ôl.",
  "p.timesheet.other_not_submitted":
    "Nid yw'r wythnos hon wedi'i hanfon i'w chymeradwyo, felly does dim i'w benderfynu eto.",
  "p.timesheet.other_rejected":
    "Anfonwyd yr wythnos hon yn ôl; gellir penderfynu arni eto unwaith y bydd yr unigolyn yn ei hanfon eto.",
  "p.timesheet.problem_own_week":
    "Eich wythnos chi yw honno: does neb yn penderfynu ar ei daflen amser ei hun.",
  "p.timesheet.problem_comment":
    "Dywedwch pam y caiff yr wythnos ei hanfon yn ôl.",
  "p.timesheet.could_not_load_other":
    "Methu llwytho wythnos yr unigolyn hwnnw.",
  "p.timesheet.could_not_decide": "Methu cofnodi'r penderfyniad.",
  "p.timesheet.refused_read_forbidden":
    "Dim ond yr unigolyn ei hun neu gymeradwywr taflenni amser gaiff ddarllen yr wythnos honno.",
  "p.timesheet.refused_submit_forbidden":
    "Dim ond yr unigolyn y mae'r wythnos yn perthyn iddo gaiff ei hanfon i'w chymeradwyo.",
  "p.timesheet.refused_decide_forbidden":
    "Ni chewch benderfynu ar yr wythnos hon: mae angen hawl cymeradwywr taflenni amser, a does neb yn penderfynu ar ei wythnos ei hun.",
  "p.timesheet.refused_submit_conflict":
    "Mae'r wythnos hon eisoes wedi'i hanfon i'w chymeradwyo neu wedi'i chymeradwyo; fe'i darllenwyd eto.",
  "p.timesheet.refused_decide_conflict":
    "Nid yw'r wythnos hon yn aros am benderfyniad mwyach; fe'i darllenwyd eto.",
  "p.timesheet.refused_not_addressable":
    "Nid oes cyfeirnod unigolyn gan eich hunaniaeth fewngofnodi, felly does dim taflen amser i'w dangos ar ei chyfer.",
  "p.timesheet.refused_read_invalid":
    "Ni dderbyniodd y gwasanaeth yr wythnos neu'r unigolyn hwnnw.",
  "p.timesheet.refused_submit_invalid":
    "Ni anfonwyd yr wythnos: does dim amser wedi'i gofnodi ynddi.",
  "p.timesheet.refused_decide_invalid":
    "Ni dderbyniodd y gwasanaeth y penderfyniad: mae angen rheswm i anfon wythnos yn ôl.",
  "p.security.access_link": "Adolygiad mynediad a mynediad brys",
  "p.security.access_note":
    "— pwy sydd â pha fynediad, i'w ailardystio, a mynediad brys am gyfnod cyfyngedig at gynllun preifat, sy'n cael ei gofnodi a'i archwilio.",
  "p.access.title_ppm": "Adolygiad mynediad a mynediad brys — PPM",
  "p.access.back": "← Diogelwch",
  "p.access.heading": "Adolygiad mynediad a mynediad brys",
  "p.access.intro":
    "Mae'r adolygiad mynediad yn rhestru'r mynediad a gofnododd pobl fel un a roddwyd, i'w ailardystio. Mae mynediad brys yn agor cynllun preifat i chi am gyfnod cyfyngedig pan nad oes ffordd arall; caiff pob defnydd ei gofnodi a'i archwilio.",
  "p.access.review_heading": "Adolygiad mynediad",
  "p.access.review_intro":
    "Y mynediad a gofnodwyd fel un a roddwyd yn y cofrestr mynediad ac nas tynnwyd yn ôl ers hynny, yr hiraf heb ei adolygu yn gyntaf, gyda phwy a'i rhoddodd a phryd. Mae'n dangos beth a gofnododd pobl, nid yr hyn y mae'r gwasanaeth mewngofnodi yn ei orfodi: cymharwch y ddau. I weinyddwyr yn unig; caiff pob darlleniad ei gofnodi yn y trywydd archwilio, felly dim ond pan fyddwch yn gofyn y caiff yr adolygiad ei ddarllen.",
  "p.access.f_review_plan":
    "Dynodydd y cynllun (gadewch yn wag ar gyfer pob cynllun y gallwch ei ddarllen)",
  "p.access.f_review_days":
    "Angen ei adolygu ar ôl y nifer hwn o ddyddiau calendr",
  "p.access.show_review": "Dangos yr adolygiad",
  "p.access.problem_review_plan":
    "Nid dynodydd cynllun yw hwnnw: gludwch ddynodydd y cynllun, neu gadewch y blwch yn wag ar gyfer pob cynllun.",
  "p.access.problem_review_days":
    "Ysgrifennwch nifer y dyddiau calendr fel rhif cyfan, 0 neu fwy.",
  "p.access.could_not_load_review": "Methu llwytho'r adolygiad mynediad.",
  "p.access.review_totals":
    "Ar {as_of}. Mynediad sy'n sefyll: {standing}. Angen eu hadolygu, {days} diwrnod calendr neu fwy ers eu cadarnhau neu eu rhoi: {due}.",
  "p.access.review_note":
    "Caiff oed ei gyfrif mewn dyddiau calendr o'r diwrnod y cofnodwyd y mynediad hyd at heddiw'r gosodiad.",
  "p.access.download_review":
    "Lawrlwytho'r adolygiad fel taenlen, gyda cholofn ar gyfer eich penderfyniadau cadw neu dynnu'n ôl",
  "p.access.review_caption":
    "Mynediad sy'n sefyll heddiw, yr hiraf heb ei adolygu yn gyntaf",
  "p.access.review_empty":
    "Nid oes mynediad a gofnodwyd fel un a roddwyd yn sefyll yn y cynlluniau y gallwch eu darllen.",
  "p.access.col_person": "Person",
  "p.access.col_access": "Mynediad",
  "p.access.col_plan": "Enw'r cynllun",
  "p.access.col_granted_on": "Rhoddwyd ar",
  "p.access.col_granted_by": "Rhoddwyd gan",
  "p.access.col_age": "Oed mewn dyddiau calendr",
  "p.access.col_review": "Adolygiad",
  "p.access.col_note": "Nodyn",
  "p.access.col_confirmed": "Cadarnhawyd ddiwethaf",
  "p.access.confirmed_by": "{date}, gan {who} (dyddiau ers hynny: {days})",
  "p.access.never_confirmed": "Heb ei gadarnhau erioed",
  "p.access.confirm": "Cadarnhau",
  "p.access.confirm_for": "Cadarnhau: {access} i {person} ar {plan}",
  "p.access.confirm_note":
    "Mae Cadarnhau yn cofnodi, gyda’ch enw a dyddiad heddiw, eich bod wedi edrych ar fynediad a’i gadw. Caiff ei archwilio ac ni ellir ei ddadwneud. Mae mynediad yn ddyledus, a’r rhestr yn ei threfn, yn ôl y dyddiau ers ei gadarnhau ddiwethaf, neu ers ei roi os na chafodd ei gadarnhau erioed.",
  "p.access.confirmed_notice":
    "Cadarnhawyd: mae {person} yn cadw {access} ar {plan}.",
  "p.access.could_not_confirm": "Methwyd cofnodi’r cadarnhad.",
  "p.access.refused_confirm_forbidden":
    "Heb ei gadarnhau: dim ond gweinyddwyr all gadarnhau mynediad, ac ni all neb gadarnhau ei fynediad ei hun.",
  "p.access.refused_confirm_conflict":
    "Heb ei gadarnhau: nid yw’r mynediad hwnnw’n sefyll mwyach.",
  "p.access.due": "Angen ei adolygu",
  "p.access.not_due": "Ddim yn ddyledus eto",
  "p.access.plan_unnamed": "Cynllun {id}… (enw heb ei ddangos)",
  "p.access.bg_heading": "Mynediad brys at gynllun preifat (torri'r gwydr)",
  "p.access.bg_audited_heading":
    "Caiff pob defnydd o fynediad brys ei gofnodi a'i archwilio.",
  "p.access.bg_audited_open":
    "Mae agor cynllun yn cofnodi pwy ydych chi, y cynllun, eich rheswm, am ba hyd, a'r person a enwir gennych, yn y trywydd archwilio.",
  "p.access.bg_audited_told":
    "Dywedir wrth y person a enwir gennych ar unwaith. Os na ellir dweud wrthynt, nid yw'r cynllun yn cael ei agor.",
  "p.access.bg_audited_each":
    "Caiff pob cais na fyddai'n cael ei ganiatáu heblaw am y mynediad hwn ei gofnodi yn y trywydd archwilio fel mynediad brys.",
  "p.access.bg_audited_visibility":
    "Mae'n gadael i chi weld y cynllun. Eich hawliau eich hun sy'n dal i benderfynu beth y gallwch ei newid.",
  "p.access.bg_audited_ends":
    "Mae'n dod i ben ohono'i hun ar yr amser a ddangosir, neu'n gynt os byddwch yn ei ddiweddu. Pump y dydd ar y mwyaf, ac un ar y tro ar bob cynllun.",
  "p.access.bg_intro":
    "Defnyddiwch ef dim ond pan na ellir cysylltu ag aelodau'r cynllun ac na all y gwaith aros. Mae angen cymhwysedd torri'r gwydr neu fynediad gweinyddwr; y gwasanaeth sy'n penderfynu.",
  "p.access.problems_heading": "Ni agorwyd y cynllun:",
  "p.access.problem_plan": "Rhowch ddynodydd y cynllun preifat.",
  "p.access.problem_reason_short":
    "Dywedwch pam mae angen mynediad arnoch, mewn o leiaf {reason_min} nod.",
  "p.access.problem_reason_long": "Mae'r rheswm yn hirach na {reason_max} nod.",
  "p.access.problem_minutes":
    "Rhowch am ba hyd mewn munudau cyfan, o {minutes_min} i {minutes_max}.",
  "p.access.problem_notify":
    "Enwch y person i ddweud wrtho fel ‘person:’ neu ‘worker:’ ac yna ei ddynodydd, heb ddim arall.",
  "p.access.problem_acknowledged":
    "Ticiwch y blwch i ddweud eich bod yn deall bod hyn yn cael ei gofnodi a'i archwilio a bod y person yn cael gwybod.",
  "p.access.could_not_open": "Methu agor y cynllun.",
  "p.access.opened_notice":
    "Mae'r cynllun ar agor i chi tan {until} (eich cylchfa amser, {tz}). Mae {person} wedi cael gwybod.",
  "p.access.go_to_plan": "Mynd i'r cynllun",
  "p.access.f_plan": "Dynodydd y cynllun preifat",
  "p.access.f_reason":
    "Pam mae angen mynediad arnoch (angenrheidiol, o leiaf {min} nod)",
  "p.access.reason_count": "{n} nod; o leiaf {min} ac ar y mwyaf {max}.",
  "p.access.f_minutes": "Am ba hyd, mewn munudau ({min} i {max})",
  "p.access.f_notify":
    "Person i ddweud wrtho: ‘person:’ neu ‘worker:’ a'i ddynodydd (nid chi)",
  "p.access.f_acknowledge":
    "Rwy'n deall bod hyn yn cael ei gofnodi a'i archwilio, ac y bydd y person a enwir gennyf yn cael gwybod.",
  "p.access.open": "Agor y cynllun ar gyfer mynediad brys",
  "p.access.grants_heading": "Caniatadau mynediad brys",
  "p.access.grants_intro":
    "Eich rhai chi, y mwyaf diweddar yn gyntaf; mae gweinyddwr yn gweld rhai pawb. Nid yw caniatâd byth yn cael ei ddileu. Mae'r amseroedd yn eich cylchfa amser, {tz}.",
  "p.access.grants_caption":
    "Caniatadau mynediad brys, y mwyaf diweddar yn gyntaf",
  "p.access.grants_empty": "Nid oes mynediad brys wedi'i agor.",
  "p.access.loading": "Yn llwytho…",
  "p.access.could_not_load_grants": "Methu llwytho'r caniatadau mynediad brys.",
  "p.access.could_not_revoke": "Methu dod â'r mynediad brys i ben.",
  "p.access.revoked_notice": "Mae mynediad brys at {plan} wedi dod i ben.",
  "p.access.revoke": "Dod i ben nawr",
  "p.access.revoke_for": "Dod i ben nawr: mynediad brys at {plan}",
  "p.access.state_live": "Mewn grym",
  "p.access.state_revoked": "Daeth i ben yn gynnar",
  "p.access.state_expired": "Daeth yr amser i ben",
  "p.access.ended_by": "{when}, daeth i ben gan {who}",
  "p.access.col_state": "Cyflwr",
  "p.access.col_holder": "Gan",
  "p.access.col_opened": "Agorwyd",
  "p.access.col_ends": "Yn dod i ben neu daeth i ben",
  "p.access.col_reason": "Y rheswm a roddwyd",
  "p.access.col_told": "Person a gafodd wybod",
  "p.access.col_act": "Gweithred",
  "p.access.refused_sign_in": "Mewngofnodwch yn gyntaf.",
  "p.access.refused_review_forbidden":
    "Mae'r adolygiad mynediad i weinyddwyr yn unig.",
  "p.access.refused_review_invalid":
    "Ni dderbyniodd y gwasanaeth y cynllun na nifer y dyddiau.",
  "p.access.refused_open_forbidden":
    "Ni chewch ddefnyddio mynediad brys: mae angen cymhwysedd torri'r gwydr neu fynediad gweinyddwr.",
  "p.access.refused_open_not_found": "Nid oes cynllun gyda'r dynodydd hwnnw.",
  "p.access.refused_open_conflict":
    "Mae gennych fynediad brys at y cynllun hwn eisoes; mae'r rhestr isod wedi'i darllen eto.",
  "p.access.refused_open_invalid":
    "Ni agorwyd y cynllun. Naill ai nid yw'n breifat, felly nid oes dim i'w agor, neu chi yw'r person i ddweud wrtho, neu ni ellir dweud wrth y person hwnnw. Ni roddwyd mynediad.",
  "p.access.refused_open_limit":
    "Rydych wedi agor y mwyaf o fynediad brys a ganiateir mewn diwrnod (pump, wedi'u cyfrif dros y 24 awr ddiwethaf).",
  "p.access.refused_revoke_not_found":
    "Ni chafwyd hyd i'r caniatâd hwnnw, neu nid chi sydd i'w ddiweddu.",
  "p.deescalation.nav": "Cardiau sgorio a dad-ddwysáu",
  "p.deescalation.title": "Cardiau sgorio a dad-ddwysáu — PPM",
  "p.deescalation.h1": "Cardiau sgorio a dad-ddwysáu",
  "p.deescalation.lede":
    "Y lefel uwchgyfeirio fel y'i gosodwyd gan y noddwr, y meini prawf ar gyfer dod i lawr gyda'u tystiolaeth bob chwarter, a'r cardiau sgorio y darllenir eu mesurau allweddol fesul chwarter gorffenedig.",
  "p.deescalation.tracker_heading": "Y traciwr dad-ddwysáu",
  "p.deescalation.tracker_says":
    "Cofnodir y lefel fel y'i gosodwyd gan y noddwr. Nid yw byth yn cael ei chyfrifo yma, ac nid oes dim ar y dudalen hon yn ei symud: cynigir y rhediad o chwarteri a gyflawnwyd i'r sawl sy'n penderfynu.",
  "p.deescalation.loading": "Wrthi'n llwytho…",
  "p.deescalation.could_not_load": "Ni ellid llwytho'r traciwr dad-ddwysáu.",
  "p.deescalation.could_not_save": "Ni chadwyd y newid.",
  "p.deescalation.level_heading": "Lefel uwchgyfeirio",
  "p.deescalation.level_now": "Lefel {level}, a osodwyd ar {date}.",
  "p.deescalation.level_note": "Nodyn y noddwr: {note}",
  "p.deescalation.level_none":
    "Nid oes lefel uwchgyfeirio wedi'i chofnodi eto.",
  "p.deescalation.level_history": "Lefelau cynharach",
  "p.deescalation.level_history_item": "{level}, a osodwyd ar {date}",
  "p.deescalation.run_heading": "Chwarteri a gyflawnwyd yn olynol",
  "p.deescalation.run_one":
    "{n} chwarter gorffenedig wedi'i gyflawni yn olynol, o'r {need} y mae'r rheol yn gofyn amdanynt.",
  "p.deescalation.run_other":
    "{n} o chwarteri gorffenedig wedi'u cyflawni yn olynol, o'r {need} y mae'r rheol yn gofyn amdanynt.",
  "p.deescalation.rule_satisfied":
    "Mae'r rheol wedi'i bodloni. Mater i'r noddwr yw pwyso hyn; nid yw'r lefel yn newid ohoni ei hun.",
  "p.deescalation.rule_not_satisfied": "Nid yw'r rheol wedi'i bodloni eto.",
  "p.deescalation.setting_unusable":
    "Ni ellid defnyddio gosodiad y system ar gyfer faint o chwarteri y mae'r rheol yn gofyn amdanynt, felly mae'r rhagosodiad o {n} yn berthnasol.",
  "p.deescalation.reads_scorecard":
    "Mae'r traciwr yn darllen y cerdyn sgorio {name}.",
  "p.deescalation.reads_no_scorecard":
    "Nid oes cerdyn sgorio yn un y mae'r traciwr yn ei ddarllen, felly dim ond y meini prawf sy'n cyfrif. Marciwch un felly wrth ei ychwanegu, isod.",
  "p.deescalation.hidden_kpis_one":
    "Mae {n} mesur allweddol ar y cerdyn sgorio hwn yn perthyn i gynllun na chewch ei ddarllen: nid yw'n cael ei ddangos na'i gyfrif yma.",
  "p.deescalation.hidden_kpis_other":
    "Mae {n} o fesurau allweddol ar y cerdyn sgorio hwn yn perthyn i gynlluniau na chewch eu darllen: nid ydynt yn cael eu dangos na'u cyfrif yma.",
  "p.deescalation.quarters_label": "Pob chwarter gorffenedig",
  "p.deescalation.col_quarter": "Chwarter",
  "p.deescalation.col_state": "Safle",
  "p.deescalation.col_reasons": "Pam",
  "p.deescalation.state_met": "Wedi'i gyflawni",
  "p.deescalation.state_not_met": "Heb ei gyflawni",
  "p.deescalation.state_missing": "Dim wedi'i gofnodi",
  "p.deescalation.state_with_value": "{state} (gwerth {value})",
  "p.deescalation.reason_all_met":
    "Cyflawnwyd pob mesur allweddol a phob maen prawf.",
  "p.deescalation.reason_nothing":
    "Does dim i'w fesur: dim mesur allweddol a dim maen prawf.",
  "p.deescalation.reason_no_kpis":
    "Nid oes gan y cerdyn sgorio fesur allweddol y gallwch ei ddarllen.",
  "p.deescalation.reason_not_met": "Heb eu cyflawni: {list}.",
  "p.deescalation.reason_missing": "Dim wedi'i gofnodi ar gyfer: {list}.",
  "p.deescalation.quarter": "Ch{q} {year}",
  "p.deescalation.quarter_standing": "{quarter} — {state}. {reasons}",
  "p.deescalation.tracker_kpis_label":
    "Cerdyn sgorio'r traciwr, fesul chwarter",
  "p.deescalation.set_level_heading": "Cofnodi'r lefel uwchgyfeirio",
  "p.deescalation.set_level_says":
    "Dim ond y noddwr (rhywun â'r rôl sponsor) neu weinyddwr all gofnodi'r lefel, fel y maent wedi'i gosod. Mae lefel rhwng {min} a {max} nod; mae'r nodyn yn ddewisol.",
  "p.deescalation.f_level": "Lefel",
  "p.deescalation.f_level_note": "Nodyn (dewisol)",
  "p.deescalation.save_level": "Cofnodi'r lefel",
  "p.deescalation.level_saved": "Cofnodwyd lefel {level}.",
  "p.deescalation.unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.deescalation.problem_level": "Mae lefel rhwng {min} a {max} nod.",
  "p.deescalation.refused_level_forbidden":
    "Gwrthodwyd: dim ond y noddwr neu weinyddwr all gofnodi'r lefel uwchgyfeirio.",
  "p.deescalation.criteria_heading": "Meini prawf ar gyfer dod i lawr",
  "p.deescalation.criteria_says":
    "Mae maen prawf yn cael ei ychwanegu ac nid yw byth yn cael ei olygu na'i ymddeol. Cofnodir ei dystiolaeth ar gyfer chwarter gorffenedig, a'r cofnod diweddaraf ar gyfer y chwarter hwnnw sy'n cyfrif.",
  "p.deescalation.criteria_none": "Dim meini prawf eto.",
  "p.deescalation.evidence_of": "Tystiolaeth ar gyfer: {criterion}",
  "p.deescalation.evidence_link": "Tystiolaeth",
  "p.deescalation.add_criterion_heading": "Ychwanegu maen prawf",
  "p.deescalation.f_criterion": "Maen prawf (rhwng {min} a {max} nod)",
  "p.deescalation.add_criterion": "Ychwanegu'r maen prawf",
  "p.deescalation.criterion_added": "Ychwanegwyd y maen prawf.",
  "p.deescalation.problem_criterion": "Mae maen prawf rhwng {min} a {max} nod.",
  "p.deescalation.evidence_heading": "Cofnodi tystiolaeth",
  "p.deescalation.evidence_says":
    "Dewiswch faen prawf a chwarter gorffenedig (ni ellir cofnodi chwarter sy'n dal i fynd), dywedwch a gafodd ei gyflawni, a rhowch nodyn o {min} nod o leiaf. Mae dolen yn ddewisol: cyfeiriad http neu https heb fylchau, hyd at {max} nod.",
  "p.deescalation.f_ev_criterion": "Maen prawf",
  "p.deescalation.f_ev_quarter": "Chwarter gorffenedig",
  "p.deescalation.f_ev_met": "A gafodd ei gyflawni?",
  "p.deescalation.f_ev_note": "Nodyn ({min} nod o leiaf)",
  "p.deescalation.f_ev_link": "Dolen i'r dystiolaeth (dewisol)",
  "p.deescalation.save_evidence": "Cofnodi'r dystiolaeth",
  "p.deescalation.evidence_saved": "Cofnodwyd tystiolaeth ar gyfer {quarter}.",
  "p.deescalation.problem_criterion_choose":
    "Ychwanegwch faen prawf yn gyntaf, yna cofnodwch ei dystiolaeth.",
  "p.deescalation.problem_quarter": "Dewiswch chwarter gorffenedig.",
  "p.deescalation.problem_quarter_unfinished":
    "Nid yw'r chwarter hwnnw wedi gorffen, felly ni ellir ei gofnodi eto.",
  "p.deescalation.problem_met": "Dywedwch a gafodd y maen prawf ei gyflawni.",
  "p.deescalation.problem_note": "Mae angen nodyn o {min} nod o leiaf.",
  "p.deescalation.problem_link":
    "Mae dolen yn gyfeiriad http neu https heb fylchau, hyd at {max} nod.",
  "p.deescalation.refused_evidence":
    "Gwrthodwyd: rhaid i'r chwarter fod wedi gorffen, rhaid i'r nodyn fod yn bum nod o leiaf, a rhaid i ddolen fod yn gyfeiriad http neu https heb fylchau.",
  "p.deescalation.refused_gone":
    "Nid yw'r cofnod hwnnw yno mwyach. Ail-lwythwch y dudalen.",
  "p.deescalation.scorecards_heading": "Cardiau sgorio",
  "p.deescalation.scorecards_says":
    "Mae cerdyn sgorio yn set o fesurau allweddol ag enw, a ddarllenir fesul chwarter gorffenedig. Mae mesur allweddol wedi'i gyflawni mewn chwarter pan fo'i ddarlleniad diweddaraf yn y chwarter hwnnw ar ei darged neu'n well; mae chwarter heb ddarlleniad ar goll, nad yw'r un peth â heb ei gyflawni.",
  "p.deescalation.scorecards_none": "Dim cardiau sgorio eto.",
  "p.deescalation.could_not_load_scorecards":
    "Ni ellid llwytho'r cardiau sgorio.",
  "p.deescalation.col_scorecard": "Cerdyn sgorio",
  "p.deescalation.col_tracker": "Yn cael ei ddarllen gan y traciwr",
  "p.deescalation.is_tracker": "Ydy, yr un y mae'r traciwr yn ei ddarllen",
  "p.deescalation.not_tracker": "Nac ydy",
  "p.deescalation.add_scorecard_heading": "Ychwanegu cerdyn sgorio",
  "p.deescalation.add_scorecard_says":
    "Enw rhwng {min} a {max} nod, nad yw wedi'i ddefnyddio eisoes (mewn unrhyw achos). Dim ond un cerdyn sgorio ar y mwyaf yw'r un y mae'r traciwr yn ei ddarllen.",
  "p.deescalation.f_name": "Enw",
  "p.deescalation.f_for_tracker": "Yr un y mae'r traciwr yn ei ddarllen",
  "p.deescalation.add_scorecard": "Ychwanegu'r cerdyn sgorio",
  "p.deescalation.scorecard_added": "Ychwanegwyd y cerdyn sgorio {name}.",
  "p.deescalation.problem_name":
    "Mae enw cerdyn sgorio rhwng {min} a {max} nod.",
  "p.deescalation.problem_name_taken":
    "Mae gan gerdyn sgorio yr enw hwnnw eisoes.",
  "p.deescalation.problem_tracker_taken":
    "Y cerdyn sgorio {name} yw'r un y mae'r traciwr yn ei ddarllen eisoes.",
  "p.deescalation.scorecard_heading": "Cerdyn sgorio fesul chwarter",
  "p.deescalation.f_scorecard": "Cerdyn sgorio",
  "p.deescalation.choose_scorecard": "Dewiswch gerdyn sgorio",
  "p.deescalation.could_not_load_scorecard":
    "Ni ellid llwytho'r cerdyn sgorio.",
  "p.deescalation.scorecard_says":
    "Pob mesur allweddol fesul chwarter gorffenedig: wedi'i gyflawni, heb ei gyflawni, neu ddim wedi'i gofnodi.",
  "p.deescalation.scorecard_kpis_label":
    "Mesurau allweddol {name}, fesul chwarter",
  "p.deescalation.scorecard_quarters_label": "Pob chwarter o'r cerdyn sgorio",
  "p.deescalation.col_kpi": "Mesur allweddol",
  "p.deescalation.col_target": "Targed",
  "p.deescalation.target_at_least": "o leiaf {value} {unit}",
  "p.deescalation.target_at_most": "ar y mwyaf {value} {unit}",
  "p.deescalation.no_kpis":
    "Nid oes gan y cerdyn sgorio hwn fesurau allweddol y gallwch eu darllen.",
  "p.deescalation.unit_percent": "y cant",
  "p.deescalation.unit_count": "cyfrif",
  "p.deescalation.kpis_heading": "Dewis ei fesurau allweddol (KPIs)",
  "p.deescalation.kpis_says":
    "Ticiwch y mesurau allweddol sydd ar y cerdyn sgorio hwn, {max} ar y mwyaf. Mae cadw yn disodli'r set; mae un ar gynllun na chewch ei ddarllen yn aros ar y cerdyn.",
  "p.deescalation.f_kpis": "Mesurau allweddol ar y cerdyn sgorio",
  "p.deescalation.kpis_none":
    "Nid oes mesurau allweddol i'w dewis. Ychwanegwch nhw ar dudalen y mesurau allweddol, neu o'r templed isod.",
  "p.deescalation.save_kpis": "Cadw'r mesurau allweddol",
  "p.deescalation.kpis_saved_one":
    "Mae gan y cerdyn sgorio {n} mesur allweddol bellach.",
  "p.deescalation.kpis_saved_other":
    "Mae gan y cerdyn sgorio {n} o fesurau allweddol bellach.",
  "p.deescalation.problem_kpis_max":
    "Mae cerdyn sgorio yn dal {max} mesur allweddol ar y mwyaf.",
  "p.deescalation.refused_kpis":
    "Gwrthodwyd: rhaid i bob un fod yn fesur allweddol y gallwch ei ddarllen, ac mae cerdyn sgorio yn dal 60 ar y mwyaf.",
  "p.deescalation.template_heading": "Ychwanegu mesurau o'r templed",
  "p.deescalation.template_says":
    "Set gychwynnol, a gynigir ac nas cymhwysir. Nid oes ganddi dargedau: chi sy'n gosod pob targed a llinell goch, ac mae'r mesurau a ddewiswch yn dod yn fesurau allweddol ar y cerdyn sgorio hwn.",
  "p.deescalation.template_rule":
    "Lle mae uwch yn well, rhaid i'r llinell goch fod o dan y targed; lle mae is yn well, uwch ei ben. Mae targedau a llinellau coch yn rhifau cyfan.",
  "p.deescalation.could_not_load_template": "Ni ellid llwytho'r templed.",
  "p.deescalation.higher_better": "Uwch sy'n well",
  "p.deescalation.lower_better": "Is sy'n well",
  "p.deescalation.unit": "wedi'i fesur fel {unit}",
  "p.deescalation.f_pick": "Ychwanegu {measure}",
  "p.deescalation.f_target": "Targed",
  "p.deescalation.f_red": "Llinell goch",
  "p.deescalation.add_measures": "Ychwanegu'r mesurau",
  "p.deescalation.measures_added_one":
    "Ychwanegwyd {n} mesur at y cerdyn sgorio.",
  "p.deescalation.measures_added_other":
    "Ychwanegwyd {n} o fesurau at y cerdyn sgorio.",
  "p.deescalation.problem_pick_one": "Dewiswch o leiaf un mesur.",
  "p.deescalation.problem_whole":
    "{measure}: mae'r targed a'r llinell goch yn rhifau cyfan.",
  "p.deescalation.problem_red_higher":
    "{measure}: uwch sy'n well, felly rhaid i'r llinell goch fod o dan y targed.",
  "p.deescalation.problem_red_lower":
    "{measure}: is sy'n well, felly rhaid i'r llinell goch fod uwchben y targed.",
  "p.deescalation.problem_not_in_template": "Nid yw {measure} yn y templed.",
  "p.deescalation.refused_template":
    "Gwrthodwyd: gwiriwch bob targed a llinell goch yn erbyn rheol y cyfeiriad.",
  "p.deescalation.measure_programmes_with_independent_assurance":
    "Rhaglenni â sicrwydd annibynnol yn y chwarter diwethaf",
  "p.deescalation.measure_milestones_met_on_time":
    "Cerrig milltir a gyflawnwyd ar eu dyddiad neu cyn hynny",
  "p.deescalation.measure_benefits_validated":
    "Buddion a gynlluniwyd a ddilyswyd gan rywun y tu allan i'r rhaglen",
  "p.deescalation.measure_red_without_decision":
    "Rhaglenni ar goch heb benderfyniad wedi'i gofnodi",
  "p.deescalation.measure_open_critical_issues":
    "Materion agored o ddifrifoldeb critigol",
  "p.deescalation.measure_change_requests_waiting":
    "Ceisiadau newid sy'n aros mwy na 30 diwrnod am benderfyniad",
  "p.phase.name_initiating": "Cychwyn",
  "p.phase.name_planning": "Cynllunio",
  "p.phase.name_executing": "Cyflawni",
  "p.phase.name_controlling": "Rheoli",
  "p.phase.name_closing": "Cau",
  "p.phase.heading": "Cyfnod",
  "p.phase.heading_programme": "Cyfnod a chychwyn",
  "p.phase.says":
    "Mae cynllun yn symud ymlaen un cyfnod ar y tro; gall symud yn ôl i gyfnod cynharach gyda rheswm, sy'n cael ei gofnodi gyda'r symud. Nid yw'r cyfnod byth yn atal cofnodi gwaith.",
  "p.phase.could_not_load": "Methu llwytho cyfnod y cynllun",
  "p.phase.now": "Mae'r cynllun yn y cyfnod {phase}.",
  "p.phase.none":
    "Nid oes cyfnod wedi'i gofnodi eto: mae'r symud cyntaf i Cychwyn.",
  "p.phase.time_heading": "Amser ym mhob cyfnod",
  "p.phase.days_in_one": "{phase}: {days} diwrnod",
  "p.phase.days_in_other": "{phase}: {days} o ddiwrnodau",
  "p.phase.visits_one": "wedi'i gyrraedd {visits} waith",
  "p.phase.visits_other": "wedi'i gyrraedd {visits} o weithiau",
  "p.phase.current": "nawr",
  "p.phase.check_heading": "Gwiriad cychwyn",
  "p.phase.check_says":
    "Mae rhaglen yn cychwyn pan fydd ei chyfnod yn symud i Cyflawni. Gwrthodir y cychwyn pan fydd pob lle i raglenni sy'n cael eu cyflawni wedi'i gymryd (nid yw rhaglenni wedi'u hoedi neu eu hatal yn defnyddio un) neu pan fydd y gronfa gyfyngol yn brin o gyflenwad mewn unrhyw un o'r chwe mis nesaf. Mae rhaglen a wrthodwyd yn ymuno â'r ciw cychwyn ac yn cadw ei lle; gall gychwyn beth bynnag gyda rheswm diystyru o {min} nod neu fwy, sy'n cael ei gofnodi a'i archwilio. Nid yw darllen y gwiriad yn symud dim.",
  "p.phase.could_not_check": "Methu darllen y gwiriad cychwyn",
  "p.phase.places":
    "Mae {in_delivery} o {limit} lle i raglenni sy'n cael eu cyflawni wedi'u cymryd.",
  "p.phase.no_limit":
    "Nid oes terfyn wedi'i osod ar raglenni sy'n cael eu cyflawni.",
  "p.phase.limit_unusable":
    "Nid oedd modd defnyddio terfyn y gosodiad ar raglenni sy'n cael eu cyflawni, felly nid oes terfyn yn berthnasol.",
  "p.phase.pool_is": "Y gronfa gyfyngol yw {pool}.",
  "p.phase.no_pool": "Nid oes cronfa gyfyngol wedi'i nodi.",
  "p.phase.would_refuse": "Byddai cychwyn nawr yn cael ei wrthod:",
  "p.phase.would_start": "Byddai cychwyn nawr yn mynd yn ei flaen.",
  "p.phase.in_queue": "Mae'r rhaglen hon yn rhif {n} yn y ciw cychwyn.",
  "p.phase.see_queue": "Gweld y ciw cychwyn",
  "p.phase.refusal_limit":
    "Mae pob un o'r {limit} lle i raglenni sy'n cael eu cyflawni wedi'u cymryd ({in_delivery} yn cael eu cyflawni).",
  "p.phase.refusal_pool":
    "Mae'r gronfa gyfyngol {pool} yn brin o gyflenwad yn {months}.",
  "p.phase.demand_heading": "Galw cadarn y rhaglen hon",
  "p.phase.demand_caption":
    "Cyfwerth ag amser llawn fesul cronfa sgiliau a mis, o ddyraniadau cadarn ar y rhaglen hon a'r cynlluniau oddi tani",
  "p.phase.no_demand":
    "Dim galw cadarn ar y rhaglen hon mewn cronfa sgiliau yn y chwe mis nesaf.",
  "p.phase.col_pool": "Cronfa sgiliau",
  "p.phase.check_again": "Gwirio eto",
  "p.phase.move_heading": "Newid y cyfnod",
  "p.phase.f_to": "Symud i",
  "p.phase.forward_to": "Ymlaen i {phase}",
  "p.phase.back_to": "Yn ôl i {phase}",
  "p.phase.back_needs_reason": "Mae symud yn ôl angen rheswm.",
  "p.phase.f_reason":
    "Rheswm (ei angen i symud yn ôl; wedi'i gofnodi gyda'r symud)",
  "p.phase.start_may_queue":
    "Symud i Cyflawni yw cychwyn y rhaglen hon: os nad yw'r gwiriad yn dod o hyd i le pan gaiff ei anfon, gwrthodir y cychwyn ac mae'r rhaglen yn ymuno â'r ciw cychwyn.",
  "p.phase.start_would_queue":
    "Byddai'r cychwyn hwn yn cael ei wrthod. Wedi'i anfon heb reswm diystyru, mae'r rhaglen yn ymuno â'r ciw cychwyn (neu'n cadw ei lle yno).",
  "p.phase.f_override":
    "Rheswm diystyru, i gychwyn beth bynnag ({min} nod neu fwy; wedi'i gofnodi a'i archwilio)",
  "p.phase.refused_why": "Pam y gwrthodwyd y cychwyn",
  "p.phase.move": "Symud y cyfnod",
  "p.phase.moved": "Mae'r cynllun nawr yn y cyfnod {phase}.",
  "p.phase.started_override":
    "Cychwynnodd y rhaglen gyda diystyru: mae nawr yn y cyfnod {phase}, ac mae'r diystyru wedi'i gofnodi.",
  "p.phase.start_refused_place":
    "Gwrthodwyd y cychwyn, felly mae'r rhaglen yn rhif {n} yn y ciw cychwyn. I'w chychwyn beth bynnag, rhowch reswm diystyru.",
  "p.phase.start_refused":
    "Gwrthodwyd y cychwyn, ac ymunodd y rhaglen â'r ciw cychwyn. I'w chychwyn beth bynnag, rhowch reswm diystyru.",
  "p.phase.could_not_move": "Methu symud y cyfnod",
  "p.phase.problem_choose": "Dewiswch y cyfnod i symud iddo.",
  "p.phase.problem_same":
    "Mae'r cynllun eisoes yn y cyfnod hwnnw, felly ni anfonwyd dim.",
  "p.phase.problem_skip": "Mae symud ymlaen yn un cyfnod ar y tro.",
  "p.phase.problem_reason": "Mae angen rheswm i symud yn ôl.",
  "p.phase.problem_override": "Mae rheswm diystyru yn {min} nod neu fwy.",
  "p.phase.refused_move":
    "Gwrthodwyd: mae symud ymlaen yn un cyfnod ar y tro, mae symud yn ôl angen rheswm, a rhaid nad yw'r cynllun eisoes yn y cyfnod hwnnw.",
  "p.phase.refused_gone": "Nid yw'r cynllun hwnnw'n bodoli mwyach.",
  "p.proposals.act_submit": "Cyflwyno",
  "p.proposals.act_review": "Dechrau adolygu",
  "p.proposals.act_approve": "Cymeradwyo",
  "p.proposals.act_reject": "Gwrthod",
  "p.proposals.act_submit_named": "Cyflwyno {title}",
  "p.proposals.act_review_named": "Dechrau adolygu {title}",
  "p.proposals.act_approve_named": "Cymeradwyo {title}",
  "p.proposals.act_reject_named": "Gwrthod {title}",
  "p.proposals.ask_rule":
    "Rhaid i gais allanol gan y noddwr enwi'r hyn y mae'n ei ddisodli (cyfaddawd o {min} nod neu fwy) cyn y gellir ei gymeradwyo.",
  "p.proposals.new_form": "Cynnig newydd",
  "p.proposals.f_external_ask": "Cais allanol gan y noddwr",
  "p.proposals.f_new_tradeoff":
    "Yr hyn y mae'n ei ddisodli (y cyfaddawd, {min} i {max} nod; gellir ei enwi'n ddiweddarach, cyn cymeradwyo)",
  "p.proposals.col_tradeoff": "Cais allanol a chyfaddawd",
  "p.proposals.not_ask": "Nid cais allanol",
  "p.proposals.ask_with": "Cais allanol. Cyfaddawd: {tradeoff}",
  "p.proposals.ask_without": "Cais allanol. Dim cyfaddawd wedi'i enwi eto.",
  "p.proposals.tradeoff_name": "Enwi'r cyfaddawd",
  "p.proposals.tradeoff_change": "Newid y cyfaddawd",
  "p.proposals.tradeoff_name_named": "Enwi'r cyfaddawd ar gyfer {title}",
  "p.proposals.tradeoff_change_named": "Newid y cyfaddawd ar gyfer {title}",
  "p.proposals.tradeoff_heading": "Cyfaddawd {title}",
  "p.proposals.tradeoff_says":
    "Enwch yr hyn y mae'r cais hwn yn ei ddisodli, mewn {min} i {max} nod. Gellir ei enwi neu ei newid nes bod y cynnig wedi'i gymeradwyo neu ei wrthod, ac mae pob newid yn cael ei gofnodi.",
  "p.proposals.f_tradeoff": "Yr hyn y mae'n ei ddisodli ({min} i {max} nod)",
  "p.proposals.tradeoff_save": "Cadw'r cyfaddawd",
  "p.proposals.tradeoff_close": "Cau ffurflen y cyfaddawd",
  "p.proposals.tradeoff_unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.proposals.tradeoff_saved": "Cyfaddawd wedi'i gadw ar gyfer {title}.",
  "p.proposals.problem_title": "Mae angen teitl ar gynnig.",
  "p.proposals.problem_tradeoff": "Mae cyfaddawd yn {min} i {max} nod.",
  "p.proposals.problem_not_ask": "Dim ond cais allanol sydd â chyfaddawd.",
  "p.proposals.problem_decided":
    "Mae'r cynnig wedi'i benderfynu, felly ni all ei gyfaddawd newid mwyach.",
  "p.proposals.problem_approve":
    "Mae {title} yn gais allanol: enwch ei gyfaddawd ({min} nod neu fwy) cyn ei gymeradwyo.",
  "p.proposals.refused_create":
    "Gwrthodwyd: mae angen teitl ar gynnig, mae angen arian cyfred ar swm, ac mae cyfaddawd yn {max} nod ar y mwyaf.",
  "p.proposals.refused_tradeoff":
    "Gwrthodwyd: mae cyfaddawd yn {min} i {max} nod, ar gais allanol nad yw wedi'i benderfynu eto.",
  "p.proposals.refused_step":
    "Gwrthodwyd: nid yw'r cam hwnnw'n dilyn o statws y cynnig.",
  "p.proposals.refused_gone": "Nid yw'r cynnig hwnnw'n bodoli mwyach.",
  "p.thresholds.opened_by_kind":
    "Agorwyd oherwydd i'r rhaglen groesi ei throthwy: {kind}.",
  "p.thresholds.joined_by_kind":
    "Tra oedd hwn ar agor, croesodd y rhaglen drothwy hefyd: {kind}.",
  "p.deescalation.refused_tracker_taken":
    "Gwrthodwyd: mae cerdyn sgorio arall eisoes yn un y mae'r traciwr yn ei ddarllen.",
  "p.deescalation.level_now_by":
    "Lefel {level}, wedi'i gosod ar {date} gan {who}.",
  "p.deescalation.level_history_item_by":
    "{level}, wedi'i gosod ar {date} gan {who}",
  "p.deescalation.evidence_recorded_by": "cofnodwyd gan {who} ar {date}",
  "p.deescalation.evidence_recorded_on": "cofnodwyd ar {date}",
  "p.proposals.refused_approve_status":
    "Gwrthodwyd: dim ond cynnig sy'n cael ei adolygu y gellir ei gymeradwyo.",
  "p.proposals.refused_tradeoff_required":
    "Gwrthodwyd: mae angen cyfaddawd wedi'i enwi o {min} nod neu fwy ar gais allanol cyn y gellir ei gymeradwyo.",
  "p.ledger.untraced_no_readable_line":
    "Nid oes llinell gyllideb y cewch ei darllen yn tynnu ar y dyraniad hwn, felly ni ellir olrhain i ble mae ei arian yn mynd yma.",
  "p.ledger.untraced_not_on_a_line":
    "Nid yw rhan o'r dyraniad hwn wedi'i chynllunio ar unrhyw linell gyllideb eto.",
  "p.ledger.untraced_lines_over_plan":
    "Mae'r llinellau cyllideb yn cynllunio mwy nag sydd yn y dyraniad hwn.",
  "p.ledger.untraced_other": "Ni ellir olrhain rhan o arian y dyraniad hwn.",
  "p.status.title_ppm": "Diweddariadau statws — PPM",
  "p.status.title": "Diweddariadau statws",
  "p.status.link": "Diweddariadau statws a'u tystiolaeth",
  "p.status.intro":
    "Mae diweddariad statws yn farn person ar sut mae'r cynllun yn mynd (ar y trywydd iawn, mewn perygl neu oddi ar y trywydd), gyda'r hyn sy'n digwydd mewn geiriau. Nid oes dim yma'n cyfrifo sgôr.",
  "p.status.could_not_load": "Methu llwytho statws y cynllun",
  "p.status.now_heading": "Ble mae'r cynllun yn sefyll",
  "p.status.no_update": "Nid oes diweddariad statws wedi'i bostio eto.",
  "p.status.cadence_is_one": "Disgwylir diweddariad bob dydd.",
  "p.status.cadence_is_two": "Disgwylir diweddariad bob {n} ddiwrnod.",
  "p.status.cadence_is_other": "Disgwylir diweddariad bob {n} diwrnod.",
  "p.status.standing_overdue_one":
    "Roedd y diweddariad nesaf yn ddyledus ar {date}: mae {n} diwrnod yn hwyr.",
  "p.status.standing_overdue_two":
    "Roedd y diweddariad nesaf yn ddyledus ar {date}: mae {n} ddiwrnod yn hwyr.",
  "p.status.standing_overdue_other":
    "Roedd y diweddariad nesaf yn ddyledus ar {date}: mae {n} diwrnod yn hwyr.",
  "p.status.standing_due": "Mae diweddariad yn ddyledus heddiw, {date}.",
  "p.status.standing_next": "Mae'r diweddariad nesaf yn ddyledus ar {date}.",
  "p.status.no_cadence":
    "Nid oes amlder wedi'i osod, felly nid oes diweddariad byth yn ddyledus nac yn hwyr.",
  "p.status.as_of": "Ar {date}, yng nghylchfa amser y gosodiad.",
  "p.status.loading": "Wrthi'n llwytho…",
  "p.status.posted_on_by": "postiwyd ar {date} gan {who}",
  "p.status.posted_on": "postiwyd ar {date}",
  "p.status.claims_of": "Honiadau yn niweddariad {date}",
  "p.status.source_metric": "{metric}: {value} nawr",
  "p.status.source_metric_unknown": "{metric}: anhysbys (nid sero)",
  "p.status.source_unavailable": "Ffynhonnell nad yw ar gael mwyach",
  "p.status.kind_task": "Tasg: {title}",
  "p.status.kind_risk": "Risg: {title}",
  "p.status.kind_milestone": "Carreg filltir: {title}",
  "p.status.kind_issue": "Mater: {title}",
  "p.status.kind_other": "Cofnod: {title}",
  "p.status.metric_overdue": "Tasgau hwyr",
  "p.status.metric_due_soon": "Tasgau sy'n ddyledus cyn bo hir",
  "p.status.metric_blocked": "Tasgau wedi'u rhwystro",
  "p.status.metric_no_due_date": "Tasgau heb ddyddiad dyledus",
  "p.status.metric_def_overdue":
    "Tasgau agored y mae eu dyddiad dyledus cyn heddiw. Nid yw tasg sy'n ddyledus heddiw yn hwyr. Anhysbys pan fo tasgau agored a dim un â dyddiad dyledus.",
  "p.status.metric_def_due_soon":
    "Tasgau agored sy'n ddyledus heddiw neu o fewn y {days} diwrnod nesaf. Anhysbys pan fo tasgau agored a dim un â dyddiad dyledus.",
  "p.status.metric_def_blocked":
    "Tasgau agored y mae eu statws wedi'i rwystro.",
  "p.status.metric_def_no_due_date":
    "Tasgau agored heb ddyddiad dyledus: y tasgau na all y rhifau eraill eu gweld.",
  "p.status.metrics_heading": "Sut mae'r rhifau'n cael eu cyfrif",
  "p.status.metrics_says":
    "Dros dasgau agored y cynllun (tasg nad yw ei chyflwr wedi'i gwblhau), wedi'u cyfrif pan ddarllenir diweddariad, nid pan gafodd ei bostio.",
  "p.status.cadence_heading": "Pa mor aml y disgwylir diweddariad",
  "p.status.cadence_says":
    "Bob {min} i {max} diwrnod. Mae ei osod yn ailgychwyn y cloc o heddiw, felly nid anfonir yr un amlder eto. Ni ellir dileu amlder unwaith y caiff ei osod.",
  "p.status.cadence_set_by": "Gosodwyd ar {date} gan {who}.",
  "p.status.cadence_set_on": "Gosodwyd ar {date}.",
  "p.status.f_cadence": "Diwrnodau rhwng diweddariadau ({min} i {max})",
  "p.status.save_cadence": "Cadw'r amlder",
  "p.status.unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.status.problem_cadence":
    "Mae amlder yn nifer cyfan o ddiwrnodau o {min} i {max}.",
  "p.status.cadence_saved_one":
    "Disgwylir diweddariad bob dydd nawr; mae'r cloc yn dechrau heddiw.",
  "p.status.cadence_saved_two":
    "Disgwylir diweddariad bob {n} ddiwrnod nawr; mae'r cloc yn dechrau heddiw.",
  "p.status.cadence_saved_other":
    "Disgwylir diweddariad bob {n} diwrnod nawr; mae'r cloc yn dechrau heddiw.",
  "p.status.could_not_save": "Methu cadw'r amlder",
  "p.status.refused_gone": "Nid yw'r cynllun hwnnw'n bodoli mwyach.",
  "p.status.history_heading": "Pob diweddariad, y mwyaf newydd yn gyntaf",
  "p.status.history_says":
    "Ni chaiff diweddariadau byth eu newid na'u dileu. Dangosir pob ffynhonnell fel y mae nawr: nid yw cofnod sydd wedi mynd ar gael mwyach, a gwerth heddiw yw pob rhif.",
  "p.status.history_none": "Dim diweddariadau eto.",
  "p.status.post_heading": "Postio diweddariad",
  "p.status.post_says":
    "Dewiswch y farn a dywedwch beth sy'n digwydd (hyd at {max} nod). Ni ellir newid na dileu diweddariad unwaith y caiff ei bostio, ac mae postio un yn ailgychwyn cloc yr amlder.",
  "p.status.claims_rule":
    "Gallwch ychwanegu hyd at {claims} honiad, pob un yn frawddeg o hyd at {chars} nod sy'n cyfeirio at hyd at {sources} ffynhonnell: y rhifau isod, neu dasgau, risgiau, cerrig milltir a materion y cynllun. Caiff pob ffynhonnell ei gwirio pan bostir y diweddariad.",
  "p.status.f_call": "Y farn",
  "p.status.call_on_track": "Ar y trywydd iawn",
  "p.status.call_at_risk": "Mewn perygl",
  "p.status.call_off_track": "Oddi ar y trywydd",
  "p.status.f_narrative": "Beth sy'n digwydd (hyd at {max} nod)",
  "p.status.claim_legend": "Honiad {n}",
  "p.status.f_claim_text": "Yr honiad (hyd at {chars} nod)",
  "p.status.f_metrics": "Rhifau y mae'n cyfeirio atynt",
  "p.status.f_record": "Cofnod o'r cynllun y mae honiad {n} yn cyfeirio ato",
  "p.status.choose_record": "Dewiswch gofnod",
  "p.status.add_record": "Ychwanegu'r cofnod at honiad {n}",
  "p.status.claim_records": "Cofnodion y mae honiad {n} yn cyfeirio atynt",
  "p.status.remove": "Tynnu",
  "p.status.remove_source": "Tynnu {source} o honiad {n}",
  "p.status.remove_claim": "Tynnu honiad {n}",
  "p.status.add_claim": "Ychwanegu honiad",
  "p.status.post": "Postio'r diweddariad",
  "p.status.posted": "Diweddariad wedi'i bostio: {call}.",
  "p.status.could_not_post": "Methu postio'r diweddariad",
  "p.status.problem_call":
    "Dewiswch ar y trywydd iawn, mewn perygl neu oddi ar y trywydd.",
  "p.status.problem_narrative":
    "Dywedwch beth sy'n digwydd, mewn hyd at {max} nod.",
  "p.status.problem_claims":
    "Mae diweddariad yn cario {claims} honiad ar y mwyaf.",
  "p.status.problem_claim_text": "Mae honiad yn frawddeg o hyd at {chars} nod.",
  "p.status.problem_sources":
    "Mae honiad yn cyfeirio at {sources} ffynhonnell ar y mwyaf.",
  "p.status.problem_in_claim": "Honiad {n}: {problem}",
  "p.status.refused_update":
    "Gwrthodwyd: efallai nad yw ffynhonnell yn gofnod o'r cynllun hwn mwyach. Ni phostiwyd dim; gwiriwch yr honiadau a phostio eto.",
  "p.status.due_heading": "Diweddariadau statws sy'n ddyledus",
  "p.status.due_none":
    "Nid oes gan unrhyw gynllun y gallwch ei ddarllen ddiweddariad statws yn ddyledus.",
  "p.status.due_could_not_load":
    "Methu llwytho'r diweddariadau statws sy'n ddyledus",
  "p.status.a_plan": "Cynllun",
  "p.status.due_last": "Diweddariad olaf: {call}, ar {date}.",
  "p.status.due_never": "Dim diweddariad eto.",
  "p.status.group_task": "Tasgau",
  "p.status.group_risk": "Risgiau",
  "p.status.group_milestone": "Cerrig milltir",
  "p.status.group_issue": "Materion",
  "l.enum.risk_status.open": "Ar agor",
  "l.enum.risk_status.mitigating": "Yn lliniaru",
  "l.enum.risk_status.closed": "Wedi cau",
  "l.enum.risk_status.materialized": "Wedi digwydd",
  "p.risk_edit.change": "Newid",
  "p.risk_edit.change_named": "Newid: {title}",
  "p.risk_edit.heading": "Newid y risg “{title}”",
  "p.risk_edit.says":
    "Mae tebygolrwydd ac effaith yn rhifau cyfan o {min} i {max}; y datguddiad yw eu lluoswm. Mae'r lliniaru yn {max_bytes} beit ar y mwyaf (llai o nodau mewn rhai sgriptiau). Gellir newid dyddiad adolygu ond nid ei dynnu. Dim ond yr hyn a newidiwch a anfonir.",
  "p.risk_edit.says_escalate":
    "I gofnodi bod risg wedi digwydd, defnyddiwch Uwchgyfeirio yn y tabl, sydd hefyd yn cofnodi pryd.",
  "p.risk_edit.problem_status": "Dewiswch statws.",
  "p.risk_edit.problem_score":
    "Rhaid i debygolrwydd ac effaith fod yn rhif cyfan o {min} i {max} yr un.",
  "p.risk_edit.problem_mitigation":
    "Mae'r lliniaru yn hirach na {max_bytes} beit.",
  "p.risk_edit.problem_review_cleared":
    "Ni ellir tynnu dyddiad adolygu ar ôl ei osod; dewiswch ddyddiad arall.",
  "p.risk_edit.problem_review_date": "Nid yw'r dyddiad adolygu yn ddyddiad.",
  "p.risk_edit.unchanged": "Dim byd wedi newid, felly ni anfonwyd dim.",
  "p.risk_edit.saved": "Cadwyd y risg “{title}”.",
  "p.risk_edit.could_not_load_history": "Methwyd llwytho hanes y sgoriau.",
  "p.risk_edit.could_not_save": "Methu cadw'r risg",
  "p.risk_edit.refused_gone":
    "Nid yw'r risg honno ar y cynllun hwn mwyach; darllenwyd y rhestr eto.",
  "p.risk_edit.refused_invalid":
    "Gwrthodwyd: ni dderbyniodd y gwasanaeth y statws, y sgorau na'r lliniaru. Ni newidiwyd dim.",
  "p.risk_edit.f_status": "Statws y risg",
  "p.risk_edit.f_probability": "Tebygolrwydd ({min} i {max})",
  "p.risk_edit.f_impact": "Effaith ({min} i {max})",
  "p.risk_edit.f_mitigation": "Lliniaru",
  "p.risk_edit.f_review_date": "Dyddiad adolygu",
  "p.risk_edit.save": "Cadw'r risg",
  "p.risk_edit.close": "Cau'r ffurflen",
  "p.risk_edit.f_reason": "Pam y newidiodd y sgôr (dewisol)",
  "p.risk_edit.history_older": "Dangos sgoriau hŷn",
  "p.risk_edit.history_older_shown":
    "Ychwanegwyd sgoriau hŷn ar ddechrau'r rhestr.",
  "p.risk_edit.could_not_load_older": "Methwyd llwytho'r sgoriau hŷn.",
  "p.risk_edit.history_h": "Hanes y sgôr",
  "p.risk_edit.history_row":
    "{date}: tebygolrwydd {probability} × effaith {impact} = {score}.",
  "p.risk_edit.history_reason": "Rheswm: {reason}",
  "p.risk_edit.history_first":
    "Y sgôr gyntaf a wyddys; dechreuodd y hanes yma.",
  "p.plan_issues.refused_gone":
    "Nid yw'r mater hwnnw ar y cynllun hwn mwyach; darllenwyd y rhestr eto.",
  "p.plan_issues.refused_remove":
    "Gwrthodwyd: ni chewch dynnu materion ar y cynllun hwn. Ni thynnwyd dim.",
  "p.plan_issues.refused_remove_admin":
    "Gwrthodwyd: dim ond gweinyddwr all dynnu mater dan lif gwaith y math hwn. Ni thynnwyd dim.",
  "p.plan_issues.remove_admin_only":
    "Dim ond gweinyddwr all dynnu “{title}”: mae llif gwaith ei fath yn rheoli ei symudiadau neu ei feysydd. Ni anfonwyd dim.",
  "p.plan_issues.confirm_remove":
    "Tynnu'r mater “{title}”? Bydd yn gadael pob rhestr; cedwir y cofnod ohono ar gyfer yr archwiliad.",
  "p.plan_issues.removed": "Tynnwyd y mater “{title}”.",
  "p.plan_issues.remove": "Tynnu",
  "p.plan_issues.remove_named": "Tynnu: {title}",
  "p.plan_issues.remove_says":
    "Mae tynnu mater yn ei dynnu oddi ar bob rhestr ac ni ellir ei ddadwneud yma; mae'r archwiliad yn cadw cofnod. Dan lif gwaith sy'n rheoli symudiadau neu feysydd, dim ond gweinyddwr all dynnu un.",
  "p.plan_issues.raised_on_by": "Codwyd ar {date} gan {who}.",
  "p.plan_issues.raised_on": "Codwyd ar {date}.",
  "p.plan_issues.from_risk_named": "Codwyd o'r risg “{title}”.",
  "p.plan_issues.from_a_risk": "Codwyd o risg nad yw wedi'i rhestru mwyach.",
  "p.plan_issues.from_a_task": "Codwyd o dasg wedi'i rhwystro (agor y dasg)",
  "p.plan_issues.answered_by_change":
    "Wedi'i ateb gan gais newid (gweld ceisiadau newid y cynllun)",
  "p.plan_issues.resolved_on": "Datryswyd ar {date}.",
  "p.task.issue_heading": "Mater o'r dasg hon",
  "p.task.issue_says":
    "Dim ond tasg wedi'i rhwystro y gellir ei chodi'n fater, a hynny unwaith tra bo'r mater hwnnw ar agor. Mae'r mater yn rhwystr o ddifrifoldeb canolig, a pherchennog yw aseinai'r dasg; nid yw'r dasg ei hun yn newid.",
  "p.task.issue_raised": "Codwyd y mater.",
  "p.task.issue_open_list": "Gweld materion y cynllun",
  "p.task.issue_exists": "Codwyd mater agored o'r dasg hon: “{title}”.",
  "p.task.issue_not_blocked":
    "Nid yw'r dasg hon wedi'i rhwystro, felly ni ellir ei chodi'n fater. Marciwch hi'n rhwystredig ar y bwrdd yn gyntaf.",
  "p.task.issue_raise": "Codi mater o'r dasg hon",
  "p.task.refused_from_task_not_blocked":
    "Gwrthodwyd: dim ond tasg wedi'i rhwystro y gellir ei chodi'n fater, ac nid yw hon wedi'i rhwystro mwyach. Darllenwyd y dasg eto.",
  "p.task.refused_from_task_exists":
    "Gwrthodwyd: mae mater agored eisoes wedi'i godi o'r dasg hon. Darllenwyd y materion eto.",
  "p.task.refused_from_task_forbidden":
    "Gwrthodwyd: ni chewch godi materion ar y cynllun hwn.",
  "p.task.refused_from_task_gone":
    "Nid yw'r dasg honno ar y cynllun hwn mwyach.",
  "p.plan_change_requests.refused_gone":
    "Nid yw'r cais newid hwnnw ar y cynllun hwn mwyach; darllenwyd y rhestr eto.",
  "p.plan_change_requests.refused_links_conflict":
    "Gwrthodwyd: mae'r cais wedi cau, neu mae un o'r materion bellach yn ateb cais newid arall. Darllenwyd y cais a materion y cynllun eto.",
  "p.plan_change_requests.refused_links_invalid":
    "Gwrthodwyd: nid yw mater neu risg a ddewiswyd ar y cynllun hwn mwyach. Darllenwyd materion a risgiau'r cynllun eto.",
  "p.plan_change_requests.refused_preview":
    "Gwrthodwyd: nid oes gan y cais hwn olygiadau beth-os y gall yr amserlennydd eu darllen, felly nid oes rhagolwg.",
  "p.plan_change_requests.refused_baseline":
    "Gwrthodwyd: mae llinell sylfaen eisoes wedi'i chymryd ar gyfer y newid hwn, neu nid yw wedi'i gymeradwyo mwyach. Darllenwyd y cais eto.",
  "p.plan_change_requests.problem_links_too_many":
    "Dewiswch {max} mater a {max} risg ar y mwyaf.",
  "p.plan_change_requests.problem_links_elsewhere":
    "Mae “{title}” eisoes yn ateb cais newid arall; dad-diciwch ef.",
  "p.plan_change_requests.links_unchanged":
    "Dim byd wedi newid, felly ni anfonwyd dim.",
  "p.plan_change_requests.links_saved":
    "Cadwyd y materion a'r risgiau y mae'r newid hwn yn eu hateb.",
  "p.plan_change_requests.confirm_baseline":
    "Cymryd llinell sylfaen amserlen oherwydd “{title}”? Dim ond un y gellir ei chymryd ar gyfer y newid hwn, ac ni ellir ei dadwneud.",
  "p.plan_change_requests.baseline_taken":
    "Cymerwyd fersiwn {version} o'r llinell sylfaen oherwydd y newid hwn.",
  "p.plan_change_requests.stated_impact":
    "Effaith a nodwyd gan y ceisydd: {impact}.",
  "p.plan_change_requests.implemented_on": "Gweithredwyd ar {date}.",
  "p.plan_change_requests.implement": "Marcio wedi'i weithredu",
  "p.plan_change_requests.implemented": "Marciwyd y newid wedi'i weithredu.",
  "p.plan_change_requests.links_heading":
    "Materion a risgiau y mae'r newid hwn yn eu hateb",
  "p.plan_change_requests.links_none":
    "Nid yw'n ateb unrhyw fater na risg eto.",
  "p.plan_change_requests.answers_issue": "Mater: {title}",
  "p.plan_change_requests.answers_risk": "Risg: {title}",
  "p.plan_change_requests.an_issue": "mater nad yw wedi'i restru mwyach",
  "p.plan_change_requests.a_risk": "risg nad yw wedi'i rhestru mwyach",
  "p.plan_change_requests.links_says":
    "Fe'u dewisir tra bo'r cais ar agor (drafft, wedi'i gyflwyno, dan adolygiad neu wedi'i gymeradwyo). Mae mater yn ateb un cais newid ar y mwyaf; hyd at {max} mater a {max} risg. Mae cadw yn disodli'r set gyfan.",
  "p.plan_change_requests.links_issues": "Materion y cynllun hwn",
  "p.plan_change_requests.issue_elsewhere":
    "{title} (yn ateb cais newid arall)",
  "p.plan_change_requests.links_no_issues":
    "Nid oes gan y cynllun hwn faterion.",
  "p.plan_change_requests.links_risks": "Risgiau'r cynllun hwn",
  "p.plan_change_requests.links_no_risks": "Nid oes gan y cynllun hwn risgiau.",
  "p.plan_change_requests.links_save": "Cadw'r hyn y mae'n ei ateb",
  "p.plan_change_requests.links_closed":
    "Ni ellir ail-gysylltu cais sydd wedi cau.",
  "p.plan_change_requests.forecast_heading": "Rhagolwg beth-os",
  "p.plan_change_requests.forecast_says":
    "Rhagolwg o'r amserlen bresennol gyda golygiadau beth-os y cais hwn wedi'u cymhwyso. Nid yw ei ddarllen yn newid dim; ffigur y ceisydd ei hun yw'r effaith a nodwyd uchod.",
  "p.plan_change_requests.forecast_show": "Dangos y rhagolwg",
  "p.plan_change_requests.forecast_label": "Rhagolwg — ni newidiwyd dim",
  "p.plan_change_requests.forecast_finish":
    "Diwedd y cynllun: {before} nawr, {after} gyda'r newid.",
  "p.plan_change_requests.forecast_finish_unknown":
    "Ni ellir rhagweld diwedd y cynllun.",
  "p.plan_change_requests.forecast_moved_one":
    "Byddai {n} dasg yn gorffen ar ddiwrnod gwahanol.",
  "p.plan_change_requests.forecast_moved_two":
    "Byddai {n} dasg yn gorffen ar ddiwrnod gwahanol.",
  "p.plan_change_requests.forecast_moved_many":
    "Byddai {n} thasg yn gorffen ar ddiwrnod gwahanol.",
  "p.plan_change_requests.forecast_moved_other":
    "Byddai {n} tasg yn gorffen ar ddiwrnod gwahanol.",
  "p.plan_change_requests.forecast_later_one":
    "{title}: yn gorffen {n} diwrnod gwaith yn hwyrach",
  "p.plan_change_requests.forecast_later_two":
    "{title}: yn gorffen {n} ddiwrnod gwaith yn hwyrach",
  "p.plan_change_requests.forecast_later_other":
    "{title}: yn gorffen {n} diwrnod gwaith yn hwyrach",
  "p.plan_change_requests.forecast_earlier_one":
    "{title}: yn gorffen {n} diwrnod gwaith yn gynharach",
  "p.plan_change_requests.forecast_earlier_two":
    "{title}: yn gorffen {n} ddiwrnod gwaith yn gynharach",
  "p.plan_change_requests.forecast_earlier_other":
    "{title}: yn gorffen {n} diwrnod gwaith yn gynharach",
  "p.plan_change_requests.a_task": "Tasg",
  "p.plan_change_requests.forecast_labour":
    "Byddai'r gost llafur a gynlluniwyd yn newid {amount}.",
  "p.plan_change_requests.forecast_labour_hidden":
    "Dim ond i bobl a gaiff weld cyfraddau cost y dangosir y rhagolwg cost llafur.",
  "p.plan_change_requests.forecast_labour_none":
    "Dim gwaith wedi'i gostio, felly dim rhagolwg cost llafur.",
  "p.plan_change_requests.forecast_labour_unknown": "Dim rhagolwg cost llafur.",
  "p.plan_change_requests.forecast_no_edits":
    "Nid oes gan y cais hwn olygiadau beth-os, felly nid oes rhagolwg; ffigur y ceisydd ei hun yw ei effaith a nodwyd.",
  "p.plan_change_requests.baseline_heading":
    "Llinell sylfaen oherwydd y newid hwn",
  "p.plan_change_requests.baseline_done":
    "Mae llinell sylfaen amserlen wedi'i chymryd oherwydd y newid hwn.",
  "p.plan_change_requests.baseline_says":
    "Dewis person yw cymryd un; nid oes dim yn cael llinell sylfaen newydd yn awtomatig. Un llinell sylfaen i bob newid, a'i rheswm yn enwi'r cais, ac ni ellir ei dadwneud.",
  "p.plan_change_requests.baseline_take": "Cymryd llinell sylfaen",
  "p.plan_change_requests.baseline_not_yet":
    "Gellir cymryd llinell sylfaen unwaith y bydd y newid wedi'i gymeradwyo.",
  "p.escalations.problem_outcome":
    "Dewiswch ganlyniad: penderfynwyd, rhoddwyd arweiniad neu gwrthodwyd.",
  "p.escalations.problem_response": "Ysgrifennwch ymateb o {min} i {max} nod.",
  "p.escalations.refused_ack_right":
    "Gwrthodwyd: mae cydnabod uwchgyfeiriad yn gofyn am yr hawl i gydnabod uwchgyfeiriadau (mae gan weinyddwr yr hawl honno). Ni chofnodwyd dim.",
  "p.escalations.refused_resolve_right":
    "Gwrthodwyd: mae datrys uwchgyfeiriad yn gofyn am yr hawl i ddatrys uwchgyfeiriadau (mae gan weinyddwr yr hawl honno). Ni chofnodwyd dim.",
  "p.escalations.refused_ack_state":
    "Gwrthodwyd: cafodd yr uwchgyfeiriad hwn ei ddatrys neu ei dynnu'n ôl yn y cyfamser, felly ni ellir ei gydnabod. Fe'i darllenwyd eto.",
  "p.escalations.refused_resolve_state":
    "Gwrthodwyd: cafodd yr uwchgyfeiriad hwn ei dynnu'n ôl, neu mae eisoes wedi'i ddatrys gyda chanlyniad neu ymateb gwahanol; nid yw datrysiad byth yn cael ei drosysgrifo. Fe'i darllenwyd eto.",
  "p.escalations.refused_resolve_invalid":
    "Gwrthodwyd: ni dderbyniwyd y canlyniad na'r ymateb. Gwiriwch y rheolau uchod a rhowch gynnig arall arni.",
  "p.escalations.refused_gone":
    "Mae'r uwchgyfeiriad hwn wedi mynd, neu ni allwch ei weld mwyach. Darllenwyd y rhestr eto.",
  "p.escalations.could_not_save": "Ni chofnodwyd hynny.",
  "p.escalations.by_unrecorded": "rhywun heb ei gofnodi",
  "p.escalations.ack_record": "Cydnabuwyd ar lefel {level} gan {by}, {at}.",
  "p.escalations.resolution_record": "Datryswyd {at} gan {by}: {outcome}.",
  "p.escalations.outcome_unrecorded": "dim canlyniad wedi'i gofnodi",
  "p.escalations.records_heading": "Cydnabyddiaeth a datrysiad",
  "p.escalations.records_failed":
    "Ni ellid darllen y gydnabyddiaeth na'r datrysiad; mae'r hanes isod yn dal i ddangos beth ddigwyddodd.",
  "p.escalations.ack_note_line": "Nodyn: {note}",
  "p.escalations.ack_none": "Heb ei gydnabod ar ei lefel bresennol.",
  "p.escalations.resolution_kept":
    "Cofnod yw datrysiad: nid yw'n cael ei newid na'i drosysgrifo.",
  "p.escalations.records_rules":
    "Mae cydnabod yn gofyn am yr hawl i gydnabod uwchgyfeiriadau, a datrys am yr hawl i'w datrys; mae gan weinyddwr y ddwy, ac ni all y dudalen hon ddweud ymlaen llaw a oes gennych chi nhw. Mae cydnabyddiaeth yn cyfrif ar y lefel bresennol: mae mynd ag ef i fyny lefel yn ei chlirio. Cofnod yw datrysiad ac nid yw byth yn cael ei drosysgrifo.",
  "p.escalations.ack_heading": "Cydnabod yr uwchgyfeiriad hwn",
  "p.escalations.ack_note": "Nodyn (dewisol)",
  "p.escalations.ack_done": "Cydnabuwyd; dangosir y cofnod isod.",
  "p.escalations.resolve_heading": "Datrys yr uwchgyfeiriad hwn",
  "p.escalations.resolve_says":
    "Mae'r ymateb rhwng {min} a {max} nod. Gofynnir i chi cyn iddo gael ei gofnodi, ac ni ellir ei newid wedyn.",
  "p.escalations.confirm_resolve":
    "Cofnodi'r datrysiad hwn o “{title}”? Ni ellir ei newid na'i drosysgrifo wedyn.",
  "p.escalations.resolution_done": "Datryswyd; dangosir y cofnod isod.",
  "p.register_completeness.link": "Cyflawnrwydd y gofrestr",
  "p.register_completeness.title": "Cyflawnrwydd y gofrestr",
  "p.register_completeness.title_ppm": "Cyflawnrwydd y gofrestr — PPM",
  "p.register_completeness.intro":
    "Pa mor gyflawn yw cofrestr pob rhaglen: o'r pethau y dylai rhaglen eu cael ar gofnod, y gyfran sydd ganddi, a phob un sydd ar goll, wedi'i enwi. Dim ond y rhaglenni (cynlluniau o'r math Rhaglen) y gallwch eu darllen a restrir.",
  "p.register_completeness.rules":
    "Y deg: uwch berchennog cyfrifol (mae arweinydd y rhaglen yn sefyll yn lle un), partneriaid, cam, llinell sylfaen amserlen, dyddiad targed, cyllideb, ffynhonnell gyllid ar bob llinell gyllideb, asesiad hyder cyflawni, risgiau a dibyniaethau. Gofynnir am bartneriaid dim ond lle mae gan y model cyflawni bartneriaid, ac am ffynhonnell gyllid dim ond lle mae llinell gyllideb. Mae'r rhaglen a'r cynlluniau oddi tani yn cyfrif gyda'i gilydd.",
  "p.register_completeness.switch_on":
    "Mae “dim cofrestr, dim arian” ymlaen: gwrthodir rhyddhau llinell gyllideb neu archebu dyraniad cadarn ar raglen anghyflawn, gan enwi'r hyn sydd ar goll.",
  "p.register_completeness.switch_off":
    "Mae “dim cofrestr, dim arian” i ffwrdd: mae rhyddhau llinell gyllideb neu archebu dyraniad cadarn ar raglen anghyflawn yn mynd yn ei flaen, a chedwir y rhybudd yn y trywydd archwilio.",
  "p.register_completeness.count_one":
    "Mae {complete} o {n} rhaglen yn gyflawn.",
  "p.register_completeness.count_two":
    "Mae {complete} o {n} raglen yn gyflawn.",
  "p.register_completeness.count_other":
    "Mae {complete} o {n} rhaglen yn gyflawn.",
  "p.register_completeness.none": "Nid oes rhaglen y gallwch ei darllen.",
  "p.register_completeness.loading": "Wrthi'n llwytho…",
  "p.register_completeness.could_not_load":
    "Ni ellid llwytho cyflawnrwydd y gofrestr.",
  "p.register_completeness.table": "Rhaglenni a'u cofrestrau",
  "p.register_completeness.col_programme": "Rhaglen",
  "p.register_completeness.col_state": "Cyflwr",
  "p.register_completeness.col_score": "Cyfran ar gofnod",
  "p.register_completeness.col_on_record": "Meysydd ar gofnod",
  "p.register_completeness.col_missing": "Ar goll",
  "p.register_completeness.col_not_asked": "Heb ofyn amdano",
  "p.register_completeness.of": "{present} o {applicable}",
  "p.register_completeness.state_complete": "cyflawn",
  "p.register_completeness.state_incomplete": "anghyflawn",
  "p.register_completeness.field_other": "maes arall",
  "p.register_completeness.none_listed": "dim",
  "p.meetings.title": "Cyfarfodydd",
  "p.meetings.title_ppm": "Cyfarfodydd — PPM",
  "p.meetings.link": "Cyfarfodydd, cofnodion a gweithredoedd",
  "p.meetings.intro":
    "Caiff cyfarfod ei gynllunio gyda theitl, dyddiad ac rhaglen. Wedyn caiff ei gofnodi unwaith fel un a gynhaliwyd, gyda'i gofnodion a'i ganlyniadau (penderfyniadau, gweithredoedd a nodiadau), neu caiff ei ganslo. Mae cyfarfod a gynhaliwyd neu a ganslwyd yn gofnod: ni ellir cywiro cofnodion cyfarfod a gynhaliwyd ac ni ellir adfer cyfarfod a ganslwyd. Ni chofnodir y rhai a oedd yn bresennol.",
  "p.meetings.plan_heading": "Cynllunio cyfarfod",
  "p.meetings.plan_says":
    "Teitl o hyd at {title} nod a dyddiad. Mae'r rhaglen yn dal hyd at {items} eitem o hyd at {chars} nod yr un; gall eitem bwyntio at dasg, risg, carreg filltir neu fater o'r cynllun hwn.",
  "p.meetings.f_title": "Teitl (hyd at {max} nod)",
  "p.meetings.f_date": "Y dyddiad y mae wedi'i gynllunio ar ei gyfer",
  "p.meetings.agenda_item": "Eitem rhaglen {n}",
  "p.meetings.f_item_text": "Pwnc eitem rhaglen {n} (hyd at {max} nod)",
  "p.meetings.f_item_link": "Y cofnod y mae eitem rhaglen {n} yn ymwneud ag ef",
  "p.meetings.no_record": "Dim cofnod",
  "p.meetings.records_loading": "Yn llwytho cofnodion y cynllun…",
  "p.meetings.remove_item": "Tynnu eitem rhaglen {n}",
  "p.meetings.add_item": "Ychwanegu eitem rhaglen",
  "p.meetings.plan": "Cynllunio'r cyfarfod",
  "p.meetings.planned": "Wedi'i gynllunio: {title}, ar {date}.",
  "p.meetings.list_heading": "Cyfarfodydd y cynllun, y diweddaraf yn gyntaf",
  "p.meetings.pdf_says":
    "Mae pob cyfarfod yn llwytho i lawr fel dogfen PDF sy'n dal yr hyn y mae'r dudalen hon yn ei ddangos; mae ei eiriau sefydlog (y penawdau a'r cyflwr) yn Saesneg.",
  "p.meetings.loading": "Yn llwytho'r cyfarfodydd…",
  "p.meetings.none": "Dim cyfarfodydd eto.",
  "p.meetings.status_planned": "wedi'i gynllunio",
  "p.meetings.status_held": "wedi'i gynnal",
  "p.meetings.status_cancelled": "wedi'i ganslo",
  "p.meetings.held_on": "cynhaliwyd ar {date}",
  "p.meetings.scheduled_on": "wedi'i gynllunio ar gyfer {date}",
  "p.meetings.show": "Agor y cyfarfod {title}",
  "p.meetings.hide": "Cau'r cyfarfod {title}",
  "p.meetings.pdf": "Llwytho i lawr fel PDF",
  "p.meetings.pdf_named": "Llwytho'r cyfarfod {title} i lawr fel PDF",
  "p.meetings.agenda_heading": "Rhaglen",
  "p.meetings.agenda_none": "Dim eitemau rhaglen.",
  "p.meetings.minutes_heading": "Cofnodion",
  "p.meetings.outcomes_heading": "Canlyniadau",
  "p.meetings.outcomes_none": "Ni chofnodwyd unrhyw ganlyniadau.",
  "p.meetings.outcome_decision": "Penderfyniad",
  "p.meetings.outcome_action": "Gweithred",
  "p.meetings.outcome_note": "Nodyn",
  "p.meetings.about": "ynghylch {record}",
  "p.meetings.link_gone": "ynghylch cofnod nad yw yno mwyach",
  "p.meetings.task_made": "y dasg a wnaed o ganlyniad {n}",
  "p.meetings.held_kept":
    "Mae'r cyfarfod hwn yn gofnod: ni newidir ei gofnodion na'i ganlyniadau.",
  "p.meetings.cancelled_kept":
    "Canslwyd y cyfarfod hwn. Mae'n gofnod ac ni ellir ei adfer.",
  "p.meetings.held_heading": "Cofnodi {title} fel un a gynhaliwyd",
  "p.meetings.held_says":
    "Cofnodion o hyd at {minutes} nod, a hyd at {items} canlyniad o hyd at {chars} nod yr un: pob un yn benderfyniad, yn weithred neu'n nodyn, a gall pob un bwyntio at gofnod o'r cynllun hwn. Y dyddiad a gynhaliwyd yw'r dyddiad a gynlluniwyd oni roddwch un arall. Gwneir hyn unwaith: ni ellir cywiro'r cofnodion wedyn.",
  "p.meetings.f_minutes": "Cofnodion (hyd at {max} nod)",
  "p.meetings.f_held_on":
    "Y dyddiad y cynhaliwyd ef (gwag ar gyfer y dyddiad a gynlluniwyd)",
  "p.meetings.outcome_n": "Canlyniad {n}",
  "p.meetings.f_outcome_kind": "Beth yw canlyniad {n}",
  "p.meetings.choose_kind": "Dewiswch…",
  "p.meetings.f_outcome_text": "Canlyniad {n} mewn geiriau (hyd at {max} nod)",
  "p.meetings.f_outcome_link": "Y cofnod y mae canlyniad {n} yn ymwneud ag ef",
  "p.meetings.remove_outcome": "Tynnu canlyniad {n}",
  "p.meetings.add_outcome": "Ychwanegu canlyniad",
  "p.meetings.record_held": "Cofnodi fel un a gynhaliwyd",
  "p.meetings.cancel_meeting": "Canslo'r cyfarfod {title}",
  "p.meetings.confirm_held":
    "Cofnodi {title} fel un a gynhaliwyd? Ni ellir cywiro ei gofnodion na'i ganlyniadau wedyn.",
  "p.meetings.confirm_cancel":
    "Canslo {title}? Ni ellir adfer cyfarfod a ganslwyd.",
  "p.meetings.held_done": "Wedi'i gofnodi fel un a gynhaliwyd: {title}.",
  "p.meetings.cancelled_done": "Wedi'i ganslo: {title}.",
  "p.meetings.problem_title": "Rhowch deitl o hyd at {title} nod.",
  "p.meetings.problem_date": "Rhowch ddyddiad.",
  "p.meetings.problem_agenda_count":
    "Mae rhaglen yn dal {items} eitem ar y mwyaf.",
  "p.meetings.problem_outcome_count":
    "Mae cyfarfod yn dal {items} canlyniad ar y mwyaf.",
  "p.meetings.problem_item_text": "Ysgrifennwch ef mewn hyd at {chars} nod.",
  "p.meetings.problem_minutes":
    "Ysgrifennwch y cofnodion, mewn hyd at {minutes} nod.",
  "p.meetings.problem_outcome_kind":
    "Dewiswch benderfyniad, gweithred neu nodyn.",
  "p.meetings.problem_on_line": "Ar gyfer {line}: {problem}",
  "p.meetings.could_not_load": "Methu llwytho'r cyfarfodydd.",
  "p.meetings.could_not_save": "Ni newidiwyd y cyfarfod.",
  "p.meetings.refused_gone":
    "Gwrthodwyd: nid yw'r cyfarfod hwn, na'r cynllun, yn bodoli mwyach. Darllenwyd y rhestr eto.",
  "p.meetings.refused_settled":
    "Gwrthodwyd: mae'r cyfarfod hwn eisoes wedi'i gynnal neu ei ganslo, felly mae'n gofnod ac ni chaiff ei newid. Darllenwyd ef eto.",
  "p.meetings.refused_link":
    "Gwrthodwyd: nid yw cofnod y mae eitem yn pwyntio ato yn gofnod o'r cynllun hwn mwyach. Ni chadwyd dim; dewiswch y cofnodion eto.",
  "p.meetings.refused_not_held":
    "Gwrthodwyd: cynigir tasgau o gyfarfod a gynhaliwyd ac sydd â chofnodion yn unig.",
  "p.meetings.refused_commit_state":
    "Gwrthodwyd: nid yw'r cyfarfod wedi'i gynnal, neu mae gan un o'r gweithredoedd hyn dasg erbyn hyn. Ni chrëwyd dim; darllenwyd y cyfarfod eto, felly gwiriwch eto.",
  "p.meetings.refused_commit_invalid":
    "Gwrthodwyd: nid yw cynnig yn barod mwyach. Ni chrëwyd dim; gwiriwch y cynigion eto.",
  "p.meetings.refused_proposals":
    "Gwrthodwyd: anfonwch rhwng 1 a {count} cynnig.",
  "p.meetings.tasks_heading": "Tasgau o'r gweithredoedd",
  "p.meetings.tasks_says":
    "Ar gyfer pob gweithred heb dasg eto gallwch gynnig un: teitl o hyd at {max} nod a darn o'r cofnodion sy'n ei gefnogi, o {min} nod o leiaf (anwybyddir priflythrennau a bylchau). Mae aseinai yn ddewisol a rhaid iddo fod eisoes ar dasgau'r cynllun hwn neu ar ei siart cyfrifoldebau, fel cyfeiriad megis person:…; mae dyddiad dyledus yn ddewisol, o {first} i {last}; mae pwyntiau'n mynd o 0 i {points}. Hyd at {count} ar y tro. Nid yw gwirio'n ysgrifennu dim; crëir y tasgau wedyn i gyd neu ddim, a chaiff gweithred un dasg yn unig.",
  "p.meetings.proposal_legend": "Gweithred {n}: {text}",
  "p.meetings.f_propose": "Cynnig tasg ar gyfer gweithred {n}",
  "p.meetings.f_task_title":
    "Teitl y dasg ar gyfer gweithred {n} (hyd at {max} nod)",
  "p.meetings.f_excerpt":
    "Darn o'r cofnodion ar gyfer gweithred {n} (o {min} nod o leiaf)",
  "p.meetings.f_assignee": "Aseinai ar gyfer gweithred {n} (cyfeiriad dewisol)",
  "p.meetings.f_due": "Dyddiad dyledus ar gyfer gweithred {n} (dewisol)",
  "p.meetings.f_points": "Pwyntiau ar gyfer gweithred {n} (dewisol, 0 i {max})",
  "p.meetings.check": "Gwirio'r cynigion",
  "p.meetings.create_tasks": "Creu'r tasgau",
  "p.meetings.none_chosen":
    "Ni ddewiswyd unrhyw gynnig, felly ni anfonwyd dim.",
  "p.meetings.checked_one":
    "Gwiriwyd, ni ysgrifennwyd dim: mae {n} cynnig yn barod, {dropped} heb fod yn barod.",
  "p.meetings.checked_two":
    "Gwiriwyd, ni ysgrifennwyd dim: mae {n} gynnig yn barod, {dropped} heb fod yn barod.",
  "p.meetings.checked_few":
    "Gwiriwyd, ni ysgrifennwyd dim: mae {n} chynnig yn barod, {dropped} heb fod yn barod.",
  "p.meetings.checked_many":
    "Gwiriwyd, ni ysgrifennwyd dim: mae {n} chynnig yn barod, {dropped} heb fod yn barod.",
  "p.meetings.checked_other":
    "Gwiriwyd, ni ysgrifennwyd dim: mae {n} cynnig yn barod, {dropped} heb fod yn barod.",
  "p.meetings.ready": "Yn barod, heb aseinai.",
  "p.meetings.ready_for": "Yn barod, ar gyfer {who}.",
  "p.meetings.not_all_ready":
    "Rhaid i bob cynnig a ddewiswyd fod yn barod cyn y gellir creu'r tasgau: newidiwch y rhai nad ydynt yn barod neu dad-diciwch hwy, a gwiriwch eto.",
  "p.meetings.check_again":
    "Mae'r cynigion wedi newid ers eu gwirio: gwiriwch hwy eto.",
  "p.meetings.confirm_tasks_one":
    "Creu {n} dasg o weithredoedd {title}? Caiff gweithred un dasg yn unig.",
  "p.meetings.confirm_tasks_two":
    "Creu {n} dasg o weithredoedd {title}? Caiff gweithred un dasg yn unig.",
  "p.meetings.confirm_tasks_many":
    "Creu {n} thasg o weithredoedd {title}? Caiff gweithred un dasg yn unig.",
  "p.meetings.confirm_tasks_other":
    "Creu {n} tasg o weithredoedd {title}? Caiff gweithred un dasg yn unig.",
  "p.meetings.tasks_made_one":
    "Crëwyd {n} dasg; mae wedi'i chysylltu o dan ei gweithred.",
  "p.meetings.tasks_made_two":
    "Crëwyd {n} dasg; mae pob un wedi'i chysylltu o dan ei gweithred.",
  "p.meetings.tasks_made_many":
    "Crëwyd {n} thasg; mae pob un wedi'i chysylltu o dan ei gweithred.",
  "p.meetings.tasks_made_other":
    "Crëwyd {n} tasg; mae pob un wedi'i chysylltu o dan ei gweithred.",
  "p.meetings.could_not_check": "Ni ellid gwirio'r cynigion.",
  "p.meetings.could_not_create": "Ni chrëwyd y tasgau.",
  "p.meetings.dropped_title_invalid":
    "Heb fod yn barod: mae'r teitl yn wag neu'n rhy hir.",
  "p.meetings.dropped_excerpt_not_in_minutes":
    "Heb fod yn barod: ni cheir y darn yn y cofnodion, neu mae'n rhy fyr.",
  "p.meetings.dropped_outcome_not_found":
    "Heb fod yn barod: nid oes gan y cyfarfod ganlyniad o'r fath.",
  "p.meetings.dropped_outcome_not_an_action":
    "Heb fod yn barod: nid gweithred yw'r canlyniad hwnnw.",
  "p.meetings.dropped_outcome_already_has_a_task":
    "Heb fod yn barod: mae gan y weithred honno dasg eisoes.",
  "p.meetings.dropped_due_outside_window":
    "Heb fod yn barod: mae'r dyddiad dyledus y tu allan i'r dyddiadau a ganiateir.",
  "p.meetings.dropped_points_invalid":
    "Heb fod yn barod: mae'r pwyntiau y tu allan i'r amrediad a ganiateir.",
  "p.meetings.dropped_assignee_not_in_plan":
    "Heb fod yn barod: nid yw'r aseinai yn un o bobl y cynllun hwn (ar ei dasgau neu ei siart cyfrifoldebau).",
  "p.meetings.dropped_outcome_proposed_twice":
    "Heb fod yn barod: cynigir yr un weithred ddwywaith.",
  "p.meetings.dropped_other":
    "Heb fod yn barod, am reswm nad yw'r dudalen hon yn ei wybod.",
  "p.meetings.problem_proposals_count":
    "Cynigiwch {count} tasg ar y mwyaf ar y tro.",
  "p.meetings.problem_task_title": "Rhowch deitl o hyd at {max} nod i'r dasg.",
  "p.meetings.problem_excerpt":
    "Dyfynnwch ddarn o {min} nod o leiaf sydd yn y cofnodion.",
  "p.meetings.problem_due":
    "Rhaid i'r dyddiad dyledus syrthio o wythnos cyn y cyfarfod i flwyddyn ar ei ôl.",
  "p.meetings.problem_points": "Mae pwyntiau'n rhif cyfan o 0 i {points}.",
  "p.lessons.title": "Gwersi a ddysgwyd",
  "p.lessons.title_ppm": "Gwersi a ddysgwyd — PPM",
  "p.lessons.link": "Gwersi a ddysgwyd",
  "p.lessons.intro":
    "Caiff gwers ei chofnodi ar borth cyfnod neu pan gaiff y cynllun ei gau. Ni chaiff byth ei newid: gellir ei thynnu'n ôl yn unig, ac nid yw gwers a dynnwyd yn ôl yn cael ei dangos mwyach (erys yn y llwybr archwilio). Dangosir ei gwersi i gynnig newydd y mae ei deitl yn debyg i deitl y cynllun hwn.",
  "p.lessons.record_heading": "Cofnodi gwers",
  "p.lessons.record_says":
    "Pryd (porth neu gau), beth ydyw, crynodeb o hyd at {max} nod ac, os dymunwch, manylion o hyd at {bytes} beit (mae llythyren ag acen neu sgript arall yn cymryd mwy nag un) a'r dasg, y risg, y garreg filltir neu'r mater o'r cynllun hwn y mae'n ymwneud ag ef.",
  "p.lessons.f_occasion": "Pryd",
  "p.lessons.choose_occasion": "Dewiswch borth neu gau…",
  "p.lessons.closure": "Cau",
  "p.lessons.occasion_other": "Achlysur arall",
  "p.lessons.f_category": "Beth ydyw",
  "p.lessons.category_went_well": "Aeth yn dda",
  "p.lessons.category_went_badly": "Aeth yn wael",
  "p.lessons.category_recommendation": "Argymhelliad",
  "p.lessons.category_other": "Math arall",
  "p.lessons.f_summary": "Crynodeb (hyd at {max} nod)",
  "p.lessons.f_detail": "Manylion (dewisol, hyd at {bytes} beit)",
  "p.lessons.f_link": "Y cofnod y mae'n ymwneud ag ef (dewisol)",
  "p.lessons.record": "Cofnodi'r wers",
  "p.lessons.recorded": "Wedi'i chofnodi: {summary}",
  "p.lessons.problem_occasion": "Dewiswch borth neu gau.",
  "p.lessons.problem_category":
    "Dewiswch aeth yn dda, aeth yn wael neu argymhelliad.",
  "p.lessons.problem_summary": "Ysgrifennwch grynodeb o hyd at {max} nod.",
  "p.lessons.problem_detail": "Mae'r manylion yn hirach na {bytes} beit.",
  "p.lessons.list_heading": "Gwersi'r cynllun, yr hynaf yn gyntaf",
  "p.lessons.loading": "Yn llwytho'r gwersi…",
  "p.lessons.none": "Dim gwersi eto.",
  "p.lessons.count_one": "{n} wers.",
  "p.lessons.count_two": "{n} wers.",
  "p.lessons.count_other": "{n} gwers.",
  "p.lessons.recorded_on": "cofnodwyd ar {date}",
  "p.lessons.recorded_on_by": "cofnodwyd ar {date} gan {who}",
  "p.lessons.link_unlisted":
    "ynghylch cofnod nad yw ymhlith tasgau, risgiau, cerrig milltir a materion y cynllun a restrir yma",
  "p.lessons.withdraw": "Tynnu'r wers {summary} yn ôl",
  "p.lessons.withdraw_short": "Tynnu'n ôl",
  "p.lessons.confirm_withdraw":
    "Tynnu'r wers “{summary}” yn ôl? Ni chaiff ei dangos mwyach, yma nac i gynigion newydd; erys yn y llwybr archwilio.",
  "p.lessons.withdrawn": "Wedi'i thynnu'n ôl: {summary}",
  "p.lessons.could_not_load": "Methu llwytho'r gwersi.",
  "p.lessons.could_not_save": "Ni newidiwyd y wers.",
  "p.lessons.refused_gone": "Gwrthodwyd: nid yw'r cynllun yn bodoli mwyach.",
  "p.lessons.refused_withdrawn":
    "Gwrthodwyd: mae'r wers honno eisoes wedi'i thynnu'n ôl. Darllenwyd y rhestr eto.",
  "p.lessons.refused_link":
    "Gwrthodwyd: nid yw'r cofnod a ddewiswyd yn gofnod o'r cynllun hwn mwyach. Ni chofnodwyd dim; dewiswch ef eto.",
  "p.lessons.refs_heading": "Yr hyn sy'n cyfeirio at gofnod",
  "p.lessons.refs_says":
    "Dewiswch un o dasgau, risgiau, cerrig milltir neu faterion y cynllun i restru'r eitemau cyfarfod a'r gwersi sy'n pwyntio ato (hyd at 100 o bob un).",
  "p.lessons.f_target": "Y cofnod",
  "p.lessons.choose_target": "Dewiswch gofnod…",
  "p.lessons.show_refs": "Dangos yr hyn sy'n cyfeirio ato",
  "p.lessons.problem_target": "Dewiswch gofnod yn gyntaf.",
  "p.lessons.refs_count_one": "Mae {n} eitem yn cyfeirio ato.",
  "p.lessons.refs_count_other": "Mae {n} eitem yn cyfeirio ato.",
  "p.lessons.refs_meetings": "Eitemau cyfarfod",
  "p.lessons.refs_lessons": "Gwersi sy'n pwyntio ato",
  "p.lessons.refs_agenda": "Rhaglen",
  "p.lessons.refused_no_record":
    "Nid yw'r cofnod hwnnw'n gofnod o'r cynllun hwn mwyach, neu ni allwch ei ddarllen.",
  "p.lessons.could_not_read_refs": "Methu darllen yr hyn sy'n cyfeirio ato.",
  "p.lessons.similar": "Gwersi o gynlluniau tebyg",
  "p.lessons.similar_named": "Gwersi o gynlluniau fel {title}",
  "p.lessons.similar_heading": "Gwersi o gynlluniau fel {title}",
  "p.lessons.similar_says":
    "Paru ar y teitl yn unig, yn erbyn pob cynllun sydd â gwersi, wedi'i gau ai peidio, y paru gorau yn gyntaf. Y paruwr sy'n rhoi'r sgôr a'r hyder.",
  "p.lessons.similar_none": "Nid oes gan unrhyw gynllun tebyg wersi.",
  "p.lessons.match": "paru {score}, hyder {confidence}.",
  "p.lessons.match_title": "Teitlau {score} yn debyg.",
  "p.lessons.confidence_high": "uchel",
  "p.lessons.confidence_medium": "canolig",
  "p.lessons.confidence_low": "isel",
  "p.lessons.refused_proposal_gone":
    "Nid yw'r cynnig hwnnw'n bodoli mwyach, neu ni allwch ei ddarllen.",
  "p.lessons.could_not_read_similar": "Methu darllen gwersi cynlluniau tebyg.",
  "p.director_pack.open_by_severity": "Ar agor yn ôl difrifoldeb: {list}",
  "p.director_pack.issues_overdue": "Materion hwyr: {n}",
  "p.director_pack.issues_in_window":
    "Yn y cyfnod: {raised} wedi'u codi, {resolved} wedi'u datrys",
  "p.director_pack.oldest_issue":
    "Y mater agored hynaf: {title} (diwrnodau calendr ar agor: {n})",
  "p.director_pack.approved_not_implemented":
    "Wedi'u cymeradwyo ond heb eu gweithredu eto: {n}",
  "p.director_pack.decided_in_window": "Penderfynwyd yn y cyfnod: {n}",
  "p.director_pack.changes_by_status": "Yn ôl statws: {list}",
  "p.director_pack.oldest_change":
    "Y cais newid agored hynaf: {title} (diwrnodau calendr ar agor: {n})",
  "p.live_pack.heading": "Darlleniadau'r rhaglenni, nawr",
  "p.live_pack.says":
    "Wedi'u darllen nawr o'r cynlluniau y gallwch eu darllen, wedi'u llunio fel y mae pecyn y cyfarwyddwyr yn eu llunio. Mae pecyn a gyhoeddwyd yn cadw'r ffigurau y cafodd ei gyhoeddi gyda nhw; dim ond o becyn a gyhoeddwyd y daw pwynt blaenorol y siart twymyn.",
  "p.live_pack.f_ac": "Cost gwirioneddol ar gyfer gwerth a enillwyd",
  "p.live_pack.ac_budget_lines": "Llinellau cyllideb (y rhagosodiad)",
  "p.live_pack.ac_labour": "Cost llafur a gofnodwyd",
  "p.live_pack.ac_both": "Llinellau cyllideb a chost llafur",
  "p.live_pack.f_window":
    "Materion a cheisiadau newid dros y diwrnodau diwethaf ({min} i {max}; gwag am 30)",
  "p.live_pack.read_again": "Darllen eto",
  "p.live_pack.problem_window":
    "Rhaid i nifer y diwrnodau fod yn rhif cyfan o {min} i {max}, neu'n wag am 30.",
  "p.live_pack.could_not_read_fever": "Methu darllen siart twymyn y byffer.",
  "p.live_pack.could_not_read_evm": "Methu darllen y gwerth a enillwyd.",
  "p.live_pack.could_not_read_benefits": "Methu darllen y buddion.",
  "p.live_pack.could_not_read_issues":
    "Methu darllen y materion a'r ceisiadau newid.",
  "p.live_pack.issues_heading": "Materion a cheisiadau newid",
  "p.live_pack.issues_none":
    "Ni allwch ddarllen unrhyw gynllun sydd â materion neu geisiadau newid.",
  "p.live_pack.nothing": "Dim byd i'w ddangos.",
  "p.forecast.heading": "Rhagolwg wrth gwblhau",
  "p.forecast.says":
    "Yr amcangyfrif wrth gwblhau yw'r cost gwirioneddol hyd yma ynghyd â'r amcangyfrif i gwblhau. Yr amcangyfrif i gwblhau yw'r ffigur rheoli prosiect cyfan diweddaraf yn arian cyfred y rhagolwg, neu fel arall yr hyn y mae'r llinell sylfaen ddiweddaraf yn dal i'w gynllunio. Wedi'i ddarllen nawr; ni chedwir dim.",
  "p.forecast.absent_no_currency":
    "Dim rhagolwg: nid oes gan y cynllun linell sylfaen cyllideb na ffigur rheoli prosiect cyfan, felly nid oes arian cyfred i ragweld ynddo.",
  "p.forecast.c_actual": "Cost gwirioneddol hyd yma",
  "p.forecast.c_etc": "Amcangyfrif i gwblhau",
  "p.forecast.c_eac": "Amcangyfrif wrth gwblhau",
  "p.forecast.c_plans": "Cynlluniau",
  "p.forecast.not_known": "anhysbys",
  "p.forecast.etc_tpc": "o'r ffigur rheoli prosiect cyfan diweddaraf",
  "p.forecast.etc_baseline":
    "o'r hyn y mae'r llinell sylfaen yn dal i'w gynllunio",
  "p.forecast.no_baseline_used": "Ni ddefnyddiwyd llinell sylfaen cyllideb.",
  "p.forecast.baseline_used":
    "Yn defnyddio fersiwn {version} o'r llinell sylfaen cyllideb.",
  "p.forecast.as_of": "Darllenwyd {date}.",
  "p.forecast.other_currency":
    "Nid yw cost gwirioneddol a gofnodwyd mewn arian cyfred heblaw {currency} wedi'i ychwanegu.",
  "p.forecast.baselines_heading": "Llinellau sylfaen cyllideb",
  "p.forecast.baselines_says":
    "Llinell sylfaen yw'r gyllideb a gymeradwywyd fesul cyfnod, mewn un arian cyfred. Unwaith y caiff ei chymeradwyo mae wedi'i rhewi ac ni chaiff ei golygu byth; fersiwn newydd yw ail-sylfaenu, ac mae angen rheswm ar bob fersiwn ar ôl y cyntaf. Mae llinell sylfaen yn dal 1 i {max} cyfnod, pob un â diwedd nad yw cyn ei ddechrau a swm a gynlluniwyd nad yw'n is na sero.",
  "p.forecast.no_baselines": "Ni chymeradwywyd unrhyw linell sylfaen cyllideb.",
  "p.forecast.version_line":
    "Fersiwn {version} · {currency} · cymeradwywyd {date}",
  "p.forecast.period_line": "{start} i {end}: {amount}",
  "p.forecast.first_baseline_heading": "Cymeradwyo'r llinell sylfaen gyntaf",
  "p.forecast.rebaseline_heading": "Cymeradwyo fersiwn {version}",
  "p.forecast.f_currency": "Arian cyfred (tair llythyren)",
  "p.forecast.periods_legend": "Cyfnodau",
  "p.forecast.f_start": "Cyfnod {n} yn dechrau",
  "p.forecast.f_end": "Cyfnod {n} yn gorffen",
  "p.forecast.f_amount": "Swm a gynlluniwyd cyfnod {n}",
  "p.forecast.remove_period": "Tynnu cyfnod {n}",
  "p.forecast.add_period": "Ychwanegu cyfnod",
  "p.forecast.f_reason": "Rheswm (dewisol ar gyfer y cyntaf)",
  "p.forecast.f_reason_needed":
    "Pam mae'r gyllideb yn cael ei hail-sylfaenu (angenrheidiol)",
  "p.forecast.approve": "Cymeradwyo'r llinell sylfaen",
  "p.forecast.confirm_baseline":
    "Cymeradwyo fersiwn {version} o'r llinell sylfaen cyllideb? Unwaith y caiff ei chymeradwyo mae wedi'i rhewi ac ni ellir ei newid na'i thynnu.",
  "p.forecast.baseline_approved": "Fersiwn {version} wedi'i chymeradwyo.",
  "p.forecast.problem_currency":
    "Rhaid i'r arian cyfred fod yn god tair llythyren, fel GBP neu EUR.",
  "p.forecast.problem_no_periods": "Rhowch o leiaf un cyfnod.",
  "p.forecast.problem_too_many":
    "Mae llinell sylfaen yn dal {max} cyfnod ar y mwyaf.",
  "p.forecast.problem_dates":
    "Mae angen dyddiad dechrau a dyddiad gorffen ar bob cyfnod.",
  "p.forecast.problem_order": "Ni all cyfnod orffen cyn iddo ddechrau.",
  "p.forecast.problem_amount":
    "Rhaid i bob swm a gynlluniwyd fod yn rhif, heb fod yn is na sero.",
  "p.forecast.problem_reason": "Mae angen rheswm ar gyfer ail-sylfaenu.",
  "p.forecast.problem_reason_long":
    "Mae'r rheswm yn rhy hir: {bytes} beit ar y mwyaf.",
  "p.forecast.problem_same":
    "Mae hyn yr un fath â'r fersiwn ddiweddaraf; ni anfonwyd dim.",
  "p.forecast.refused_gone":
    "Nid yw'r cynllun hwn yn bodoli mwyach, neu ni allwch ei ddarllen.",
  "p.forecast.refused_baseline":
    "Gwrthodwyd y llinell sylfaen: efallai bod fersiwn arall wedi'i chymeradwyo yn y cyfamser, sy'n golygu bod angen rheswm. Darllenwyd y rhestr eto.",
  "p.forecast.could_not_approve": "Methu cymeradwyo'r llinell sylfaen.",
  "p.forecast.could_not_read": "Methu darllen y rhagolwg.",
  "p.forecast.could_not_read_baselines":
    "Methu darllen y llinellau sylfaen cyllideb.",
  "p.forecast.could_not_read_lines": "Methu darllen y llinellau cyllideb.",
  "p.forecast.tranches_heading": "Cyllid a ddelir tan borth",
  "p.forecast.tranches_says":
    "Mae llinell gyllideb â phorth cyllido yn cael ei dal nes bod cam y cynllun yn cyrraedd y porth hwnnw; yna gellir ei rhyddhau, unwaith, a dim ond wedyn y gellir cofnodi cost gwirioneddol yn ei herbyn. Ni ellir dadwneud rhyddhau.",
  "p.forecast.stage_now": "Cam y cynllun: {stage}.",
  "p.forecast.stage_none": "Nid yw'r cynllun wedi pasio unrhyw borth eto.",
  "p.forecast.no_tranches":
    "Nid oes llinell gyllideb yn cael ei dal tan borth.",
  "p.forecast.gate_line": "wedi'i dal tan {gate}",
  "p.forecast.state_released": "rhyddhawyd {date}",
  "p.forecast.state_held": "yn dal wedi'i dal: nid yw'r porth wedi'i basio",
  "p.forecast.release": "Rhyddhau {description}",
  "p.forecast.confirm_release":
    "Rhyddhau {description}, a ddelir tan {gate}? Ni ellir dadwneud rhyddhau.",
  "p.forecast.released": "{description} wedi'i ryddhau.",
  "p.forecast.refused_line_gone":
    "Nid yw'r llinell gyllideb neu'r cynllun hwnnw'n bodoli mwyach.",
  "p.forecast.refused_register":
    "Gwrthodwyd: mae cofrestr y rhaglen yn anghyflawn. Cwblhewch hi ar dudalen cyflawnrwydd y gofrestr yn gyntaf.",
  "p.forecast.refused_release":
    "Gwrthodwyd: nid yw'r llinell yn cael ei dal mwyach, neu nid yw ei phorth wedi'i basio. Darllenwyd y llinellau eto.",
  "p.forecast.could_not_release": "Methu rhyddhau'r llinell.",
  "p.forecast.rollup_heading": "Rhagolwg wrth gwblhau, wedi'i grynhoi",
  "p.forecast.rollup_says":
    "O un cynllun dros y cynlluniau oddi tano, hyd at {max} lefel o ddyfnder, un rhes i bob arian cyfred: nid yw arian cyfred byth yn cael eu hadio at ei gilydd. Mae cynlluniau heb arian cyfred i ragweld ynddo yn cael eu cyfrif, nid eu hadio.",
  "p.forecast.f_plan": "Cynllun",
  "p.forecast.choose_plan": "Dewiswch gynllun",
  "p.forecast.f_depth": "Lefelau o ddyfnder (1 i {max}; gwag am y cyfan)",
  "p.forecast.show_rollup": "Dangos y rhagolwg",
  "p.forecast.problem_plan": "Dewiswch gynllun.",
  "p.forecast.problem_depth":
    "Rhaid i'r lefelau o ddyfnder fod yn rhif cyfan o 1 i {max}, neu'n wag.",
  "p.forecast.refused_plan_gone":
    "Nid yw'r cynllun hwnnw'n bodoli mwyach, neu ni allwch ei ddarllen.",
  "p.forecast.could_not_read_rollup":
    "Methu darllen y rhagolwg wedi'i grynhoi.",
  "p.forecast.rollup_line_one": "O {name}: darllenwyd {n} cynllun, {date}.",
  "p.forecast.rollup_line_other":
    "O {name}: darllenwyd {n} o gynlluniau, {date}.",
  "p.forecast.rollup_unreadable":
    "Cynlluniau a adawyd allan o'r rhagolwg hwn am na ellir adio eu llinell sylfaen cyllideb: {n}.",
  "p.forecast.rollup_truncated":
    "Mae'r goeden yn fwy nag y mae'r gwasanaeth yn ei cherdded; mae'r ffigurau'n cwmpasu rhan ohoni.",
  "p.forecast.rollup_revisits_one":
    "Cyrhaeddwyd {n} cynllun ddwywaith a'i gyfrif unwaith.",
  "p.forecast.rollup_revisits_other":
    "Cyrhaeddwyd {n} o gynlluniau ddwywaith a'u cyfrif unwaith.",
  "p.forecast.rollup_no_currency_one":
    "Nid oes gan {n} cynllun arian cyfred i ragweld ynddo ac nid yw wedi'i adio.",
  "p.forecast.rollup_no_currency_other":
    "Nid oes gan {n} o gynlluniau arian cyfred i ragweld ynddo ac nid ydynt wedi'u hadio.",
  "p.forecast.rollup_empty": "Nid oes gan unrhyw gynllun yma ragolwg.",
  "p.value.heading": "Gwerth a wireddwyd",
  "p.value.says":
    "Wedi'i ddarllen nawr o'r gwerth a gofnodwyd; ni chedwir dim. Mae'r elw ar fuddsoddiad yn gosod pob pwynt gwerth yn erbyn y cost gwirioneddol a gofnodwyd, ac fe'i hatelir pan fo'r llinellau cyllideb yn defnyddio mwy nag un arian cyfred, gan nad oes arian cyfred yn cael ei drosi. Mae ffigur na ellir ei nodi yn dweud pam, byth sero.",
  "p.value.roi": "Elw ar fuddsoddiad: {pct}",
  "p.value.roi_absent": "Elw ar fuddsoddiad heb ei nodi: {reason}",
  "p.value.measured_share":
    "tystiolaeth wedi'i mesur: {pct} o'r pwyntiau gwerth",
  "p.value.ttv_one":
    "Amser i werth: canolrif {p50} diwrnod calendr, 85fed canradd {p85} ({n} arsylwad)",
  "p.value.ttv_other":
    "Amser i werth: canolrif {p50} diwrnod calendr, 85fed canradd {p85} ({n} o arsylwadau)",
  "p.value.ttv_absent": "Amser i werth heb ei nodi: {reason}",
  "p.value.adoption":
    "Mabwysiadu: {pct} ({active} o {target} defnyddiwr yn weithredol dros {days} diwrnod)",
  "p.value.adoption_definition": "defnyddiwr gweithredol yw: {definition}",
  "p.value.adoption_absent": "Mabwysiadu heb ei nodi: {reason}",
  "p.value.adoption_none": "Ni chofnodwyd unrhyw ddarlleniad mabwysiadu.",
  "p.value.absent_unrealized": "ni chofnodwyd unrhyw werth",
  "p.value.absent_no_denominator":
    "nid oes dim i'w osod yn ei erbyn (dim cost gwirioneddol, na tharged)",
  "p.value.absent_mixed_currency":
    "mae'r arian, a enillwyd ac a wariwyd, mewn mwy nag un arian cyfred",
  "p.value.absent_no_baseline": "nid oes llinell sylfaen cyllideb",
  "p.value.absent_no_responses": "nid oes neb wedi ymateb",
  "p.value.absent_overflow": "mae'r ffigur yn rhy fawr i'w gyfrifo",
  "p.value.absent_other": "ni ddywedodd y gwasanaeth pam",
  "p.value.case_heading": "Targedau'r achos busnes",
  "p.value.no_targets": "Ni chofnodwyd unrhyw darged achos busnes.",
  "p.value.target_line":
    "{metric}: o {baseline} i {target} · {source} · cymeradwywyd {date}",
  "p.value.source_charter": "y siarter",
  "p.value.source_gate_review": "adolygiad porth",
  "p.value.source_other": "ffynhonnell arall",
  "p.value.to_costs": "Cofnodi targed ar y dudalen costau",
  "p.value.point_heading": "Cofnodi gwerth a arsylwyd",
  "p.value.point_says":
    "Mae gwerth wedi'i fesur, wedi'i amcangyfrif neu wedi'i honni. Gydag arian cyfred mae'n swm o arian; hebddo, rhif cyfan yn uned y mesur ei hun. Ni ellir newid pwynt gwerth yma unwaith y caiff ei gofnodi. Gall un pwynt gwerth i bob cynllun fod y gwerth mesuradwy cyntaf: mae'n atal cloc amser i werth, a ddechreuwyd gan y targed achos busnes cyntaf, ac ni ellir ei symud.",
  "p.value.f_value": "Gwerth",
  "p.value.f_currency": "Arian cyfred (tair llythyren, neu'n wag)",
  "p.value.f_method": "Sut y cyrhaeddwyd ato",
  "p.value.method_measured": "wedi'i fesur",
  "p.value.method_estimated": "wedi'i amcangyfrif",
  "p.value.method_asserted": "wedi'i honni",
  "p.value.f_evidence": "Tystiolaeth (dolen neu gyfeirnod, dewisol)",
  "p.value.f_first": "Dyma'r gwerth mesuradwy cyntaf",
  "p.value.record_point": "Cofnodi'r gwerth",
  "p.value.confirm_first":
    "Cofnodi hwn fel gwerth mesuradwy cyntaf y cynllun? Mae'n atal y cloc amser i werth ac ni ellir ei symud.",
  "p.value.point_recorded": "Gwerth wedi'i gofnodi.",
  "p.value.problem_currency":
    "Rhaid i'r arian cyfred fod yn god tair llythyren, neu'n wag.",
  "p.value.problem_amount": "Rhaid i'r gwerth fod yn swm o arian.",
  "p.value.problem_whole":
    "Heb arian cyfred, rhaid i'r gwerth fod yn rhif cyfan.",
  "p.value.problem_method": "Dewiswch sut y cyrhaeddwyd at y gwerth.",
  "p.value.refused_first_taken":
    "Gwrthodwyd: mae gan y cynllun hwn werth mesuradwy cyntaf eisoes; mae'r cloc yn stopio unwaith.",
  "p.value.refused_value": "Gwrthodwyd y gwerth.",
  "p.value.refused_gone":
    "Nid yw'r cynllun hwn yn bodoli bellach, neu ni allwch ei ddarllen.",
  "p.value.could_not_read": "Methu darllen y gwerth a wireddwyd.",
  "p.value.could_not_record_point": "Methu cofnodi'r gwerth.",
  "p.value.case_says":
    "Mesur a addawyd yn y siarter neu mewn adolygiad porth yw targed, gyda'i werth wrth gymeradwyo a'r gwerth a addawyd, fel rhifau cyfan yn uned y mesur. Mae'r dyddiad y caiff ei gymeradwyo yn dechrau'r cloc amser i werth ac ni ellir ei newid, ac ni ellir newid na thynnu targed yma.",
  "p.value.to_benefits": "Mae'r gwerth a wireddwyd ar y dudalen buddion.",
  "p.value.f_metric": "Mesur",
  "p.value.f_baseline": "Gwerth wrth gymeradwyo",
  "p.value.f_target": "Gwerth a addawyd",
  "p.value.f_unit": "Uned (dewisol)",
  "p.value.f_source": "Addawyd yn",
  "p.value.record_target": "Cofnodi'r targed",
  "p.value.confirm_target":
    "Cofnodi'r targed {metric}? Ni ellir ei newid na'i dynnu yma.",
  "p.value.target_recorded": "Targed {metric} wedi'i gofnodi.",
  "p.value.problem_metric": "Enwch y mesur.",
  "p.value.problem_target_values":
    "Rhaid i'r gwerth wrth gymeradwyo a'r gwerth a addawyd fod yn rhifau cyfan.",
  "p.value.problem_source": "Dewiswch ble yr addawyd y targed.",
  "p.value.refused_target": "Gwrthodwyd y targed.",
  "p.value.could_not_record_target": "Methu cofnodi'r targed.",
  "p.scoring.rank_by": "Trefnu yn ôl",
  "p.scoring.model_smart": "Sgôr Smart (o dystiolaeth)",
  "p.scoring.model_wsjf": "WSJF (y gwaith byrraf wedi'i bwysoli yn gyntaf)",
  "p.scoring.model_rice": "RICE (cyrhaeddiad, effaith, hyder, ymdrech)",
  "p.scoring.models_say":
    "Daw'r Sgôr Smart o'r dystiolaeth sydd gan y gwasanaeth; caiff WSJF a RICE eu sgorio o amcangyfrifon person, a osodir ar gyfer pob cynllun o dan ei fotwm Amcangyfrifon. Mae cynllun heb bob mewnbwn sydd ei angen ar fodel heb sgôr ac yn olaf, byth yn sgôr o sero. Mae'r band yn perthyn i'r Sgôr Smart.",
  "p.scoring.of_plans_one":
    "{length} o {scored_of} cynllun, wedi'u trefnu yn ôl {model}",
  "p.scoring.of_plans_two":
    "{length} o {scored_of} gynllun, wedi'u trefnu yn ôl {model}",
  "p.scoring.of_plans_few":
    "{length} o {scored_of} chynllun, wedi'u trefnu yn ôl {model}",
  "p.scoring.of_plans_many":
    "{length} o {scored_of} chynllun, wedi'u trefnu yn ôl {model}",
  "p.scoring.of_plans_other":
    "{length} o {scored_of} cynllun, wedi'u trefnu yn ôl {model}",
  "p.scoring.ranked_by": "Cynlluniau wedi'u trefnu yn ôl {model}",
  "p.scoring.waiting_for": "Yn aros am",
  "p.scoring.open": "Amcangyfrifon",
  "p.scoring.open_named": "Agor amcangyfrifon {name}",
  "p.scoring.heading": "Amcangyfrifon ar gyfer {name}",
  "p.scoring.form": "Amcangyfrifon {name}",
  "p.scoring.says":
    "Caiff WSJF a RICE eu sgorio o'r amcangyfrifon hyn. Ni roddir sgôr os oes unrhyw fewnbwn ar goll, ac ni chaiff ei dyfalu; nid yw sero a nodwyd yn fewnbwn coll. Mae cadw yn disodli pob amcangyfrif: mae blwch gwag yn ei glirio.",
  "p.scoring.last_set": "Gosodwyd ddiwethaf {when}.",
  "p.scoring.none_set": "Nid oes amcangyfrifon wedi'u gosod.",
  "p.scoring.wsjf_inputs":
    "Mewnbynnau WSJF, pob un yn rhif cyfan o {min} i {max}",
  "p.scoring.rice_inputs": "Mewnbynnau RICE",
  "p.scoring.input_business_value": "Gwerth busnes",
  "p.scoring.input_time_criticality": "Pa mor dyngedfennol yw amser",
  "p.scoring.input_risk_reduction": "Lleihau risg neu alluogi cyfle",
  "p.scoring.input_job_size": "Maint y gwaith",
  "p.scoring.input_reach": "Cyrhaeddiad (pobl neu ddigwyddiadau mewn cyfnod)",
  "p.scoring.input_impact": "Effaith",
  "p.scoring.input_confidence": "Hyder (y cant)",
  "p.scoring.input_effort": "Ymdrech (misoedd person)",
  "p.scoring.input_other": "mewnbwn arall",
  "p.scoring.component_cost_of_delay": "Cost oedi",
  "p.scoring.impact_minimal": "lleiaf",
  "p.scoring.impact_low": "isel",
  "p.scoring.impact_medium": "canolig",
  "p.scoring.impact_high": "uchel",
  "p.scoring.impact_massive": "enfawr",
  "p.scoring.impact_value": "{value} (effaith {word})",
  "p.scoring.not_estimated": "heb ei amcangyfrif",
  "p.scoring.save": "Cadw'r amcangyfrifon",
  "p.scoring.close": "Cau'r amcangyfrifon",
  "p.scoring.unchanged":
    "Mae'r amcangyfrifon fel y'u cadwyd, felly ni anfonwyd dim.",
  "p.scoring.saved": "Cadwyd amcangyfrifon {name}.",
  "p.scoring.could_not_read": "Methu darllen yr amcangyfrifon.",
  "p.scoring.could_not_save": "Methu cadw'r amcangyfrifon.",
  "p.scoring.refused_gone":
    "Nid yw'r cynllun hwnnw'n bodoli mwyach, neu ni allwch ei ddarllen.",
  "p.scoring.refused_inputs":
    "Gwrthodwyd yr amcangyfrifon: mae mewnbwn y tu allan i'w ystod.",
  "p.scoring.problem_wsjf":
    "Rhaid i {input} fod yn rhif cyfan o {min} i {max}.",
  "p.scoring.problem_reach":
    "Rhaid i {input} fod yn rhif cyfan, heb fod yn llai na sero.",
  "p.scoring.problem_impact":
    "Rhaid i {input} fod yn un o 0.25, 0.5, 1, 2 neu 3.",
  "p.scoring.problem_confidence":
    "Rhaid i {input} fod yn rhif cyfan o 0 i 100.",
  "p.scoring.problem_effort": "Rhaid i {input} fod yn fwy na sero.",
  "p.scoring.problem_number": "Rhaid i {input} fod yn rhif.",
  "p.scoring.formula_wsjf":
    "WSJF yw (gwerth busnes + pa mor dyngedfennol yw amser + lleihau risg neu alluogi cyfle) ÷ maint y gwaith.",
  "p.scoring.formula_rice": "RICE yw cyrhaeddiad × effaith × hyder ÷ ymdrech.",
  "p.scoring.score_is": "Sgôr: {score}",
  "p.scoring.no_score": "Dim sgôr: mae'n aros am y mewnbynnau hyn.",
  "p.scoring.needs_delay_part": "mae'n rhan o gost oedi",
  "p.scoring.needs_divisor":
    "dyma'r rhannydd: hebddo nid oes gwerth fesul uned o waith",
  "p.scoring.needs_reach":
    "mae'n dweud faint o bobl y mae'r gwaith yn eu cyffwrdd mewn cyfnod",
  "p.scoring.needs_impact":
    "mae'n dweud faint mae'r gwaith yn bwysig i bob un a gyrhaeddir",
  "p.scoring.needs_confidence":
    "mae'n disgowntio'r amcangyfrifon yn ôl pa mor sicr ydynt",
  "p.scoring.needs_other": "mae'r sgôr ei angen",
  "p.scoring.means_business_value":
    "gwerth cymharol i'r defnyddiwr neu'r busnes, 1 i 20",
  "p.scoring.means_time_criticality":
    "pa mor gyflym y mae'r gwerth yn pylu os yw'n hwyr, 1 i 20",
  "p.scoring.means_risk_reduction":
    "y risg y mae'n ei dileu neu'r cyfle y mae'n ei agor, 1 i 20",
  "p.scoring.means_cost_of_delay": "swm y tri uchod: beth mae oedi'n ei gostio",
  "p.scoring.means_job_size": "maint cymharol y gwaith, 1 i 20; y rhannydd",
  "p.scoring.means_reach": "pobl neu ddigwyddiadau a gyrhaeddir mewn cyfnod",
  "p.scoring.means_impact":
    "0.25 lleiaf, 0.5 isel, 1 canolig, 2 uchel, 3 enfawr",
  "p.scoring.means_confidence": "pa mor sicr yw'r amcangyfrifon",
  "p.scoring.means_effort": "misoedd person o waith; y rhannydd",
  "p.scoring.means_other": "cydran nad yw'r dudalen hon yn ei hadnabod",
  "p.frontier.heading": "Dewis portffolio",
  "p.frontier.says":
    "Mae'r generadur yn sgorio pob cynllun y gallwch ei ddarllen yn ôl ei Sgôr Smart ac yn ei brisio yn ôl ei linellau cyllideb, yna'n cymryd cynlluniau yn ôl sgôr fesul uned o gost nes bod y terfyn wedi'i ddefnyddio. Cymerir y cynlluniau y mae'n rhaid eu cynnwys yn gyntaf, beth bynnag eu cost. Gadewir allan gynllun heb Sgôr Smart; nid yw cynllun heb linellau cyllideb yn costio dim. Nid y dewis gorau posibl yw hwn bob amser, felly caiff terfyn nad yw'n prynu mwy o werth nag un rhatach ei farcio, nid ei guddio.",
  "p.frontier.must_include":
    "Cynlluniau y mae'n rhaid i bob dewis eu cynnwys (hyd at {max})",
  "p.frontier.plans_loading": "Yn darllen y cynlluniau…",
  "p.frontier.plans_none": "Nid oes cynlluniau y gallwch eu darllen.",
  "p.frontier.frontier_heading": "Ffin effeithlon",
  "p.frontier.frontier_says":
    "Rhedir y generadur unwaith ar bob terfyn, ac ni chedwir dim. Taenwch {min} i {max} terfyn yn wastad o ddim i gost pob cynllun y gellir ei brisio (gwag am {fallback}), neu enwch hyd at {list} terfyn eich hun, pob un yn swm heb fod yn llai na sero.",
  "p.frontier.f_currency": "Arian cyfred y costau (tair llythyren)",
  "p.frontier.f_how": "Pa derfynau cyllideb",
  "p.frontier.how_steps": "Wedi'u taenu'n wastad",
  "p.frontier.how_caps": "Terfynau a enwaf",
  "p.frontier.f_steps": "Faint o derfynau (gwag am {fallback})",
  "p.frontier.f_caps": "Terfynau cyllideb, un i bob llinell (hyd at {list})",
  "p.frontier.run": "Llunio'r ffin",
  "p.frontier.value_is": "Gwerth yw swm Sgorau Smart y cynlluniau a ddewiswyd.",
  "p.frontier.table": "Y ffin, pwynt wrth bwynt",
  "p.frontier.col_cap": "Terfyn cyllideb",
  "p.frontier.col_cost": "Cost y dewis",
  "p.frontier.col_value": "Gwerth",
  "p.frontier.col_included": "Cynlluniau a ddewiswyd",
  "p.frontier.col_more": "Yn prynu mwy o werth",
  "p.frontier.more_yes": "Ydy",
  "p.frontier.more_no": "Nac ydy: mae terfyn rhatach yn cyrraedd cymaint",
  "p.frontier.show_choice": "Dangos y dewis",
  "p.frontier.show_choice_named": "Dangos y dewis ar {cap}",
  "p.frontier.save_point": "Cadw fel drafft",
  "p.frontier.save_point_named": "Cadw'r dewis ar {cap} fel drafft",
  "p.frontier.point_name": "Ffin ar {cap}",
  "p.frontier.axis_cost": "Cost y cynlluniau a ddewiswyd",
  "p.frontier.axis_value": "Gwerth (cyfanswm y Sgôr Smart)",
  "p.frontier.chart_points_one": "{n} terfyn cyllideb.",
  "p.frontier.chart_points_two": "{n} derfyn cyllideb.",
  "p.frontier.chart_points_few": "{n} therfyn cyllideb.",
  "p.frontier.chart_points_many": "{n} therfyn cyllideb.",
  "p.frontier.chart_points_other": "{n} terfyn cyllideb.",
  "p.frontier.at_least": "o leiaf {cost}",
  "p.frontier.cost_incomplete":
    "Nid yw'r gost yn cynnwys llinellau cyllideb mewn arian heblaw {currency}, sef rhai: {plans}.",
  "p.frontier.chart_best": "Mae'r gwerth mwyaf, {value}, yn costio {cost}.",
  "p.frontier.chart_dominated_one":
    "Nid yw {n} terfyn yn prynu mwy o werth nag un rhatach.",
  "p.frontier.chart_dominated_two":
    "Nid yw {n} derfyn yn prynu mwy o werth nag un rhatach.",
  "p.frontier.chart_dominated_few":
    "Nid yw {n} therfyn yn prynu mwy o werth nag un rhatach.",
  "p.frontier.chart_dominated_many":
    "Nid yw {n} therfyn yn prynu mwy o werth nag un rhatach.",
  "p.frontier.chart_dominated_other":
    "Nid yw {n} terfyn yn prynu mwy o werth nag un rhatach.",
  "p.frontier.legend_efficient": "yn prynu mwy o werth",
  "p.frontier.legend_dominated":
    "nid yw'n prynu mwy o werth na therfyn rhatach",
  "p.frontier.no_points": "Nid oes pwyntiau ar y ffin.",
  "p.frontier.generate_heading": "Cynhyrchu drafft",
  "p.frontier.generate_says":
    "Caiff ei gadw fel senario drafft, i'w werthuso, ei gymharu a'i ymrwymo fel unrhyw un arall. Mae angen enw, hyd at {bytes} beit. Gydag arian cyfred caiff pob cynllun ei brisio ynddo; mae angen arian cyfred gyda therfyn.",
  "p.frontier.g_name": "Enw'r drafft",
  "p.frontier.g_cap": "Terfyn cyllideb (dewisol)",
  "p.frontier.g_currency": "Arian cyfred (ei angen gyda therfyn)",
  "p.frontier.generate": "Cynhyrchu'r drafft",
  "p.frontier.draft_saved": "Cadwyd y drafft {name}; mae yn y rhestr uchod.",
  "p.frontier.choice_at": "Beth mae terfyn o {cap} yn ei ddewis",
  "p.frontier.choice_of": "Beth ddewisodd {name}",
  "p.frontier.chosen_count_one": "Dewiswyd {n} cynllun o {of}.",
  "p.frontier.chosen_count_two": "Dewiswyd {n} gynllun o {of}.",
  "p.frontier.chosen_count_few": "Dewiswyd {n} chynllun o {of}.",
  "p.frontier.chosen_count_many": "Dewiswyd {n} chynllun o {of}.",
  "p.frontier.chosen_count_other": "Dewiswyd {n} cynllun o {of}.",
  "p.frontier.col_plan": "Cynllun yn y dewis",
  "p.frontier.col_chosen": "Wedi'i ddewis neu beidio",
  "p.frontier.col_score": "Ei Sgôr Smart",
  "p.frontier.col_plan_cost": "Ei gost",
  "p.frontier.col_why": "Pam y'i gadawyd allan",
  "p.frontier.chosen": "wedi'i ddewis",
  "p.frontier.left_out": "wedi'i adael allan",
  "p.frontier.no_score": "dim Sgôr Smart",
  "p.frontier.plan_unknown":
    "Cynllun na allwch ei ddarllen, neu nad yw'n bodoli mwyach",
  "p.frontier.reason_no_score":
    "nid oes ganddo Sgôr Smart, nad yw'n sgôr o sero",
  "p.frontier.reason_foreign_currency":
    "mae ei linellau cyllideb i gyd mewn arian cyfred arall, felly ni ellir ei brisio",
  "p.frontier.reason_over_cap": "defnyddiwyd y terfyn cyn ei gyrraedd",
  "p.frontier.reason_must_include_conflict":
    "rhaid ei gynnwys, ond nid yw'n gynllun y gallwch ei ddarllen",
  "p.frontier.reason_other":
    "wedi'i adael allan am reswm nad yw'r dudalen hon yn ei wybod",
  "p.frontier.problem_currency": "Rhowch yr arian cyfred fel tair llythyren.",
  "p.frontier.problem_steps":
    "Rhaid i nifer y terfynau fod yn rhif cyfan o {min} i {max}.",
  "p.frontier.problem_caps_none": "Enwch o leiaf un terfyn.",
  "p.frontier.problem_caps_many": "Enwch {list} terfyn ar y mwyaf.",
  "p.frontier.problem_caps_amount":
    "Rhaid i bob terfyn fod yn swm heb fod yn llai na sero.",
  "p.frontier.problem_must_include":
    "Dewiswch {list} cynllun ar y mwyaf i'w cynnwys.",
  "p.frontier.problem_name": "Rhowch enw i'r drafft.",
  "p.frontier.problem_name_long": "Mae'r enw yn hirach na {bytes} beit.",
  "p.frontier.problem_cap_currency": "Mae angen arian cyfred gyda therfyn.",
  "p.frontier.problem_cap_amount":
    "Rhaid i'r terfyn fod yn swm heb fod yn llai na sero.",
  "p.frontier.refused_frontier": "Gwrthodwyd y ffin.",
  "p.frontier.refused_generate": "Gwrthodwyd y drafft.",
  "p.frontier.could_not_read": "Methu llunio'r ffin.",
  "p.frontier.could_not_generate": "Methu cynhyrchu'r drafft.",
  "p.frontier.rollback": "Dadwneud yr ymrwymiad",
  "p.frontier.rollback_named": "Dadwneud ymrwymiad {name}",
  "p.frontier.rollback_says":
    "Gellir troi senario wedi'i ymrwymo yn ôl yn ddrafft, ar ôl cwestiwn; nid yw'n newid dim ond y senario.",
  "p.frontier.confirm_rollback":
    "Troi {name} yn ôl yn ddrafft? Ni fydd yn bortffolio wedi'i ymrwymo mwyach; mae'r ymrwymiad yn aros yn y trywydd archwilio.",
  "p.frontier.rolled_back": "Mae {name} yn ddrafft eto.",
  "p.frontier.refused_rollback_status":
    "Nid yw {name} wedi'i ymrwymo mwyach, felly nid oes dim i'w ddadwneud. Mae'r rhestr wedi'i darllen eto.",
  "p.frontier.refused_rollback_gone":
    "Nid yw {name} yn bodoli mwyach, neu ni allwch ei ddarllen. Mae'r rhestr wedi'i darllen eto.",
  "p.frontier.could_not_roll_back": "Methu dadwneud ymrwymiad y senario.",
  "p.frontier.status_draft": "drafft",
  "p.frontier.status_committed": "wedi'i ymrwymo",
  "p.frontier.violations_one": "{n} cyfyngiad wedi'i dorri",
  "p.frontier.violations_two": "{n} gyfyngiad wedi'u torri",
  "p.frontier.violations_few": "{n} chyfyngiad wedi'u torri",
  "p.frontier.violations_many": "{n} chyfyngiad wedi'u torri",
  "p.frontier.violations_other": "{n} cyfyngiad wedi'u torri",
  "p.frontier.compare_note":
    "B llai A, un arian cyfred ar y tro; ni chaiff arian cyfred byth eu hadio at ei gilydd.",
  "p.intake.edit": "Golygu",
  "p.intake.edit_named": "Golygu'r drafft {title}",
  "p.intake.edit_heading": "Golygu {title}",
  "p.intake.edit_heading_loading": "Yn darllen y drafft…",
  "p.intake.edit_form": "Meysydd y drafft",
  "p.intake.edit_says":
    "Dim ond drafft y gellir ei olygu, a dyna hefyd lle caiff cynnig ei dagio fel cais allanol. Mae angen teitl; mae teitl a chrynodeb yn {bytes} beit yr un ar y mwyaf; mae angen arian cyfred gyda swm; mae cyfaddawd a enwir rhwng {min} a {max} nod. Mae cadw yn disodli pob maes.",
  "p.intake.save": "Cadw'r drafft",
  "p.intake.saved": "Cadwyd {title}.",
  "p.intake.unchanged": "Nid oes dim wedi newid, felly ni anfonwyd dim.",
  "p.intake.could_not_read_draft": "Methu darllen y drafft.",
  "p.intake.problem_not_draft": "Dim ond drafft y gellir ei olygu.",
  "p.intake.problem_title_long": "Mae'r teitl yn hirach na {bytes} beit.",
  "p.intake.problem_summary_long": "Mae'r crynodeb yn hirach na {bytes} beit.",
  "p.intake.refused_not_draft":
    "Gwrthodwyd y golygiad: nid yw'r cynnig yn ddrafft mwyach. Mae'r rhestr wedi'i darllen eto.",
  "p.intake.refused_edit":
    "Gwrthodwyd y golygiad: mae maes y tu allan i'r hyn y mae'r gwasanaeth yn ei dderbyn.",
  "p.intake.forecast_heading": "Faint fydd yn cael eu cymeradwyo",
  "p.intake.forecast_says":
    "Wedi'i lunio drwy efelychiad o faint o gynigion a gymeradwywyd ym mhob cyfnod a fu; nid yw cynigion sy'n cyrraedd yn ei fwydo. Mae angen o leiaf {needed} cyfnod o hanes ar ragolwg.",
  "p.intake.f_periods": "Cyfnodau o'n blaenau (1 i {max}; gwag am {fallback})",
  "p.intake.f_period_days":
    "Dyddiau mewn cyfnod (1 i {max}; gwag am {fallback})",
  "p.intake.f_history": "Cyfnodau o hanes (1 i {max}; gwag am {fallback})",
  "p.intake.forecast_run": "Rhagweld",
  "p.intake.problem_periods":
    "Rhaid i'r cyfnodau o'n blaenau fod yn rhif cyfan o 1 i {periods}.",
  "p.intake.problem_period_days":
    "Rhaid i gyfnod fod yn rhif cyfan o ddyddiau o 1 i {days}.",
  "p.intake.problem_history":
    "Rhaid i'r hanes fod yn rhif cyfan o gyfnodau o 1 i {history}.",
  "p.intake.refused_forecast": "Gwrthodwyd y rhagolwg.",
  "p.intake.could_not_forecast": "Methu llunio'r rhagolwg.",
  "p.intake.window": "Hanes o {from} i {to}, mewn cyfnodau o {days} diwrnod.",
  "p.intake.at_least_label_one":
    "Yn y {n} cyfnod nesaf ({days} diwrnod), o leiaf",
  "p.intake.at_least_label_two":
    "Yn y {n} gyfnod nesaf ({days} diwrnod), o leiaf",
  "p.intake.at_least_label_few":
    "Yn y {n} chyfnod nesaf ({days} diwrnod), o leiaf",
  "p.intake.at_least_label_many":
    "Yn y {n} chyfnod nesaf ({days} diwrnod), o leiaf",
  "p.intake.at_least_label_other":
    "Yn y {n} cyfnod nesaf ({days} diwrnod), o leiaf",
  "p.intake.at_least_means": "gyda hyder o 85%: y ffigur i gynllunio arno",
  "p.intake.median_label": "Fel arfer",
  "p.intake.median_means":
    "mae hanner y treialon yn cymeradwyo mwy, hanner yn llai: taflu ceiniog, nid ymrwymiad",
  "p.intake.at_most_label": "Ar y mwyaf",
  "p.intake.at_most_means":
    "y pen gobeithiol: nid yw 85% o'r treialon yn cymeradwyo mwy",
  "p.intake.proposals_n_one": "{n} cynnig",
  "p.intake.proposals_n_two": "{n} gynnig",
  "p.intake.proposals_n_few": "{n} chynnig",
  "p.intake.proposals_n_many": "{n} chynnig",
  "p.intake.proposals_n_other": "{n} cynnig",
  "p.intake.absent_history":
    "Dim rhagolwg: mae angen o leiaf {needed} cyfnod o hanes, ac mae {n}.",
  "p.intake.absent_other": "Nid oedd modd llunio rhagolwg o'r hanes hwn.",
  "p.intake.approvals_history":
    "Wedi'u cymeradwyo fesul cyfnod, yr hynaf yn gyntaf: {list}",
  "p.intake.arrivals_history":
    "Cynigion yn cyrraedd fesul cyfnod, yr hynaf yn gyntaf (wedi'u dangos wrth ei ochr; nid ydynt yn bwydo'r rhagolwg): {list}",
  "p.planner.heading": "Amser wedi'i gynllunio",
  "p.planner.says":
    "Neilltuwch amser ar ddiwrnod i un o'ch tasgau agored. Eich un chi yn unig yw slot, ac nid yw byth yn newid dyddiad dyledus y dasg; mae'n gorffen ar ôl iddo ddechrau ac yn para 12 awr ar y mwyaf. Caiff slotiau orgyffwrdd: dangosir gorgyffwrdd fel gwrthdaro, ac nid yw slot sy'n gorffen wrth i'r nesaf ddechrau yn un. Mae'r amseroedd yn eich cylchfa amser chi, {tz}.",
  "p.planner.day_nav": "Dewis y diwrnod",
  "p.planner.previous_day": "Diwrnod blaenorol",
  "p.planner.back_to_today": "Yn ôl i heddiw",
  "p.planner.next_day": "Diwrnod nesaf",
  "p.planner.f_day": "Diwrnod",
  "p.planner.show_day": "Dangos y diwrnod",
  "p.planner.problem_day": "Rhowch y diwrnod fel dyddiad.",
  "p.planner.day_heading": "Wedi'i gynllunio ar {day}",
  "p.planner.day_hours":
    "Mae gan y diwrnod hwn {hours} awr, gan fod y clociau'n newid.",
  "p.planner.nothing_planned": "Does dim wedi'i gynllunio ar y diwrnod hwn.",
  "p.planner.clashes_one": "Yn gwrthdaro ag {n} slot arall",
  "p.planner.clashes_other": "Yn gwrthdaro ag {n} slot arall",
  "p.planner.remove": "Tynnu",
  "p.planner.remove_named": "Tynnu'r slot ar gyfer {title}, {time}",
  "p.planner.confirm_remove":
    "Tynnu'r slot ar gyfer {title}, {time}? Nid yw'r dasg ei hun yn newid.",
  "p.planner.removed": "Wedi tynnu'r slot ar gyfer {title}, {time}.",
  "p.planner.omitted_one":
    "Nid yw {n} slot ar dasg na allwch ei darllen mwyach yn cael ei ddangos.",
  "p.planner.omitted_other":
    "Nid yw {n} slot ar dasgau na allwch eu darllen mwyach yn cael eu dangos.",
  "p.planner.due_heading": "Yn ddyledus ar y diwrnod hwn",
  "p.planner.nothing_due":
    "Nid oes dim a neilltuwyd i chi yn ddyledus ar y diwrnod hwn.",
  "p.planner.loading": "Yn darllen y diwrnod…",
  "p.planner.form": "Cynllunio amser ar gyfer tasg",
  "p.planner.form_says":
    "Mae'r slot ar {day}, yn eich cylchfa amser. Caiff un sy'n mynd heibio hanner nos ei gynllunio fel dau.",
  "p.planner.f_task": "Tasg",
  "p.planner.choose_task": "Dewiswch un o'ch tasgau agored",
  "p.planner.loading_tasks": "Yn darllen eich tasgau…",
  "p.planner.task_option": "{title}, yn {plan}",
  "p.planner.no_tasks":
    "Nid oes dim wedi'i neilltuo i chi, felly nid oes tasg i gynllunio amser ar ei chyfer.",
  "p.planner.f_start": "Yn dechrau",
  "p.planner.f_end": "Yn gorffen",
  "p.planner.plan_time": "Cynllunio'r amser hwn",
  "p.planner.planned": "Wedi cynllunio {title}, {time}.",
  "p.planner.problem_task": "Dewiswch dasg.",
  "p.planner.problem_start": "Rhowch yr amser y mae'n dechrau.",
  "p.planner.problem_end": "Rhowch yr amser y mae'n gorffen.",
  "p.planner.problem_start_skipped":
    "Mae'r clociau'n neidio dros yr amser dechrau ar y diwrnod hwn; dewiswch un arall.",
  "p.planner.problem_end_skipped":
    "Mae'r clociau'n neidio dros yr amser gorffen ar y diwrnod hwn; dewiswch un arall.",
  "p.planner.problem_order": "Rhaid i slot orffen ar ôl iddo ddechrau.",
  "p.planner.problem_too_long": "Mae slot yn para 12 awr ar y mwyaf.",
  "p.planner.refused_zone":
    "Ni dderbyniwyd cylchfa amser eich porwr, felly ni ellir dangos y diwrnod.",
  "p.planner.refused_slot":
    "Ni dderbyniwyd y slot: rhaid iddo orffen ar ôl iddo ddechrau a phara 12 awr ar y mwyaf, a gall person ddal {max} slot ar y mwyaf.",
  "p.planner.refused_task":
    "Mae'r dasg honno wedi mynd, neu mewn cynllun na allwch ei ddarllen.",
  "p.planner.refused_gone":
    "Mae'r slot hwnnw wedi mynd yn barod. Mae'r diwrnod wedi'i ddarllen eto.",
  "p.planner.could_not_load": "Methu darllen y diwrnod.",
  "p.planner.could_not_plan": "Methu cynllunio'r amser.",
  "p.planner.could_not_remove": "Methu tynnu'r slot.",
  "p.feed.heading": "Ffrwd calendr",
  "p.feed.says":
    "Cyfeiriad preifat y gall ap calendr danysgrifio iddo: y tasgau agored a neilltuwyd i chi sydd â dyddiad dyledus, cerrig milltir a sbrintiau eu cynlluniau, a'r amser rydych wedi'i gynllunio. Mae ail gyfeiriad yn ffrwd o'ch hysbysiadau ar gyfer darllenydd ffrydiau. Gall unrhyw un sydd â chyfeiriad ddarllen yr hyn y mae'n ei ddangos, felly cadwch ef i chi'ch hun.",
  "p.feed.rules":
    "Dangosir cyfeiriad unwaith, yma, ac nid yw'r dudalen hon yn ei gadw; mae'n para 365 diwrnod. Mae gwneud un newydd yn atal unrhyw un cynharach ar unwaith.",
  "p.feed.issue": "Gwneud cyfeiriad ffrwd",
  "p.feed.confirm_issue":
    "Gwneud cyfeiriad ffrwd newydd? Mae unrhyw gyfeiriad a wnaethoch o'r blaen yn peidio â gweithio ar unwaith.",
  "p.feed.issued":
    "Mae eich cyfeiriadau newydd isod. Copïwch nhw nawr: ni chânt eu dangos eto.",
  "p.feed.calendar_address": "Cyfeiriad calendr (iCalendar)",
  "p.feed.atom_address": "Cyfeiriad ffrwd hysbysiadau (Atom)",
  "p.feed.revoke": "Atal pob cyfeiriad ffrwd",
  "p.feed.confirm_revoke":
    "Atal pob cyfeiriad ffrwd rydych wedi'i wneud? Mae ap calendr sy'n defnyddio un yn peidio â diweddaru ar unwaith.",
  "p.feed.revoked":
    "Mae pob cyfeiriad ffrwd a wnaethoch wedi peidio â gweithio.",
  "p.feed.no_address":
    "Nid oedd yn yr ateb gyfeiriad y gall y dudalen hon ei ddangos, felly ni ddangosir un. Mae unrhyw gyfeiriad cynharach wedi'i atal; gwnewch un arall os oes angen.",
  "p.feed.refused_forbidden": "Ni chewch reoli cyfeiriad ffrwd.",
  "p.feed.could_not_issue": "Methu gwneud cyfeiriad ffrwd.",
  "p.feed.could_not_revoke": "Methu atal y cyfeiriadau ffrwd.",
  "p.watching.heading": "Yr hyn rydych yn ei ddilyn",
  "p.watching.says":
    "Cewch wybod pan fydd rhywbeth rydych yn ei ddilyn yn newid. Rydych yn dilyn tasg pan fyddwch yn ei chreu, yn rhoi sylw arni neu'n ei chael, oni bai eich bod wedi diffodd hynny yn eich dewisiadau hysbysu. Ni ddywedir wrth neb arall pwy sy'n dilyn. Enwir cynllun; dangosir unrhyw beth arall yn ôl ei fath a dechrau ei gyfeirnod.",
  "p.watching.count_one": "Rydych yn dilyn {n} peth.",
  "p.watching.count_two": "Rydych yn dilyn {n} beth.",
  "p.watching.count_few": "Rydych yn dilyn {n} pheth.",
  "p.watching.count_many": "Rydych yn dilyn {n} pheth.",
  "p.watching.count_other": "Rydych yn dilyn {n} peth.",
  "p.watching.capped": "Dim ond y {max} mwyaf newydd a ddangosir.",
  "p.watching.none": "Nid ydych yn dilyn dim ar hyn o bryd.",
  "p.watching.named_plan": "Cynllun {name}",
  "p.watching.unnamed": "{kind}, cyfeirnod {ref}",
  "p.watching.kind_plan": "Cynllun",
  "p.watching.kind_task": "Tasg",
  "p.watching.kind_risk": "Risg",
  "p.watching.kind_proposal": "Cynnig",
  "p.watching.kind_idea": "Syniad",
  "p.watching.kind_canvas_item": "Eitem cynfas",
  "p.watching.kind_budget_line": "Llinell gyllideb",
  "p.watching.kind_scenario": "Senario",
  "p.watching.kind_document_version": "Fersiwn dogfen",
  "p.watching.kind_other": "Rhywbeth arall",
  "p.watching.stop": "Peidio â dilyn",
  "p.watching.stop_named": "Peidio â dilyn {what}",
  "p.watching.confirm_stop":
    "Peidio â dilyn {what}? Ni chewch wybod mwyach pan fydd yn newid.",
  "p.watching.stopped": "Nid ydych yn dilyn {what} mwyach.",
  "p.watching.refused": "Ni dderbyniwyd peidio â dilyn hynny.",
  "p.watching.loading": "Yn darllen yr hyn rydych yn ei ddilyn…",
  "p.watching.could_not_load": "Methu darllen yr hyn rydych yn ei ddilyn.",
  "p.watching.could_not_stop": "Methu peidio â'i ddilyn.",
  "p.workprofile.heading": "Gwaith dros amser",
  "p.workprofile.says":
    "Y gwaith sydd gan dasgau ym mhob cynllun y gallwch ei ddarllen, wedi'i wasgaru dros ddiwrnodau gwaith pob tasg yn ôl ei chyfuchlin, mewn munudau cyfan. Caiff gwaith na ellir ei osod (tasg heb ei hamserlennu eto, neu un heb ddiwrnod gwaith) ei gyfrif ar wahân, a byth ei ollwng.",
  "p.workprofile.rules":
    "Mae wythnosau'n rhedeg o ddydd Llun i ddydd Sul. Gadewch y dyddiadau'n wag i gwmpasu'r holl waith a osodwyd. Mae ffenestr yn rhychwantu deng mlynedd a {max} cyfnod ar y mwyaf.",
  "p.workprofile.form": "Dangos y gwaith dros amser",
  "p.workprofile.f_period": "Cyfnodau",
  "p.workprofile.period_week": "Wythnosau",
  "p.workprofile.period_day": "Diwrnodau",
  "p.workprofile.period_month": "Misoedd",
  "p.workprofile.f_from": "O (yn wag ar gyfer y diwrnod cyntaf a osodwyd)",
  "p.workprofile.f_to": "I (yn wag ar gyfer y diwrnod olaf a osodwyd)",
  "p.workprofile.show": "Dangos y gwaith",
  "p.workprofile.problem_from": "Rhowch y diwrnod cyntaf fel dyddiad.",
  "p.workprofile.problem_to": "Rhowch y diwrnod olaf fel dyddiad.",
  "p.workprofile.problem_order":
    "Ni chaiff y diwrnod cyntaf fod ar ôl yr olaf.",
  "p.workprofile.problem_too_long":
    "Mae ffenestr yn rhychwantu deng mlynedd ar y mwyaf.",
  "p.workprofile.problem_periods":
    "Mae gan y ffenestr honno fwy na {max} cyfnod; dewiswch gyfnodau hirach neu ffenestr fyrrach.",
  "p.workprofile.refused":
    "Ni dderbyniwyd y ffenestr honno: heb waith wedi'i osod eto, rhowch y ddau ddyddiad, a chadwch o fewn y cyfnodau a nodwyd uchod.",
  "p.workprofile.none":
    "Nid oes gan unrhyw gynllun y gallwch ei ddarllen dasg sy'n cario gwaith.",
  "p.workprofile.summary":
    "{range}: {work} o waith, {unplaced} ohono heb ei osod.",
  "p.workprofile.plans_table": "Gwaith fesul cynllun",
  "p.workprofile.periods_table": "Gwaith fesul cyfnod",
  "p.workprofile.col_plan": "Cynllun",
  "p.workprofile.col_work": "Gwaith",
  "p.workprofile.col_unplaced": "Heb ei osod",
  "p.workprofile.col_period": "Cyfnod",
  "p.workprofile.plan_unnamed": "Cynllun heb enw",
  "p.workprofile.could_not_load": "Methu darllen y gwaith dros amser.",
  "p.timeentry.heading": "Cofnodi amser",
  "p.timeentry.says":
    "Cofnodir amser yn eich enw chi, mewn munudau cyfan, o 1 munud hyd at {max} ar un dyddiad, mewn cynllun ac, os mynnwch, un o'i dasgau. Nid yw wythnos a gymeradwywyd yn derbyn mwy o amser. Ni ellir newid na thynnu cofnod ar ôl ei gofnodi.",
  "p.timeentry.open": "Cofnodi peth amser",
  "p.timeentry.form": "Cofnodi amser mewn cynllun",
  "p.timeentry.f_plan": "Cynllun",
  "p.timeentry.choose_plan": "Dewiswch gynllun",
  "p.timeentry.loading": "Yn darllen y cynlluniau…",
  "p.timeentry.f_task": "Tasg (dewisol)",
  "p.timeentry.no_task": "Dim tasg: y cynllun ei hun",
  "p.timeentry.task_unnamed": "Tasg nad yw yn y cynllun hwn mwyach",
  "p.timeentry.f_date": "Dyddiad",
  "p.timeentry.f_duration": "Amser a dreuliwyd",
  "p.timeentry.f_hours": "Oriau",
  "p.timeentry.f_minutes": "Munudau",
  "p.timeentry.typed": "Dyna {time}.",
  "p.timeentry.f_category": "Categori",
  "p.timeentry.category_unclassified": "Heb ei ddosbarthu",
  "p.timeentry.category_capex": "Gwariant cyfalaf (capex)",
  "p.timeentry.category_opex": "Gwariant gweithredu (opex)",
  "p.timeentry.f_billable": "Y gellir ei filio",
  "p.timeentry.f_note": "Nodyn (dewisol)",
  "p.timeentry.record": "Cofnodi'r amser hwn",
  "p.timeentry.confirm":
    "Cofnodi {time} ar {day} yn {plan}? Ni ellir newid na thynnu cofnod ar ôl ei gofnodi.",
  "p.timeentry.recorded": "Wedi cofnodi {time} ar {day} yn {plan}.",
  "p.timeentry.problem_plan": "Dewiswch gynllun.",
  "p.timeentry.problem_date": "Rhowch y dyddiad y treuliwyd yr amser.",
  "p.timeentry.problem_locked":
    "Mae'r wythnos honno wedi'i chymeradwyo a'i chloi, felly nid yw'n derbyn mwy o amser.",
  "p.timeentry.problem_duration":
    "Rhowch yr amser a dreuliwyd fel oriau cyfan (0 i 24) a munudau (0 i 59), o 1 munud hyd at {max} munud i gyd.",
  "p.timeentry.refused_locked":
    "Mae'r wythnos honno wedi'i chymeradwyo a'i chloi, felly nid yw'n derbyn mwy o amser. Ni chofnodwyd dim.",
  "p.timeentry.refused_invalid":
    "Ni dderbyniwyd y cofnod: nid yw ei amser, neu ei dasg, yn un y mae'r cynllun yn ei dderbyn. Ni chofnodwyd dim.",
  "p.timeentry.refused_plan":
    "Mae'r cynllun hwnnw wedi mynd, neu ni allwch ei ddarllen.",
  "p.timeentry.refused_forbidden": "Ni chewch gofnodi amser yn y cynllun hwn.",
  "p.timeentry.could_not_load_plans": "Methu darllen y cynlluniau.",
  "p.timeentry.could_not_load_plan":
    "Methu darllen tasgau ac amser y cynllun hwnnw.",
  "p.timeentry.could_not_record": "Methu cofnodi'r amser.",
  "p.timeentry.yours_heading": "Eich amser yn {plan}",
  "p.timeentry.yours_none": "Nid ydych wedi cofnodi amser yn y cynllun hwn.",
  "p.timeentry.yours_table":
    "Eich cofnodion amser yn {plan}, y mwyaf newydd yn gyntaf",
  "p.timeentry.col_date": "Dyddiad",
  "p.timeentry.col_time": "Amser",
  "p.timeentry.col_task": "Tasg",
  "p.timeentry.col_category": "Categori",
  "p.timeentry.col_billable": "Y gellir ei filio",
  "p.timeentry.col_note": "Nodyn",
  "p.timeentry.billable_yes": "Y gellir ei filio",
  "p.timeentry.billable_no": "Ni ellir ei filio",
  "p.timereport.heading": "Adroddiad amser",
  "p.timereport.says":
    "Amser a gofnodwyd yn y cynlluniau y gallwch eu darllen, wedi'i grwpio fel y dewiswch, gyda'r hyn y gellir ei filio a'r hyn na ellir bob amser ar wahân. Gadewch y dyddiadau'n wag ar gyfer y 90 diwrnod diwethaf hyd heddiw. Cyfeirnod person: neu worker: yw person; gadewch ef yn wag ar gyfer pawb.",
  "p.timereport.form": "Gofyn am adroddiad amser",
  "p.timereport.f_group_by": "Grwpio yn ôl",
  "p.timereport.by_plan": "Cynllun",
  "p.timereport.by_person": "Unigolyn",
  "p.timereport.by_category": "Categori",
  "p.timereport.by_billable": "Y gellir ei filio neu beidio",
  "p.timereport.by_month": "Mis",
  "p.timereport.f_from": "O",
  "p.timereport.f_to": "I",
  "p.timereport.f_plan": "Cynllun",
  "p.timereport.every_plan": "Pob cynllun y gallwch ei ddarllen",
  "p.timereport.loading_plans": "Yn darllen y cynlluniau…",
  "p.timereport.f_person": "Person (cyfeirnod)",
  "p.timereport.show": "Dangos yr adroddiad amser",
  "p.timereport.problem_from": "Rhowch y diwrnod cyntaf fel dyddiad.",
  "p.timereport.problem_to": "Rhowch y diwrnod olaf fel dyddiad.",
  "p.timereport.problem_order": "Ni chaiff y diwrnod cyntaf fod ar ôl yr olaf.",
  "p.timereport.problem_person":
    "Person yw person: neu worker: a dynodydd, fel person:6f1c2a3b-0000-4000-8000-000000000009.",
  "p.timereport.refused":
    "Ni dderbyniwyd yr adroddiad amser ar gyfer y dewisiadau hynny.",
  "p.timereport.window": "Amser a gofnodwyd {range}.",
  "p.timereport.no_entries":
    "Ni chofnodwyd amser yn y cynlluniau hyn yn y cyfnod hwnnw.",
  "p.timereport.table": "Amser fesul grŵp",
  "p.timereport.col_entries": "Cofnodion",
  "p.timereport.col_billable": "Y gellir ei filio",
  "p.timereport.col_not_billable": "Ni ellir ei filio",
  "p.timereport.col_total": "Cyfanswm",
  "p.timereport.total":
    "Y cyfan: {billable} y gellir ei filio, {not_billable} na ellir, {total} gyda'i gilydd.",
  "p.timereport.omitted_one":
    "Gadawyd allan {n} cofnod mewn cynllun na allwch ei ddarllen.",
  "p.timereport.omitted_two":
    "Gadawyd allan {n} gofnod mewn cynlluniau na allwch eu darllen.",
  "p.timereport.omitted_few":
    "Gadawyd allan {n} chofnod mewn cynlluniau na allwch eu darllen.",
  "p.timereport.omitted_many":
    "Gadawyd allan {n} chofnod mewn cynlluniau na allwch eu darllen.",
  "p.timereport.omitted_other":
    "Gadawyd allan {n} cofnod mewn cynlluniau na allwch eu darllen.",
  "p.timereport.truncated":
    "Dim ond y {max} cofnod cyntaf a ddarllenwyd, felly mae'r adroddiad yn anghyflawn.",
  "p.timereport.csv": "Llwytho'r adroddiad amser hwn i lawr fel CSV",
  "p.timereport.billable": "Y gellir ei filio",
  "p.timereport.not_billable": "Ni ellir ei filio",
  "p.timereport.plan_unnamed": "Cynllun heb ei enwi yma ({ref})",
  "p.timereport.could_not_load": "Methu darllen yr adroddiad amser.",
  "p.timereport.could_not_load_plans":
    "Methu darllen y cynlluniau i ddewis ohonynt.",
  "p.hammock.heading": "Hamogau: tasgau crynodeb sy'n rhychwantu eraill",
  "p.hammock.says":
    "Crynodeb yw hamog y daw ei ddyddiadau o'r tasgau yn y cynllun hwn y mae'n eu cysylltu, o'r dechrau cynharaf i'r gorffen olaf. Nid yw yn rhwydwaith y dibyniaethau, felly nid yw byth yn newid arnofio unrhyw dasg na'r gorffen. Daw tasg yn hamog dim ond pan nad oes ganddi hyd, gwaith, cyfyngiad na dibyniaeth, a chaiff ei dechrau arfaethedig ei glirio; mae ei gwneud yn dasg eto yn dileu pob cyswllt sydd ganddi. Mae hamog yn cysylltu â thasg neu hamog arall yn y cynllun hwn, nid ag ef ei hun, nid ddwywaith ac nid mewn dolen.",
  "p.hammock.none": "Nid oes gan y cynllun hwn hamogau.",
  "p.hammock.spans": "Yn rhychwantu {range}.",
  "p.hammock.no_links": "Dim dyddiadau eto: nid yw'n cysylltu ag unrhyw dasg.",
  "p.hammock.members_unscheduled":
    "Dim dyddiadau eto: nid oes gan yr un o'r tasgau y mae'n eu cysylltu ddyddiadau.",
  "p.hammock.untitled": "Tasg heb deitl",
  "p.hammock.member_hammock": "{title} (hamog)",
  "p.hammock.unmake_named": "Gwneud {title} yn dasg eto",
  "p.hammock.unlink": "Dileu'r cyswllt",
  "p.hammock.unlink_named": "Dileu'r cyswllt o {hammock} i {title}",
  "p.hammock.make_form": "Gwneud tasg yn hamog",
  "p.hammock.f_task": "Tasg",
  "p.hammock.choose_task": "Dewiswch dasg",
  "p.hammock.make": "Ei gwneud yn hamog",
  "p.hammock.link_form": "Cysylltu hamog â thasg",
  "p.hammock.f_hammock": "Hamog",
  "p.hammock.choose_hammock": "Dewiswch hamog",
  "p.hammock.f_member": "Tasg y mae'n ei rhychwantu",
  "p.hammock.choose_member": "Dewiswch dasg i'w rhychwantu",
  "p.hammock.link": "Ychwanegu'r cyswllt",
  "p.hammock.confirm_make":
    "Gwneud {title} yn hamog? Caiff ei dechrau arfaethedig ei glirio, ac yna daw ei ddyddiadau o'r tasgau y mae'n eu cysylltu.",
  "p.hammock.confirm_unmake_one":
    "Gwneud {title} yn dasg eto? Bydd ei {n} cyswllt yn mynd.",
  "p.hammock.confirm_unmake_two":
    "Gwneud {title} yn dasg eto? Bydd ei {n} gyswllt yn mynd.",
  "p.hammock.confirm_unmake_few":
    "Gwneud {title} yn dasg eto? Bydd ei {n} chyswllt yn mynd.",
  "p.hammock.confirm_unmake_many":
    "Gwneud {title} yn dasg eto? Bydd ei {n} chyswllt yn mynd.",
  "p.hammock.confirm_unmake_other":
    "Gwneud {title} yn dasg eto? Bydd ei {n} cyswllt yn mynd.",
  "p.hammock.confirm_unlink":
    "Dileu'r cyswllt o {hammock} i {title}? Nid yw'r dasg ei hun yn newid.",
  "p.hammock.made": "Mae {title} bellach yn hamog.",
  "p.hammock.unmade": "Mae {title} yn dasg eto.",
  "p.hammock.linked": "Mae {hammock} bellach yn rhychwantu {title}.",
  "p.hammock.unlinked": "Nid yw {hammock} yn rhychwantu {title} mwyach.",
  "p.hammock.problem_choose_task": "Dewiswch dasg i'w gwneud yn hamog.",
  "p.hammock.problem_carries_work":
    "Mae gan y dasg hon hyd, gwaith neu gyfyngiad: cliriwch nhw ar yr amserlen yn gyntaf.",
  "p.hammock.problem_has_dependencies":
    "Mae gan y dasg hon ddibyniaethau: dilëwch nhw yn gyntaf, gan nad yw hamog yn cymryd yr un.",
  "p.hammock.problem_choose_hammock": "Dewiswch hamog.",
  "p.hammock.problem_choose_member": "Dewiswch dasg i'r hamog ei rhychwantu.",
  "p.hammock.problem_self": "Ni all hamog ei rychwantu ei hun.",
  "p.hammock.problem_linked":
    "Mae'r hamog hwn eisoes yn rhychwantu'r dasg honno.",
  "p.hammock.problem_loop":
    "Mae'r hamog hwnnw eisoes yn rhychwantu hwn, felly byddai'r cyswllt yn gwneud dolen.",
  "p.hammock.refused_make":
    "Ni fyddai'r gwasanaeth yn gwneud y dasg hon yn hamog: mae ganddi hyd, gwaith, cyfyngiad neu ddibyniaeth o hyd.",
  "p.hammock.refused_link":
    "Ni fyddai'r gwasanaeth yn ychwanegu'r cyswllt: efallai fod y dasg wedi mynd o'r cynllun hwn, eisoes wedi'i rhychwantu, neu'n rhan o ddolen.",
  "p.hammock.refused_gone":
    "Mae'r dasg neu'r hamog wedi mynd, neu ni allwch ei ddarllen mwyach.",
  "p.hammock.refused_link_gone": "Mae'r cyswllt hwnnw eisoes wedi mynd.",
  "p.hammock.could_not_load": "Methu darllen yr hamogau.",
  "p.hammock.could_not_save": "Methu newid yr hamog.",
  "p.crossplan.heading": "Tasgau cynlluniau cysylltiedig",
  "p.crossplan.says":
    "Dyma dasgau cynlluniau eraill y gallwch eu darllen y mae tasgau'r cynllun hwn wedi'u cysylltu â nhw, wedi'u hamserlennu â chalendr eu cynllun eu hunain. Mae bar toredig yn dasg oddi ar y llwybr critigol; mae bar solet a diemwnt yn nodi un arno.",
  "p.crossplan.network_finish":
    "Gyda'r cynlluniau cysylltiedig, mae'r rhwydwaith yn gorffen {date}.",
  "p.crossplan.truncated":
    "Nid yw pob cynllun cysylltiedig yn cael ei ddangos: cyrhaeddodd y rhwydwaith ei derfyn o gynlluniau neu dasgau.",
  "p.crossplan.links_heading": "Cysylltiadau sy'n croesi i gynllun arall",
  "p.crossplan.lag": "oedi o {days} diwrnod gwaith",
  "p.crossplan.timeline": "Tasgau {plan} ar linell amser",
  "p.crossplan.table": "Dyddiadau tasgau'r cynlluniau cysylltiedig",
  "p.crossplan.col_task": "Tasg",
  "p.crossplan.col_plan": "Cynllun",
  "p.crossplan.col_start": "Dechrau cynharaf",
  "p.crossplan.col_finish": "Gorffen cynharaf",
  "p.crossplan.col_critical": "Ar y llwybr critigol",
  "p.crossplan.yes": "Ydy",
  "p.crossplan.no": "Nac ydy",
  "p.crossplan.untitled": "Tasg heb deitl",
  "p.crossplan.kind_fs": "gorffen i ddechrau",
  "p.crossplan.kind_ss": "dechrau i ddechrau",
  "p.crossplan.kind_ff": "gorffen i orffen",
  "p.crossplan.kind_sf": "dechrau i orffen",
  "p.crossplan.task_heading": "Dibyniaethau, yn y cynllun hwn neu un arall",
  "p.crossplan.task_says":
    "Mae dibyniaeth yn cysylltu'r dasg hon ag un mewn cynllun arall y gallwch ei ddarllen. Gorffen i ddechrau yw ei math oni ddewisir fel arall; mae ei hoedi'n ddiwrnodau gwaith cyfan o minws {max} i {max}, ac oedi negatif yn flaen. Ni wneir dibyniaeth ddwywaith yr un ffordd, nac mewn dolen ar draws cynlluniau, nac â hamog. Caiff un na allwch ddarllen ei phen arall ei chyfrif, byth ei henwi, a'i gadael allan o'r amserlen.",
  "p.crossplan.no_links": "Nid oes gan y dasg hon ddibyniaethau eto.",
  "p.crossplan.this_before": "Daw'r dasg hon cyn {other}",
  "p.crossplan.this_after": "Daw'r dasg hon ar ôl {other}",
  "p.crossplan.end_own": "{title}, yn y cynllun hwn",
  "p.crossplan.end_external": "{title}, yn {plan}",
  "p.crossplan.end_unnamed": "tasg heb ei henwi yma ({ref})",
  "p.crossplan.remove": "Dileu",
  "p.crossplan.remove_named": "Dileu'r ddibyniaeth ar {other}",
  "p.crossplan.restricted_one":
    "Mae {n} ddibyniaeth arall yn cysylltu â thasg na allwch ei darllen.",
  "p.crossplan.restricted_two":
    "Mae {n} ddibyniaeth arall yn cysylltu â thasgau na allwch eu darllen.",
  "p.crossplan.restricted_other":
    "Mae {n} dibyniaeth arall yn cysylltu â thasgau na allwch eu darllen.",
  "p.crossplan.see_network": "Gweld yr amserlen ar draws cynlluniau",
  "p.crossplan.form": "Ychwanegu dibyniaeth ar dasg mewn cynllun arall",
  "p.crossplan.f_order": "Trefn",
  "p.crossplan.order_before": "Daw'r dasg hon gyntaf",
  "p.crossplan.order_after": "Daw'r dasg arall gyntaf",
  "p.crossplan.f_plan": "Cynllun arall",
  "p.crossplan.choose_plan": "Dewiswch gynllun",
  "p.crossplan.f_task": "Tasg yn y cynllun hwnnw",
  "p.crossplan.choose_task": "Dewiswch dasg",
  "p.crossplan.f_kind": "Math o ddibyniaeth",
  "p.crossplan.f_lag": "Oedi mewn diwrnodau gwaith (0 os yw'n wag)",
  "p.crossplan.add": "Ychwanegu'r ddibyniaeth",
  "p.crossplan.added": "Ychwanegwyd dibyniaeth ar {title}.",
  "p.crossplan.removed": "Dilëwyd y ddibyniaeth.",
  "p.crossplan.confirm_remove_before":
    "Dileu'r ddibyniaeth: daw {task} cyn {other}? Nid yw'r un dasg yn newid.",
  "p.crossplan.confirm_remove_after":
    "Dileu'r ddibyniaeth: daw {task} ar ôl {other}? Nid yw'r un dasg yn newid.",
  "p.crossplan.problem_plan": "Dewiswch y cynllun arall.",
  "p.crossplan.problem_task": "Dewiswch dasg yn y cynllun hwnnw.",
  "p.crossplan.problem_lag":
    "Mae oedi'n nifer cyfan o ddiwrnodau gwaith o minws {max} i {max}.",
  "p.crossplan.problem_self": "Ni all tasg ddibynnu arni ei hun.",
  "p.crossplan.problem_exists": "Mae'r ddibyniaeth hon yno eisoes.",
  "p.crossplan.refused_unreadable":
    "Mae un o'r ddwy dasg wedi mynd, neu ni allwch ei darllen.",
  "p.crossplan.refused_exists": "Mae'r ddibyniaeth hon yno eisoes.",
  "p.crossplan.refused_add":
    "Ni fyddai'r gwasanaeth yn ychwanegu'r ddibyniaeth: efallai ei bod yno eisoes, yn gwneud dolen, neu'n cysylltu â hamog.",
  "p.crossplan.refused_gone":
    "Mae'r ddibyniaeth honno eisoes wedi mynd, neu ni allwch ddarllen y ddwy dasg mwyach.",
  "p.crossplan.could_not_load": "Methu darllen dibyniaethau'r dasg hon.",
  "p.crossplan.could_not_load_plans":
    "Methu darllen y cynlluniau i ddewis ohonynt.",
  "p.crossplan.could_not_load_tasks": "Methu darllen tasgau'r cynllun hwnnw.",
  "p.crossplan.could_not_save": "Methu newid y ddibyniaeth.",
  "p.taskrollup.heading": "Is-dasgau wedi'u crynhoi",
  "p.taskrollup.says":
    "Wedi'i gyfrifo bob tro o is-dasgau'r dasg hon, byth wedi'i gadw: y dyddiad dyledus olaf yn eu plith, eu pwyntiau wedi'u hadio, cynnydd wedi'i bwysoli gan y rhai a amcangyfrifwyd yn unig, a'r amser a gofnodwyd ar eu traws.",
  "p.taskrollup.subtasks": "Is-dasgau",
  "p.taskrollup.done_of_one": "{done} o {n} wedi'u gwneud",
  "p.taskrollup.done_of_other": "{done} o {n} wedi'u gwneud",
  "p.taskrollup.due": "Dyddiad dyledus olaf",
  "p.taskrollup.points": "Pwyntiau wedi'u hadio",
  "p.taskrollup.progress": "Cynnydd",
  "p.taskrollup.spent": "Amser a gofnodwyd",
  "p.taskrollup.no_children": "Nid oes gan y dasg hon is-dasgau.",
  "p.taskrollup.no_dated_children":
    "Nid oes gan yr un o'i his-dasgau ddyddiad dyledus.",
  "p.taskrollup.no_estimates": "Nid oes amcangyfrif gan yr un o'i his-dasgau.",
  "p.taskrollup.absent": "Anhysbys.",
  "p.taskrollup.unestimated_one":
    "Nid oes amcangyfrif gan {n} is-dasg, felly caiff ei gadael allan o'r cynnydd (nid ei chyfrif yn sero):",
  "p.taskrollup.unestimated_other":
    "Nid oes amcangyfrif gan {n} is-dasg, felly cânt eu gadael allan o'r cynnydd (nid eu cyfrif yn sero):",
  "p.taskrollup.unnamed": "Is-dasg heb ei henwi yma ({ref})",
  "p.taskrollup.refused_gone":
    "Mae'r dasg hon wedi mynd, neu ni allwch ei darllen mwyach.",
  "p.taskrollup.could_not_load": "Methu darllen yr is-dasgau wedi'u crynhoi.",
  "p.readings.heading": "Rhagor am y cynllun hwn",
  "p.readings.says":
    "Caiff pob un o'r rhain ei ddarllen dim ond pan fyddwch yn gofyn.",
  "p.readings.read": "Darllen",
  "p.readings.could_not_read": "Methu darllen hyn.",
  "p.readings.not_measured": "heb ei fesur",
  "p.readings.days": "{n} diwrnod",
  "p.readings.rollup_heading": "Llif ar draws y cynlluniau y mae'n eu cynnwys",
  "p.readings.rollup_says":
    "Tasgau'r cynllun hwn a phob cynllun oddi tano, wedi'u cyfrif gyda'i gilydd, nid ar gyfartaledd; hyd at {max} lefel i lawr pan adewir yn wag.",
  "p.readings.f_depth": "Lefelau i lawr",
  "p.readings.rollup_plans_one": "{n} cynllun.",
  "p.readings.rollup_plans_two": "{n} gynllun.",
  "p.readings.rollup_plans_few": "{n} chynllun.",
  "p.readings.rollup_plans_many": "{n} chynllun.",
  "p.readings.rollup_plans_other": "{n} cynllun.",
  "p.readings.rollup_tasks_one":
    "{n} dasg: {finished} wedi gorffen, {wip} ar y gweill, {not_started} heb ddechrau.",
  "p.readings.rollup_tasks_two":
    "{n} dasg: {finished} wedi gorffen, {wip} ar y gweill, {not_started} heb ddechrau.",
  "p.readings.rollup_tasks_many":
    "{n} thasg: {finished} wedi gorffen, {wip} ar y gweill, {not_started} heb ddechrau.",
  "p.readings.rollup_tasks_other":
    "{n} tasg: {finished} wedi gorffen, {wip} ar y gweill, {not_started} heb ddechrau.",
  "p.readings.rollup_times":
    "Gorffennodd y rhan fwyaf o'r gwaith (85 o bob 100) o fewn {cycle} i ddechrau ac o fewn {lead} i gael ei ofyn amdano; amser yn gweithio yn hytrach nag yn aros: {efficiency}.",
  "p.readings.rollup_truncated":
    "Ni chafodd pob cynllun oddi tano ei gyfrif: cyrhaeddodd y daith ei therfyn.",
  "p.readings.rollup_revisits_one":
    "Cyrhaeddir {n} cynllun ddwywaith a'i gyfrif unwaith.",
  "p.readings.rollup_revisits_two":
    "Cyrhaeddir {n} gynllun ddwywaith a'u cyfrif unwaith.",
  "p.readings.rollup_revisits_few":
    "Cyrhaeddir {n} chynllun ddwywaith a'u cyfrif unwaith.",
  "p.readings.rollup_revisits_many":
    "Cyrhaeddir {n} chynllun ddwywaith a'u cyfrif unwaith.",
  "p.readings.rollup_revisits_other":
    "Cyrhaeddir {n} cynllun ddwywaith a'u cyfrif unwaith.",
  "p.readings.rollup_table": "Llif fesul cynllun",
  "p.readings.col_plan": "Cynllun",
  "p.readings.col_depth": "Lefel",
  "p.readings.col_tasks": "Tasgau",
  "p.readings.col_finished": "Wedi gorffen",
  "p.readings.col_wip": "Ar y gweill",
  "p.readings.col_efficiency": "Amser yn gweithio yn hytrach nag yn aros",
  "p.readings.effort_heading": "Amser a gofnodwyd",
  "p.readings.effort_says":
    "Yr amser a gofnododd pobl yn erbyn y cynllun hwn, fel y'i nodwyd ganddynt; nid oes dim yn ei wirio.",
  "p.readings.read_effort": "Darllen yr amser a gofnodwyd",
  "p.readings.effort_none": "Ni chofnodwyd amser yn erbyn y cynllun hwn.",
  "p.readings.effort_total":
    "{total} wedi'i gofnodi, a {billable} ohono y gellir ei filio.",
  "p.readings.effort_split":
    "Gwariant cyfalaf {capex}, gwariant gweithredol {opex}, heb ei ddosbarthu {unclassified}.",
  "p.readings.effort_by_person": "Amser fesul person",
  "p.readings.effort_by_task": "Amser fesul tasg",
  "p.readings.col_person": "Unigolyn",
  "p.readings.col_time": "Amser",
  "p.readings.col_billable": "Y gellir ei filio",
  "p.readings.col_task": "Tasg",
  "p.readings.task_unnamed": "Tasg heb ei henwi yma ({ref})",
  "p.readings.forecast_heading": "Rhagolwg cyflawni",
  "p.readings.forecast_says":
    "Deng mil o rediadau wedi'u tynnu o faint a orffennodd y cynllun hwn ym mhob cyfnod a fu: pa mor hir y gall y gwaith agored ei gymryd, a faint y gellir ei wneud mewn nifer o gyfnodau. Blwch gwag yw'r rhagosodiad; mae angen o leiaf chwe chyfnod o hanes.",
  "p.readings.f_items": "Eitemau i'w gorffen (y rhai agored os yw'n wag)",
  "p.readings.f_periods": "Cyfnodau o'n blaen ({n} os yw'n wag)",
  "p.readings.f_period_days": "Diwrnodau mewn cyfnod ({n} os yw'n wag)",
  "p.readings.f_history": "Cyfnodau o hanes ({n} os yw'n wag)",
  "p.readings.read_forecast": "Darllen y rhagolwg",
  "p.readings.forecast_history_one":
    "Wedi'i dynnu o {n} cyfnod o {days} diwrnod.",
  "p.readings.forecast_history_two":
    "Wedi'i dynnu o {n} gyfnod o {days} diwrnod.",
  "p.readings.forecast_history_few":
    "Wedi'i dynnu o {n} chyfnod o {days} diwrnod.",
  "p.readings.forecast_history_many":
    "Wedi'i dynnu o {n} chyfnod o {days} diwrnod.",
  "p.readings.forecast_history_other":
    "Wedi'i dynnu o {n} cyfnod o {days} diwrnod.",
  "p.readings.forecast_batch_one":
    "{n} eitem: mae hanner y rhediadau'n gorffen o fewn {p50} diwrnod, 85 o bob 100 o fewn {p85} diwrnod a 95 o bob 100 o fewn {p95} diwrnod.",
  "p.readings.forecast_batch_other":
    "{n} eitem: mae hanner y rhediadau'n gorffen o fewn {p50} diwrnod, 85 o bob 100 o fewn {p85} diwrnod a 95 o bob 100 o fewn {p95} diwrnod.",
  "p.readings.forecast_no_batch":
    "Ni ellir rhagweld pa mor hir y gall y gwaith ei gymryd: mae rhy ychydig o hanes, neu ni orffennwyd dim ynddo.",
  "p.readings.forecast_horizon":
    "Yn y {days} diwrnod nesaf, gellid gwneud tua {median} eitem: o leiaf {least} mewn 85 rhediad o 100, ac ar y mwyaf {most}.",
  "p.readings.forecast_no_horizon":
    "Ni ellir rhagweld faint y gellir ei wneud: mae rhy ychydig o hanes, neu ni orffennwyd dim ynddo.",
  "p.readings.performance_heading": "Amserlen, cost a rhanddeiliaid",
  "p.readings.performance_says":
    "Perfformiad yr amserlen yw'r gwaith a wnaed yn erbyn y gwaith a gynlluniwyd hyd yma, a pherfformiad cost y gwaith a wnaed yn erbyn ei gost; mae dros 100% yn well na'r cynllun. Mae sgôr y rhanddeiliaid yn rhedeg o minws 100 i 100.",
  "p.readings.read_performance": "Darllen y perfformiad",
  "p.readings.schedule": "Perfformiad yr amserlen",
  "p.readings.cost": "Perfformiad cost",
  "p.readings.stakeholders": "Sgôr y rhanddeiliaid",
  "p.readings.nps_one":
    "{score}, o {n} ateb ({promoters} yn hyrwyddo, {detractors} yn tynnu'n ôl)",
  "p.readings.nps_other":
    "{score}, o {n} ateb ({promoters} yn hyrwyddo, {detractors} yn tynnu'n ôl)",
  "p.readings.nps_none": "Dim atebion eto.",
  "p.readings.earned_value_link": "Gweld y gwerth a enillwyd yn llawn",
  "p.readings.absent_no_baseline":
    "Heb ei fesur: nid oes gan y cynllun waelodlin cyllideb.",
  "p.readings.absent_no_weighted_tasks":
    "Heb ei fesur: nid oes pwysau gan unrhyw dasg.",
  "p.readings.absent_not_yet_defined":
    "Heb ei fesur eto: ni chynlluniwyd na gwariwyd dim hyd yma.",
  "p.readings.absent_several_currencies":
    "Nid un ffigur: mae gan y cynllun gyllidebau mewn sawl arian; gweler y gwerth a enillwyd.",
  "p.readings.absent_other": "Heb ei fesur.",
  "p.readings.workflow_heading": "Llif gwaith tasgau",
  "p.readings.read_workflow": "Darllen llif gwaith y tasgau",
  "p.readings.workflow_plan":
    "Mae gan y cynllun hwn ei lif gwaith tasgau ei hun.",
  "p.readings.workflow_built_in":
    "Mae'r cynllun hwn yn defnyddio'r llif gwaith tasgau adeiledig.",
  "p.readings.workflow_constrained":
    "Dim ond y symudiadau a restrir a ganiateir.",
  "p.readings.workflow_free":
    "Gall tasg symud o unrhyw gyflwr i unrhyw un arall.",
  "p.readings.cat_todo": "heb ddechrau",
  "p.readings.cat_active": "ar y gweill",
  "p.readings.cat_waiting": "yn aros",
  "p.readings.cat_done": "wedi gorffen",
  "p.readings.cat_other": "math arall",
  "p.readings.initial": "lle mae tasg yn dechrau",
  "p.readings.terminal": "lle mae tasg yn gorffen",
  "p.readings.wip_limit": "{n} ar y mwyaf ar unwaith",
  "p.readings.anyone": "unrhyw un",
  "p.readings.roles": "rolau: {roles}",
  "p.readings.problem_depth": "Mae lefelau i lawr yn rhif cyfan o 1 i {max}.",
  "p.readings.problem_depth_zero":
    "Mae lefelau i lawr yn rhif cyfan o 0 i {max}.",
  "p.readings.problem_items":
    "Mae eitemau i'w gorffen yn rhif cyfan o 1 o leiaf.",
  "p.readings.problem_periods":
    "Mae cyfnodau o'n blaen yn rhif cyfan o 1 i 520.",
  "p.readings.problem_period_days":
    "Mae diwrnodau mewn cyfnod yn rhif cyfan o 1 i 90.",
  "p.readings.problem_history": "Mae cyfnodau o hanes yn rhif cyfan o 6 i 260.",
  "p.readings.problem_window":
    "Mae'r ffenestr yn nifer cyfan o ddiwrnodau o 1 i 3650.",
  "p.readings.refused_query":
    "Ni fyddai'r gwasanaeth yn derbyn y cwestiwn hwnnw.",
  "p.readings.refused_module": "Mae'r rhan hon o'r cynllun wedi'i diffodd.",
  "p.readings.refused_gone":
    "Mae'r cynllun hwn wedi mynd, neu ni allwch ei ddarllen mwyach.",
  "p.readings.flow_feature": "Nodweddion newydd",
  "p.readings.flow_defect": "Diffygion",
  "p.readings.flow_risk": "Gwaith risg",
  "p.readings.flow_debt": "Dyled dechnegol",
  "p.readings.flow_unclassified": "Heb ei ddosbarthu",
  "p.readings.flow_other": "Math arall",
  "p.flowmix.heading": "Cymysgedd y gwaith a orffennwyd",
  "p.flowmix.says":
    "Sut mae'r gwaith a orffennwyd mewn ffenestr yn rhannu'n nodweddion newydd, diffygion, gwaith risg a dyled dechnegol, yn erbyn y cymysgedd y mae'r cynllun yn ei fwriadu lle y'i datganwyd. {n} diwrnod yw'r ffenestr os gadewir yn wag.",
  "p.flowmix.f_window": "Diwrnodau i edrych yn ôl ({n} os yw'n wag)",
  "p.flowmix.f_rollup": "Cynnwys y cynlluniau y mae'n eu cynnwys",
  "p.flowmix.f_depth": "Lefelau i lawr ({max} os yw'n wag)",
  "p.flowmix.read": "Darllen y cymysgedd",
  "p.flowmix.window_one": "Gwaith a orffennwyd yn y {n} diwrnod diwethaf.",
  "p.flowmix.window_two": "Gwaith a orffennwyd yn y {n} ddiwrnod diwethaf.",
  "p.flowmix.window_other": "Gwaith a orffennwyd yn y {n} diwrnod diwethaf.",
  "p.flowmix.plans_one": "{n} cynllun wedi'i gyfrif.",
  "p.flowmix.plans_two": "{n} gynllun wedi'u cyfrif.",
  "p.flowmix.plans_few": "{n} chynllun wedi'u cyfrif.",
  "p.flowmix.plans_many": "{n} chynllun wedi'u cyfrif.",
  "p.flowmix.plans_other": "{n} cynllun wedi'u cyfrif.",
  "p.flowmix.truncated":
    "Ni chafodd pob cynllun oddi tano ei gyfrif: cyrhaeddodd y daith ei therfyn.",
  "p.flowmix.none": "Ni orffennwyd gwaith yn y ffenestr honno.",
  "p.flowmix.no_intent":
    "Nid yw'r cynllun yn datgan cymysgedd bwriadedig, felly nid oes dim i'w gymharu ag ef.",
  "p.flowmix.table": "Gwaith a orffennwyd fesul math",
  "p.flowmix.col_kind": "Math o waith",
  "p.flowmix.col_count": "Wedi gorffen",
  "p.flowmix.col_share": "Cyfran",
  "p.flowmix.col_intended": "Cyfran fwriadedig",
  "p.flowmix.col_gap": "Bwlch",
  "p.ccpm.heading": "Amcangyfrifon ymosodol a diogel",
  "p.ccpm.says":
    "Ar gyfer y gadwyn gritigol mae angen amcangyfrif ymosodol (tua siawns gyfartal) ac un diogel ar bob tasg, mewn diwrnodau gwaith cyfan o 1 i {max}, a'r ymosodol heb fod yn uwch na'r diogel. Ffigur a ddangosir yw'r un a gofnodwyd, fel arall un yr ystod risg, fel arall un y mae rheol y gosodiad yn ei ddeillio, ac mae pob un yn dweud pa un. Nid amcangyfrifir carreg filltir na thasg heb hyd. Mae clirio'r ddau yn dileu'r hyn a gofnodwyd.",
  "p.ccpm.rule_explicit_only":
    "Rheol: dim ond yr amcangyfrifon a roddir a ddefnyddir; ni ddeillir dim.",
  "p.ccpm.rule_half_of_safe":
    "Rheol: hyd y dasg yw amcangyfrif diogel coll, a hanner y diogel yw un ymosodol coll.",
  "p.ccpm.rule_other": "Rheol: un nad yw'r dudalen hon yn ei hadnabod.",
  "p.ccpm.rule_unusable":
    "Methwyd darllen gosodiad rheol y gosodiad, felly dim ond yr amcangyfrifon a roddir a ddefnyddir.",
  "p.ccpm.attention_one": "Mae angen ei hamcangyfrifon ar {n} dasg.",
  "p.ccpm.attention_two": "Mae angen eu hamcangyfrifon ar {n} dasg.",
  "p.ccpm.attention_many": "Mae angen eu hamcangyfrifon ar {n} thasg.",
  "p.ccpm.attention_other": "Mae angen eu hamcangyfrifon ar {n} tasg.",
  "p.ccpm.more": "Dangosir y {shown} cyntaf o {total} tasg.",
  "p.ccpm.no_tasks": "Nid oes gan y cynllun hwn dasgau i'w hamcangyfrif.",
  "p.ccpm.table": "Amcangyfrifon fesul tasg",
  "p.ccpm.col_task": "Tasg",
  "p.ccpm.col_likely": "Hyd mewn diwrnodau gwaith",
  "p.ccpm.col_aggressive": "Ymosodol",
  "p.ccpm.col_safe": "Diogel",
  "p.ccpm.col_state": "Safle",
  "p.ccpm.figure": "{days} diwrnod, {source}",
  "p.ccpm.none": "dim",
  "p.ccpm.source_recorded": "wedi'i gofnodi",
  "p.ccpm.source_risk_range": "o'r ystod risg",
  "p.ccpm.source_rule": "gan y rheol",
  "p.ccpm.state_complete": "Y ddau wedi'u rhoi",
  "p.ccpm.state_derived": "Wedi'i ddeillio'n rhannol",
  "p.ccpm.state_missing": "Amcangyfrif ar goll",
  "p.ccpm.state_inconsistent": "Ymosodol yn uwch na diogel",
  "p.ccpm.state_milestone": "Carreg filltir, heb ei hamcangyfrif",
  "p.ccpm.state_no_duration": "Dim hyd, heb ei hamcangyfrif",
  "p.ccpm.state_other": "Safle arall",
  "p.ccpm.form": "Cofnodi amcangyfrifon tasg",
  "p.ccpm.f_task": "Tasg",
  "p.ccpm.choose_task": "Dewiswch dasg",
  "p.ccpm.f_aggressive": "Ymosodol, mewn diwrnodau gwaith",
  "p.ccpm.f_safe": "Diogel, mewn diwrnodau gwaith",
  "p.ccpm.save": "Cadw'r amcangyfrifon",
  "p.ccpm.unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.ccpm.saved": "Cadwyd yr amcangyfrifon ar gyfer {title}.",
  "p.ccpm.cleared": "Cliriwyd yr amcangyfrifon a gofnodwyd ar gyfer {title}.",
  "p.ccpm.confirm_clear":
    "Clirio'r amcangyfrifon a gofnodwyd ar gyfer {title}? Efallai y dangosir ffigur o'r ystod risg neu'r rheol o hyd.",
  "p.ccpm.problem_task": "Dewiswch dasg.",
  "p.ccpm.problem_aggressive":
    "Mae'r amcangyfrif ymosodol yn nifer cyfan o ddiwrnodau gwaith o 1 i {max}.",
  "p.ccpm.problem_safe":
    "Mae'r amcangyfrif diogel yn nifer cyfan o ddiwrnodau gwaith o 1 i {max}.",
  "p.ccpm.problem_order":
    "Ni all yr amcangyfrif ymosodol fod yn uwch na'r un diogel.",
  "p.ccpm.refused_invalid":
    "Ni fyddai'r gwasanaeth yn derbyn yr amcangyfrifon hyn: efallai fod y dasg wedi colli ei hyd neu wedi dod yn garreg filltir.",
  "p.ccpm.refused_gone":
    "Mae'r dasg hon wedi mynd, neu ni allwch ei darllen mwyach.",
  "p.ccpm.could_not_load": "Methu darllen yr amcangyfrifon.",
  "p.ccpm.could_not_save": "Methu cadw'r amcangyfrifon.",
  "p.frozen.heading": "Y cynllun byffer wedi'i rewi",
  "p.frozen.none": "Nid oes cynllun byffer wedi'i rewi eto.",
  "p.frozen.freeze_link": "Rhewi un ar reoli byfferau",
  "p.frozen.taken": "Wedi'i rewi ar {date}; {rule}",
  "p.frozen.table": "Byfferau fel y'u rhewyd",
  "p.frozen.col_buffer": "Byffer",
  "p.frozen.col_days": "Diwrnodau gwaith",
  "p.frozen.col_chain": "Cadwyn",
  "p.frozen.col_finish": "Gorffen arfaethedig",
  "p.frozen.project": "Byffer y prosiect",
  "p.frozen.feeding": "Byffer bwydo i mewn i {joins}",
  "p.frozen.unsized": "heb ei faintioli",
  "p.frozen.untitled": "Tasg heb deitl",
  "p.frozen.history_one": "{n} cynllun byffer wedi'i rewi: {dates}.",
  "p.frozen.history_two":
    "{n} gynllun byffer wedi'u rhewi, y diweddaraf yn gyntaf: {dates}.",
  "p.frozen.history_few":
    "{n} chynllun byffer wedi'u rhewi, y diweddaraf yn gyntaf: {dates}.",
  "p.frozen.history_many":
    "{n} chynllun byffer wedi'u rhewi, y diweddaraf yn gyntaf: {dates}.",
  "p.frozen.history_other":
    "{n} cynllun byffer wedi'u rhewi, y diweddaraf yn gyntaf: {dates}.",
  "p.frozen.could_not_load": "Methu darllen y cynllun byffer wedi'i rewi.",
  "p.workingtime.heading": "Y diwrnod a'r wythnos waith",
  "p.workingtime.says":
    "Pa mor hir yw diwrnod gwaith (1 munud i 24 awr) a faint o ddiwrnodau'r wythnos a weithir (1 i 7), ar gyfer y cynllun hwn neu fel rhagosodiad y sefydliad. Mae ei osod eto yn disodli'r un o'i flaen, felly gofynnir i chi yn gyntaf. Defnyddir un y cynllun hwn ei hun ar gyfer ei oriau cynlluniedig a'i ddefnydd; mae defnydd ar draws cynlluniau'n defnyddio un y sefydliad.",
  "p.workingtime.form": "Gosod y diwrnod a'r wythnos waith",
  "p.workingtime.f_scope": "Ar gyfer",
  "p.workingtime.scope_plan": "Y cynllun hwn",
  "p.workingtime.scope_default": "Rhagosodiad y sefydliad",
  "p.workingtime.f_hours": "Oriau mewn diwrnod",
  "p.workingtime.f_minutes": "A munudau",
  "p.workingtime.f_days": "Diwrnodau mewn wythnos",
  "p.workingtime.save": "Gosod y diwrnod gwaith",
  "p.workingtime.confirm_plan_one":
    "Gosod diwrnod gwaith y cynllun hwn i {day}, {days} diwrnod yr wythnos? Mae'n disodli'r un a osodwyd o'r blaen, os oes un.",
  "p.workingtime.confirm_plan_two":
    "Gosod diwrnod gwaith y cynllun hwn i {day}, {days} ddiwrnod yr wythnos? Mae'n disodli'r un a osodwyd o'r blaen, os oes un.",
  "p.workingtime.confirm_plan_other":
    "Gosod diwrnod gwaith y cynllun hwn i {day}, {days} diwrnod yr wythnos? Mae'n disodli'r un a osodwyd o'r blaen, os oes un.",
  "p.workingtime.confirm_default_one":
    "Gosod diwrnod gwaith rhagosodedig y sefydliad i {day}, {days} diwrnod yr wythnos? Mae'n disodli'r un a osodwyd o'r blaen, os oes un.",
  "p.workingtime.confirm_default_two":
    "Gosod diwrnod gwaith rhagosodedig y sefydliad i {day}, {days} ddiwrnod yr wythnos? Mae'n disodli'r un a osodwyd o'r blaen, os oes un.",
  "p.workingtime.confirm_default_other":
    "Gosod diwrnod gwaith rhagosodedig y sefydliad i {day}, {days} diwrnod yr wythnos? Mae'n disodli'r un a osodwyd o'r blaen, os oes un.",
  "p.workingtime.saved_one":
    "Gosodwyd diwrnod gwaith o {day}, {days} diwrnod yr wythnos.",
  "p.workingtime.saved_two":
    "Gosodwyd diwrnod gwaith o {day}, {days} ddiwrnod yr wythnos.",
  "p.workingtime.saved_other":
    "Gosodwyd diwrnod gwaith o {day}, {days} diwrnod yr wythnos.",
  "p.workingtime.away_heading": "Amser i ffwrdd o waith y prosiect",
  "p.workingtime.away_says":
    "Absenoldeb, gŵyl, absenoldeb astudio neu ddyletswydd y tu allan i'r prosiect, i un person o ddiwrnod cyntaf i ddiwrnod olaf, fel nad yw'r amser hwnnw'n cael ei ddarllen fel segur. Cyfeirnod yw'r person, fel person: a dynodwr. Ni ellir ei newid na'i ddileu ar ôl ei gofnodi, felly gofynnir i chi yn gyntaf; nid anfonir nodyn gwag.",
  "p.workingtime.f_person": "Cyfeirnod y person",
  "p.workingtime.f_starts": "Diwrnod cyntaf",
  "p.workingtime.f_ends": "Diwrnod olaf",
  "p.workingtime.f_kind": "Math",
  "p.workingtime.f_note": "Nodyn (dewisol)",
  "p.workingtime.record": "Cofnodi'r amser i ffwrdd",
  "p.workingtime.confirm_away":
    "Cofnodi {kind} ar gyfer {person}, {range}? Ni ellir ei newid na'i ddileu wedyn.",
  "p.workingtime.recorded": "Cofnodwyd {kind} ar gyfer {person}, {range}.",
  "p.workingtime.kind_leave": "absenoldeb",
  "p.workingtime.kind_holiday": "gŵyl",
  "p.workingtime.kind_study_leave": "absenoldeb astudio",
  "p.workingtime.kind_non_project_duty": "dyletswydd y tu allan i'r prosiect",
  "p.workingtime.problem_hours": "Mae oriau'n rhif cyfan o 0 i 24.",
  "p.workingtime.problem_minutes": "Mae munudau'n rhif cyfan o 0 i 59.",
  "p.workingtime.problem_day": "Mae diwrnod gwaith rhwng 1 munud a 24 awr.",
  "p.workingtime.problem_week":
    "Mae diwrnodau mewn wythnos yn rhif cyfan o 1 i 7.",
  "p.workingtime.problem_person":
    "Rhowch y person fel person: neu worker: a dynodwr.",
  "p.workingtime.problem_starts": "Rhowch y diwrnod cyntaf.",
  "p.workingtime.problem_ends": "Rhowch y diwrnod olaf.",
  "p.workingtime.problem_order": "Ni all y diwrnod olaf ddod cyn y cyntaf.",
  "p.workingtime.refused_working":
    "Ni fyddai'r gwasanaeth yn derbyn y diwrnod gwaith hwn.",
  "p.workingtime.refused_non_working":
    "Ni fyddai'r gwasanaeth yn derbyn yr amser i ffwrdd hwn.",
  "p.workingtime.refused_forbidden": "Ni chewch gofnodi hyn.",
  "p.workingtime.could_not_save": "Methu cofnodi hyn.",
  "p.task.is_hammock":
    "Hamog yw'r dasg hon: daw ei dyddiadau o'r tasgau y mae'n eu rhychwantu.",
  "p.task.hammock_link": "Gweld ei rhychwant ar y llwybr critigol",
  "p.adoption.could_not": "Methu cofnodi'r defnydd.",
  "p.adoption.f_active": "Defnyddwyr gweithredol",
  "p.adoption.f_definition": "Beth a gyfrifwyd yn ddefnyddiwr gweithredol",
  "p.adoption.f_target": "Y defnyddwyr y mae ar eu cyfer",
  "p.adoption.f_window": "Dros sawl diwrnod",
  "p.adoption.form": "Cofnodi defnydd",
  "p.adoption.heading": "Faint o bobl sy'n ei ddefnyddio",
  "p.adoption.problem_active":
    "Rhowch y defnyddwyr gweithredol fel rhif cyfan, 0 neu fwy.",
  "p.adoption.problem_definition":
    "Dywedwch beth a gyfrifwyd yn ddefnyddiwr gweithredol, fel y gellir cymharu darlleniadau diweddarach.",
  "p.adoption.problem_target":
    "Rhowch y defnyddwyr y mae ar eu cyfer fel rhif cyfan dros 0.",
  "p.adoption.problem_window":
    "Rhowch y cyfnod fel rhif cyfan o ddiwrnodau, 1 neu fwy.",
  "p.adoption.record": "Cofnodi'r defnydd",
  "p.adoption.refused": "Ni dderbyniodd y gwasanaeth y ffigurau hyn.",
  "p.adoption.refused_forbidden":
    "Ni chewch gofnodi defnydd ar gyfer y cynllun hwn.",
  "p.adoption.refused_gone": "Mae'r cynllun hwn wedi mynd.",
  "p.adoption.saved": "Wedi cofnodi'r defnydd.",
  "p.adoption.says":
    "Defnyddwyr gweithredol o'u cymharu â'r defnyddwyr y mae ar eu cyfer, dros gyfnod o ddiwrnodau. Cedwir beth a gyfrifwyd yn weithredol wrth ochr y ffigur, fel y gellir cymharu darlleniad diweddarach ag ef.",
  "p.bulk.apply": "Gosod ar y tasgau a ddewiswyd",
  "p.bulk.choose_all": "Dewis pob tasg",
  "p.bulk.choose_none": "Dewis dim",
  "p.bulk.choose_plan": "Dewiswch gynllun",
  "p.bulk.chosen_one": "{n} dasg wedi'i dewis",
  "p.bulk.chosen_two": "{n} dasg wedi'u dewis",
  "p.bulk.chosen_many": "{n} thasg wedi'u dewis",
  "p.bulk.chosen_other": "{n} tasg wedi'u dewis",
  "p.bulk.confirm_delete_one":
    "Dileu {n} dasg? Bydd yn gadael y bwrdd a phob golwg ar y cynllun.",
  "p.bulk.confirm_delete_two":
    "Dileu {n} dasg? Byddant yn gadael y bwrdd a phob golwg ar y cynllun.",
  "p.bulk.confirm_delete_many":
    "Dileu {n} thasg? Byddant yn gadael y bwrdd a phob golwg ar y cynllun.",
  "p.bulk.confirm_delete_other":
    "Dileu {n} tasg? Byddant yn gadael y bwrdd a phob golwg ar y cynllun.",
  "p.bulk.confirm_move_one":
    "Symud {n} dasg i {plan}? Caiff ei sbrint, ei chydran a'i rhiant-dasg eu clirio, a bydd statws nad yw gan y cynllun hwnnw yn troi'n statws cyntaf.",
  "p.bulk.confirm_move_two":
    "Symud {n} dasg i {plan}? Caiff eu sbrint, eu cydran a'u rhiant-dasg eu clirio, a bydd statws nad yw gan y cynllun hwnnw yn troi'n statws cyntaf.",
  "p.bulk.confirm_move_many":
    "Symud {n} thasg i {plan}? Caiff eu sbrint, eu cydran a'u rhiant-dasg eu clirio, a bydd statws nad yw gan y cynllun hwnnw yn troi'n statws cyntaf.",
  "p.bulk.confirm_move_other":
    "Symud {n} tasg i {plan}? Caiff eu sbrint, eu cydran a'u rhiant-dasg eu clirio, a bydd statws nad yw gan y cynllun hwnnw yn troi'n statws cyntaf.",
  "p.bulk.copy": "Copïo i'r cynllun",
  "p.bulk.could_not": "Methu newid y tasgau.",
  "p.bulk.could_not_load_plans": "Methu darllen y cynlluniau.",
  "p.bulk.delete": "Dileu'r tasgau a ddewiswyd",
  "p.bulk.delete_failed": "Heb eu dileu: {titles}.",
  "p.bulk.deleted_gone_one": "Roedd {n} dasg wedi mynd yn barod.",
  "p.bulk.deleted_gone_two": "Roedd {n} dasg wedi mynd yn barod.",
  "p.bulk.deleted_gone_many": "Roedd {n} thasg wedi mynd yn barod.",
  "p.bulk.deleted_gone_other": "Roedd {n} tasg wedi mynd yn barod.",
  "p.bulk.deleted_one": "Wedi dileu {n} dasg.",
  "p.bulk.deleted_two": "Wedi dileu {n} dasg.",
  "p.bulk.deleted_many": "Wedi dileu {n} thasg.",
  "p.bulk.deleted_other": "Wedi dileu {n} tasg.",
  "p.bulk.done_one": "Wedi'i wneud ar gyfer {done} o {requested} dasg.",
  "p.bulk.done_two": "Wedi'i wneud ar gyfer {done} o {requested} dasg.",
  "p.bulk.done_many": "Wedi'i wneud ar gyfer {done} o {requested} thasg.",
  "p.bulk.done_other": "Wedi'i wneud ar gyfer {done} o {requested} tasg.",
  "p.bulk.edit_form": "Gosod meysydd ar y tasgau a ddewiswyd",
  "p.bulk.f_assignee": "Aseinai",
  "p.bulk.f_due": "Dyddiad cyflawni",
  "p.bulk.f_plan": "Cynllun",
  "p.bulk.f_start": "Dyddiad dechrau",
  "p.bulk.f_value": "{field} newydd",
  "p.bulk.heading": "Newid llawer o dasgau ar unwaith",
  "p.bulk.keep_assignee": "Cadw'r aseinai wrth gopïo",
  "p.bulk.mapped_one":
    "Roedd gan {n} dasg statws nad yw gan y cynllun hwnnw, felly mae'n dechrau yn statws cyntaf y cynllun.",
  "p.bulk.mapped_two":
    "Roedd gan {n} dasg statws nad yw gan y cynllun hwnnw, felly maent yn dechrau yn statws cyntaf y cynllun.",
  "p.bulk.mapped_many":
    "Roedd gan {n} thasg statws nad yw gan y cynllun hwnnw, felly maent yn dechrau yn statws cyntaf y cynllun.",
  "p.bulk.mapped_other":
    "Roedd gan {n} tasg statws nad yw gan y cynllun hwnnw, felly maent yn dechrau yn statws cyntaf y cynllun.",
  "p.bulk.mode_clear": "Ei glirio",
  "p.bulk.mode_keep": "Ei adael fel y mae",
  "p.bulk.mode_set": "Ei osod i",
  "p.bulk.move": "Symud i'r cynllun",
  "p.bulk.no_tasks": "Nid oes gan y cynllun hwn dasgau.",
  "p.bulk.problem_assignee": "Rhowch yr aseinai fel person: neu worker: ac id.",
  "p.bulk.problem_due": "Rhowch y dyddiad cyflawni fel dyddiad go iawn.",
  "p.bulk.problem_no_field": "Dewiswch o leiaf un maes i'w osod neu ei glirio.",
  "p.bulk.problem_none": "Dewiswch o leiaf un dasg.",
  "p.bulk.problem_plan": "Dewiswch y cynllun i gopïo neu symud iddo.",
  "p.bulk.problem_same_plan":
    "Mae'r tasgau yn y cynllun hwn yn barod: dewiswch un arall i'w symud iddo.",
  "p.bulk.problem_start":
    "Rhowch y dyddiad dechrau fel dyddiad go iawn o {min} i {latest}.",
  "p.bulk.problem_too_many": "Dewiswch {max} tasg ar y mwyaf ar y tro.",
  "p.bulk.refused_edit": "Ni dderbyniodd y gwasanaeth y gwerthoedd hyn.",
  "p.bulk.refused_forbidden": "Ni chewch newid y tasgau hyn.",
  "p.bulk.refused_plan_gone":
    "Mae'r cynllun hwnnw wedi mynd neu ni allwch ei weld.",
  "p.bulk.refused_titles":
    "Wedi'u gwrthod, am reswm a roddir gan y gwasanaeth yn Saesneg yn unig: {titles}.",
  "p.bulk.refused_transfer":
    "Ni allwch weld y cynllun hwnnw, neu ni dderbyniodd y gwasanaeth y rhestr.",
  "p.bulk.says":
    "Dewiswch dasgau, yna gosodwch yr un aseinai, dyddiad cyflawni neu ddyddiad dechrau ar bob un, copïwch nhw i gynllun neu eu symud yno, neu eu dileu. Hyd at {max} ar y tro; mae'r dyddiad dechrau rhwng {min} a {latest}. Caiff y statws ei newid ar y bwrdd, un cerdyn ar y tro. Mae copi yn dechrau yn statws cyntaf y cynllun hwnnw ac yn cadw'r aseinai dim ond os gofynnir; mae symud yn clirio'r sbrint, y gydran a'r rhiant-dasg, ac ni chaiff tasg ag is-dasgau ei symud.",
  "p.bulk.this_plan": "{name} (y cynllun hwn)",
  "p.bulk.transfer_form": "Copïo neu symud y tasgau a ddewiswyd",
  "p.bulk.unchanged":
    "Mae gan y tasgau a ddewiswyd y gwerthoedd hyn yn barod, felly ni anfonwyd dim.",
  "p.ceremony.choose_kind": "Dewiswch seremoni",
  "p.ceremony.could_not_load": "Methu darllen seremonïau'r sbrint.",
  "p.ceremony.could_not_save": "Methu cofnodi'r seremoni.",
  "p.ceremony.counts": "Seremonïau a gynhaliwyd",
  "p.ceremony.f_facilitator": "Hwylusydd (person: neu worker: ac id, dewisol)",
  "p.ceremony.f_kind": "Seremoni",
  "p.ceremony.f_summary": "Beth a benderfynwyd (dewisol)",
  "p.ceremony.facilitated_by": "wedi'i hwyluso gan {ref}",
  "p.ceremony.form": "Cofnodi seremoni",
  "p.ceremony.heading": "Seremonïau {name}",
  "p.ceremony.held_count_one": "{kind}: wedi'i chynnal {n} waith",
  "p.ceremony.held_count_two": "{kind}: wedi'i chynnal {n} waith",
  "p.ceremony.held_count_other": "{kind}: wedi'i chynnal {n} gwaith",
  "p.ceremony.held_saved": "Wedi cofnodi: {kind}.",
  "p.ceremony.kind_daily": "Cyfarfod sefyll dyddiol",
  "p.ceremony.kind_other": "Seremoni arall",
  "p.ceremony.kind_planning": "Cynllunio",
  "p.ceremony.kind_retrospective": "Ôl-weithredol",
  "p.ceremony.kind_review": "Adolygiad",
  "p.ceremony.none_held": "{kind}: heb ei chynnal",
  "p.ceremony.problem_facilitator":
    "Rhowch yr hwylusydd fel person: neu worker: ac id, neu ei adael yn wag.",
  "p.ceremony.problem_kind": "Dewiswch y seremoni.",
  "p.ceremony.problem_once":
    "Mae'r sbrint hwn wedi cynnal ei {kind} yn barod: ail-gynllunio yw ail un, sef sbrint newydd.",
  "p.ceremony.record": "Cofnodi'r seremoni",
  "p.ceremony.refused_ceremony":
    "Gwrthododd y gwasanaeth hyn: efallai fod y sbrint wedi cynnal y seremoni honno yn barod.",
  "p.ceremony.refused_forbidden": "Ni chewch gofnodi hyn ar gyfer y sbrint.",
  "p.ceremony.refused_gone": "Mae'r sbrint hwn wedi mynd.",
  "p.ceremony.says":
    "Mae sbrint yn cynnal un sesiwn gynllunio ac un adolygiad, ac unrhyw nifer o gyfarfodydd sefyll dyddiol ac ôl-weithredol. Cyfrifir pob math, gan gynnwys y rhai na chynhaliwyd.",
  "p.checkins.heading": "Diweddariadau ar gyfer {title}",
  "p.checkins.none": "Dim diweddariadau eto.",
  "p.checkins.row": "{date}: gwerth {value}",
  "p.commitment.added_one": "{n} dasg wedi'i hychwanegu ers hynny: {titles}.",
  "p.commitment.added_two": "{n} dasg wedi'u hychwanegu ers hynny: {titles}.",
  "p.commitment.added_many": "{n} thasg wedi'u hychwanegu ers hynny: {titles}.",
  "p.commitment.added_other": "{n} tasg wedi'u hychwanegu ers hynny: {titles}.",
  "p.commitment.commit": "Ymrwymo i dasgau'r sbrint",
  "p.commitment.confirm_one":
    "Ymrwymo i'r {n} dasg yn {name} nawr? Caiff ei gofnodi unwaith ac ni ellir ei newid; bydd tasgau a ychwanegir neu a dynnir wedyn yn dangos fel newid.",
  "p.commitment.confirm_two":
    "Ymrwymo i'r {n} dasg yn {name} nawr? Caiff ei gofnodi unwaith ac ni ellir ei newid; bydd tasgau a ychwanegir neu a dynnir wedyn yn dangos fel newid.",
  "p.commitment.confirm_many":
    "Ymrwymo i'r {n} thasg yn {name} nawr? Caiff ei gofnodi unwaith ac ni ellir ei newid; bydd tasgau a ychwanegir neu a dynnir wedyn yn dangos fel newid.",
  "p.commitment.confirm_other":
    "Ymrwymo i'r {n} tasg yn {name} nawr? Caiff ei gofnodi unwaith ac ni ellir ei newid; bydd tasgau a ychwanegir neu a dynnir wedyn yn dangos fel newid.",
  "p.commitment.could_not": "Methu ymrwymo i'r sbrint.",
  "p.commitment.heading": "Yr hyn yr ymrwymodd y sbrint iddo",
  "p.commitment.not_yet_one": "Heb ymrwymo eto; mae {n} dasg yn y sbrint nawr.",
  "p.commitment.not_yet_two": "Heb ymrwymo eto; mae {n} dasg yn y sbrint nawr.",
  "p.commitment.not_yet_many":
    "Heb ymrwymo eto; mae {n} thasg yn y sbrint nawr.",
  "p.commitment.not_yet_other":
    "Heb ymrwymo eto; mae {n} tasg yn y sbrint nawr.",
  "p.commitment.problem_done":
    "Mae'r sbrint hwn wedi ymrwymo yn barod: ni chaiff ymrwymiad byth ei ailysgrifennu.",
  "p.commitment.problem_empty":
    "Nid oes gan y sbrint hwn dasgau i ymrwymo iddynt.",
  "p.commitment.problem_unread":
    "Nid yw ymrwymiad y sbrint wedi'i ddarllen eto.",
  "p.commitment.refused_commit":
    "Gwrthododd y gwasanaeth hyn: mae'r sbrint hwn wedi ymrwymo yn barod.",
  "p.commitment.removed_one": "{n} dasg wedi'i thynnu ers hynny: {titles}.",
  "p.commitment.removed_two": "{n} dasg wedi'u tynnu ers hynny: {titles}.",
  "p.commitment.removed_many": "{n} thasg wedi'u tynnu ers hynny: {titles}.",
  "p.commitment.removed_other": "{n} tasg wedi'u tynnu ers hynny: {titles}.",
  "p.commitment.saved_one": "Wedi ymrwymo i {n} dasg.",
  "p.commitment.saved_two": "Wedi ymrwymo i {n} dasg.",
  "p.commitment.saved_many": "Wedi ymrwymo i {n} thasg.",
  "p.commitment.saved_other": "Wedi ymrwymo i {n} tasg.",
  "p.commitment.says":
    "Tasgau'r sbrint fel y maent pan ymrwymir iddynt, wedi'u cofnodi unwaith, fel bod tasg a ychwanegir neu a dynnir wedyn yn darllen fel newid ac nid fel y cynllun o'r dechrau.",
  "p.commitment.state": "{committed} wedi ymrwymo; {current} yn y sbrint nawr.",
  "p.commitment.unchanged": "Dim wedi'i ychwanegu na'i dynnu ers hynny.",
  "p.hours.col_actual": "Wedi'i gofnodi",
  "p.hours.col_placeholder": "Ac o'r rhain heb eu neilltuo",
  "p.hours.col_plan": "Cynllun",
  "p.hours.col_planned": "Wedi'i gynllunio",
  "p.hours.col_variance": "Wedi'i gofnodi llai'r hyn a gynlluniwyd",
  "p.hours.could_not": "Methu darllen yr oriau.",
  "p.hours.f_from": "O",
  "p.hours.f_to": "I",
  "p.hours.form": "Oriau a gynlluniwyd o'u cymharu â'r rhai a gofnodwyd",
  "p.hours.fte_says":
    "Cyfwerth ag amser llawn yw dyddiau-canran wedi'u rhannu â 100 gwaith y dyddiau yn y cyfnod; bwlch yw'r cyflenwad llai'r galw (o dan sero yw prinder). Cyfres ar wahân yw archebion arfaethedig.",
  "p.hours.h": "{h} awr",
  "p.hours.heading": "Oriau a gynlluniwyd a'r rhai a gofnodwyd",
  "p.hours.masked": "Ni ddangosir pobl: ni chewch eu rheoli.",
  "p.hours.none":
    "Nid oedd gan unrhyw gynllun oriau wedi'u cynllunio na'u cofnodi yn y cyfnod hwn.",
  "p.hours.nothing_recorded": "dim wedi'i gofnodi",
  "p.hours.problem_from":
    "Rhowch y diwrnod cyntaf fel dyddiad go iawn, neu ei adael yn wag.",
  "p.hours.problem_order": "Ni all y diwrnod olaf fod cyn y cyntaf.",
  "p.hours.problem_span": "Gall y cyfnod fod yn {max} diwrnod ar y mwyaf.",
  "p.hours.problem_to":
    "Rhowch y diwrnod olaf fel dyddiad go iawn, neu ei adael yn wag.",
  "p.hours.read": "Darllen yr oriau",
  "p.hours.refused": "Ni dderbyniodd y gwasanaeth y cyfnod hwn.",
  "p.hours.says":
    "Yr hyn a gynlluniwyd yw cyfran archeb ymrwymedig a enwyd o bob diwrnod gwaith; yr hyn a gofnodwyd yw'r amser a roddodd pobl, wedi'i gymeradwyo neu beidio. Gadewch y dyddiau yn wag ar gyfer y pedair wythnos hyd heddiw; {max} diwrnod ar y mwyaf.",
  "p.hours.table": "Oriau fesul cynllun",
  "p.hours.totals": "Wedi'i gynllunio {planned}; wedi'i gofnodi {actual}.",
  "p.hours.truncated":
    "Dim ond y cofnodion cyntaf a ddarllenwyd; gall y cyfansymiau fod yn isel.",
  "p.hours.unplanned": "{plan}: {hours} wedi'u cofnodi",
  "p.hours.unplanned_heading":
    "Amser a gofnodwyd gan bobl heb archeb ar y cynllun",
  "p.hours.unplanned_people_one": "({n} unigolyn)",
  "p.hours.unplanned_people_other": "({n} o bobl)",
  "p.hours.window": "O {from} i {to}.",
  "p.kpireadings.col_standing": "Statws",
  "p.kpireadings.counted": "wedi'i gyfrif",
  "p.kpireadings.replaced":
    "wedi'i ddisodli gan ddarlleniad diweddarach y diwrnod hwnnw",
  "p.kpireadings.says":
    "Pob darlleniad, y diweddaraf yn gyntaf. Mae darlleniad diweddarach ar yr un diwrnod yn disodli un cynharach, a gedwir.",
  "p.live.burndown_says":
    "Tasgau sy'n weddill bob dydd, o'r cwblhau a gofnodwyd; ni thynnir llinell ddelfrydol ac ni lenwir dim.",
  "p.live.event_comment_added": "sylw wedi'i ychwanegu",
  "p.live.event_other": "newid",
  "p.live.event_raci_updated": "newidiodd pwy sy'n gwneud beth",
  "p.live.event_resync": "y bwrdd wedi'i ddarllen eto'n llawn",
  "p.live.event_task_created": "tasg wedi'i hychwanegu",
  "p.live.event_task_moved": "tasg wedi'i symud",
  "p.live.event_task_updated": "tasg wedi newid",
  "p.live.follow": "Dilyn newidiadau wrth iddynt ddigwydd",
  "p.live.heading": "Newidiadau wrth iddynt ddigwydd",
  "p.live.last_change": "Olaf: {change} am {time}.",
  "p.live.says":
    "Tra'i ddilynir, caiff y bwrdd ei ddarllen eto pryd bynnag y bydd rhywun yn ychwanegu, symud neu newid tasg yma. Mae'n stopio pan fyddwch yn gadael y dudalen.",
  "p.live.state_connecting": "Yn cysylltu…",
  "p.live.state_off": "Ddim yn dilyn.",
  "p.live.state_on": "Yn dilyn.",
  "p.live.state_retrying": "Collwyd y cysylltiad; yn rhoi cynnig arall.",
  "p.live.state_stopped":
    "Wedi stopio: ni fyddai'r gwasanaeth yn anfon newidiadau.",
  "p.live.stop": "Stopio dilyn",
  "p.live.velocity_says":
    "Tasgau a phwyntiau a orffennwyd ym mhob sbrint, wedi'u cyfrif o'r bwrdd; nid mesur llif yw hwn.",
  "p.placeholder.choose": "Dewiswch ddalfan",
  "p.placeholder.confirm_over":
    "Byddai rhoi hwn i {person} yn eu rhoi dros gapasiti ar rai dyddiau. Ei wneud beth bynnag?",
  "p.placeholder.confirm_remove":
    "Tynnu'r ddalfan hon: {what}? Bydd y galw yr oedd yn ei gynrychioli yn mynd gydag ef.",
  "p.placeholder.could_not": "Methu newid y ddalfan.",
  "p.placeholder.f_person": "Unigolyn (person: neu worker: ac id)",
  "p.placeholder.f_placeholder": "Dalfan",
  "p.placeholder.form": "Rhoi dalfan i unigolyn",
  "p.placeholder.give": "Ei roi i'r unigolyn",
  "p.placeholder.given": "Wedi'i roi i {person}.",
  "p.placeholder.heading": "Rhoi dalfan i unigolyn, neu ei thynnu",
  "p.placeholder.not_given": "Heb ei roi: ni newidiwyd dim.",
  "p.placeholder.open": "agored",
  "p.placeholder.option": "{role} ar {plan}, {percent}, {from} i {to}",
  "p.placeholder.problem_choose": "Dewiswch ddalfan.",
  "p.placeholder.problem_person":
    "Rhowch yr unigolyn fel person: neu worker: ac id.",
  "p.placeholder.refused_forbidden":
    "Dim ond gweinyddwr neu reolwr adnoddau all wneud hyn.",
  "p.placeholder.refused_gone": "Mae'r archeb honno wedi mynd.",
  "p.placeholder.refused_named":
    "Mae'r archeb hon yn enwi unigolyn yn barod; darllenwyd y rhestr eto.",
  "p.placeholder.refused_person":
    "Ni dderbyniodd y gwasanaeth yr unigolyn hwnnw.",
  "p.placeholder.remove": "Tynnu'r ddalfan",
  "p.placeholder.removed": "Wedi tynnu'r ddalfan.",
  "p.placeholder.says":
    "Dalfan yw rôl y gofynnwyd amdani heb unigolyn eto. Penderfyniad rheolwr adnoddau yw ei rhoi i rywun; os byddai'n eu rhoi dros gapasiti, gofynnir i chi yn gyntaf.",
  "p.planokr.as_of": "wedi'i gyfrifo {at}",
  "p.planokr.choose_plan": "Dewiswch gynllun",
  "p.planokr.could_not": "Methu darllen nodau'r cynllun.",
  "p.planokr.could_not_load_plans": "Methu darllen y cynlluniau.",
  "p.planokr.currencies": "canlyniadau allweddol mewn mwy nag un arian cyfred",
  "p.planokr.f_plan": "Cynllun",
  "p.planokr.form": "Sgôr nodau cynllun",
  "p.planokr.heading": "Sgôr nodau cynllun",
  "p.planokr.its_key_results": "Canlyniadau allweddol {title}",
  "p.planokr.key_results_one": "{n} canlyniad allweddol",
  "p.planokr.key_results_two": "{n} ganlyniad allweddol",
  "p.planokr.key_results_few": "{n} chanlyniad allweddol",
  "p.planokr.key_results_many": "{n} chanlyniad allweddol",
  "p.planokr.key_results_other": "{n} canlyniad allweddol",
  "p.planokr.left_out_one":
    "Nid yw {n} amcan wedi'i fesur a chaiff ei adael allan o'r sgôr.",
  "p.planokr.left_out_other":
    "Nid yw {n} amcan wedi'u mesur a chânt eu gadael allan o'r sgôr.",
  "p.planokr.no_objectives": "Nid oes amcan wedi'i alinio â'r cynllun hwn.",
  "p.planokr.not_measured":
    "Heb ei fesur: ni ellir mesur unrhyw amcan sydd wedi'i alinio ag ef eto.",
  "p.planokr.objective_not_measured": "heb ei fesur",
  "p.planokr.problem_plan": "Dewiswch gynllun.",
  "p.planokr.read": "Darllen y sgôr",
  "p.planokr.refused_gone": "Mae'r cynllun neu'r amcan hwnnw wedi mynd.",
  "p.planokr.says":
    "Sgôr pob amcan sydd wedi'i alinio â'r cynllun, wedi'i bwysoli yn ôl pa mor gryf yw'r aliniad. Gadewir allan amcan na ellir ei fesur, a ni chaiff byth ei gyfrif yn 0%.",
  "p.planokr.score": "Sgôr {score}",
  "p.planokr.unmeasurable_no_range":
    "dim cynnydd: mae ei fan cychwyn a'i darged yr un fath",
  "p.planokr.unmeasurable_no_tolerance":
    "dim cynnydd: caiff ei gadw'n gyson heb oddefiant",
  "p.planokr.unmeasurable_other": "ni ellir cyfrifo cynnydd",
  "p.planokr.unmeasurable_wrong_way":
    "dim cynnydd: mae ei fan cychwyn a'i darged yn mynd yn groes i'w gyfeiriad",
  "p.planokr.unmeasurable_overflow": "dim cynnydd: mae'r ffigurau'n rhy fawr",
  "p.planokr.unnamed": "Amcan ({id})",
  "p.planokr.weight": "pwysau {weight}",
  "p.rate.answer_person":
    "{rate} yr awr ar {date}, o dabl yr unigolyn ei hun, mewn grym ers {from}.",
  "p.rate.answer_role":
    "{rate} yr awr ar {date}, o dabl eu rôl, mewn grym ers {from}.",
  "p.rate.could_not": "Methu darllen y gyfradd.",
  "p.rate.f_date": "Ar",
  "p.rate.f_person": "Unigolyn",
  "p.rate.f_table": "Tabl",
  "p.rate.form": "Y gyfradd gost mewn grym",
  "p.rate.heading": "Y gyfradd gost mewn grym",
  "p.rate.none": "Nid oes cyfradd mewn grym i'r unigolyn hwn ar {date}.",
  "p.rate.problem_date": "Rhowch y diwrnod fel dyddiad go iawn.",
  "p.rate.problem_person": "Rhowch gyfeirnod yr unigolyn.",
  "p.rate.read": "Darllen y gyfradd",
  "p.rate.refused_hidden":
    "Dim cyfradd y gallwch ei gweld: dangosir cyfraddau i gyllid yn unig.",
  "p.rate.refused_query": "Ni dderbyniodd y gwasanaeth y cwestiwn hwn.",
  "p.rate.says":
    "Y gyfradd yr awr mewn grym i unigolyn ar ddiwrnod: cyfradd ei dabl ei hun, neu fel arall ei rôl. Y tabl safonol oni bai eich bod yn enwi un arall.",
  "p.skillgap.choose_plan": "Dewiswch gynllun",
  "p.skillgap.col_person": "Unigolyn",
  "p.skillgap.col_skill": "Sgil",
  "p.skillgap.col_status": "Statws",
  "p.skillgap.could_not": "Methu darllen y bylchau sgiliau.",
  "p.skillgap.count_covered_one": "{n} sgil ar gael;",
  "p.skillgap.count_covered_other": "{n} sgil ar gael;",
  "p.skillgap.count_missing_one": "{n} sgil ar goll;",
  "p.skillgap.count_missing_other": "{n} sgil ar goll;",
  "p.skillgap.count_unknown_one": "{n} heb ei gwybod.",
  "p.skillgap.count_unknown_other": "{n} heb eu gwybod.",
  "p.skillgap.f_plan": "Cynllun",
  "p.skillgap.form": "Bylchau sgiliau cynllun",
  "p.skillgap.heading": "Y sgiliau y mae'r archebion yn gofyn amdanynt",
  "p.skillgap.none": "Nid oes archeb ar y cynllun hwn yn gofyn am sgil.",
  "p.skillgap.problem_plan": "Dewiswch gynllun.",
  "p.skillgap.read": "Darllen y bylchau sgiliau",
  "p.skillgap.says":
    "Pob sgil y mae archeb ar y cynllun yn gofyn amdani, o'i chymharu â'r hyn sydd gan ei hunigolyn yn y gwasanaeth gweithlu. Mae heb ei gwybod yn golygu na ellid darllen eu sgiliau; nid oes unigolyn gan ddalfan eto ac fe'i gadewir allan.",
  "p.skillgap.status_covered": "ar gael",
  "p.skillgap.status_missing": "ar goll",
  "p.skillgap.status_unknown": "heb ei gwybod",
  "p.skillgap.table": "Sgiliau fesul archeb",
  "p.util.by_person": "Fesul unigolyn",
  "p.util.by_team": "Y tîm",
  "p.util.col_available": "Ar gael",
  "p.util.col_away": "I ffwrdd",
  "p.util.col_effort": "Ymdrech",
  "p.util.col_figure": "Defnydd o gapasiti",
  "p.util.col_person": "Unigolyn",
  "p.util.could_not": "Methu darllen y defnydd o gapasiti.",
  "p.util.every_plan": "Pob cynllun",
  "p.util.f_by": "Dangos",
  "p.util.f_plan": "Cynllun",
  "p.util.f_window": "Dyddiau yn ôl o heddiw",
  "p.util.form": "Ymdrech o'i chymharu â chapasiti",
  "p.util.heading": "Ymdrech o'i chymharu â chapasiti",
  "p.util.none":
    "Ni chofnododd neb ymdrech nac amser i ffwrdd yn y cyfnod hwn.",
  "p.util.over": "ar gapasiti neu drosto: rhybudd, nid camp",
  "p.util.people_counted_one": "{n} unigolyn wedi'i gyfrif.",
  "p.util.people_counted_other": "{n} o bobl wedi'u cyfrif.",
  "p.util.problem_window":
    "Rhowch y cyfnod fel rhif cyfan o ddiwrnodau o 1 i {max}.",
  "p.util.read": "Darllen y defnydd o gapasiti",
  "p.util.refused": "Ni dderbyniodd y gwasanaeth y cwestiwn hwn.",
  "p.util.says":
    "Ymdrech a gofnodwyd dros y capasiti a ddatganwyd, llai amser i ffwrdd, dros y {days} diwrnod hyd heddiw oni bai eich bod yn dewis 1 i {max}. Mae bod ar gapasiti neu drosto yn rhybudd am y ciw. Ataliwyd grwpiau bach a ffigurau bach.",
  "p.util.truncated":
    "Ni ddarllenwyd popeth, felly gall y ffigurau hyn fod yn anghywir.",
  "p.util.suppression":
    "Wedi'u hatal: grŵp o dan {people} o bobl, neu ffigur o dan {hours}.",
  "p.util.table": "Defnydd o gapasiti fesul unigolyn",
  "p.util.team_detail": "{effort} o {available} ar gael, {away} i ffwrdd",
  "p.util.unavailable_all_away": "i ffwrdd drwy'r cyfnod cyfan, nid 0%",
  "p.util.unavailable_below_floor": "rhy ychydig i'w adrodd",
  "p.util.unavailable_no_capacity": "dim capasiti wedi'i ddatgan",
  "p.util.unavailable_other": "ni ellir ei adrodd",
  "p.util.unavailable_small_group": "rhy ychydig o bobl i'w dangos",
  "p.util.window_one": "Dros y {n} diwrnod diwethaf.",
  "p.util.window_two": "Dros y {n} ddiwrnod diwethaf.",
  "p.util.window_other": "Dros y {n} diwrnod diwethaf.",
  "p.jobs.title": "Mewnforion ac allforion",
  "p.jobs.title_ppm": "Mewnforion ac allforion — PPM",
  "p.jobs.intro":
    "Mewnforion ac allforion swmp o gynlluniau, y diweddaraf yn gyntaf. Mae swydd yn rhedeg yn y cefndir: darllenwch y rhestr eto i'w gweld yn symud.",
  "p.jobs.loading": "Wrthi'n llwytho…",
  "p.jobs.could_not_load": "Methu llwytho'r swyddi.",
  "p.jobs.none": "Nid oes swydd y gallwch ei gweld.",
  "p.jobs.refresh": "Darllen eto",
  "p.jobs.filter_kind": "Math",
  "p.jobs.filter_status": "Cyflwr",
  "p.jobs.any": "unrhyw",
  "p.jobs.kind_import": "mewnforio",
  "p.jobs.kind_export": "allforio",
  "p.jobs.fmt_jsonl": "llinellau JSON",
  "p.jobs.status_queued": "yn y ciw",
  "p.jobs.status_running": "yn rhedeg",
  "p.jobs.status_completed": "wedi'i chwblhau",
  "p.jobs.status_completed_with_errors": "wedi'i chwblhau gyda gwallau",
  "p.jobs.status_failed": "wedi methu",
  "p.jobs.status_cancelled": "wedi'i chanslo",
  "p.jobs.status_unknown": "cyflwr anhysbys",
  "p.jobs.started": "Dechreuwyd {at}",
  "p.jobs.not_started": "Heb ddechrau eto",
  "p.jobs.finished": "gorffennwyd {at}",
  "p.jobs.progress": "{percent} wedi'i wneud",
  "p.jobs.rows":
    "{total} rhes: {created} wedi'u creu, {updated} wedi'u diweddaru, {unchanged} heb newid, {review} wedi'u dal i'w hadolygu, {failed} wedi methu.",
  "p.jobs.not_reconciled": "Nid yw'r cyfrifon hyn yn adio i'r cyfanswm.",
  "p.jobs.held":
    "Rhestrir rhesi a ddaliwyd i'w hadolygu o dan “Wedi'u dal i'w hadolygu” isod.",
  "p.jobs.stopping":
    "Gofynnwyd iddi stopio: mae'n gorffen y rhes y mae arni ac yn cadw'r hyn a broseswyd.",
  "p.jobs.errors": "Adroddiad gwallau (CSV)",
  "p.jobs.download": "Lawrlwytho'r allforyn",
  "p.jobs.cancel": "Canslo",
  "p.jobs.cancel_named": "Canslo'r swydd {kind}",
  "p.jobs.cancel_ask":
    "Canslo'r swydd hon? Nid yw swydd yn y ciw yn dechrau; mae un sy'n rhedeg yn gorffen y rhes y mae arni ac yn cadw'r hyn a broseswyd.",
  "p.jobs.nothing_to_cancel":
    "Dim i'w ganslo: roedd y swydd eisoes wedi gorffen neu wedi cael cais i stopio.",
  "p.jobs.could_not_cancel": "Methu canslo'r swydd.",
  "p.jobs.gone": "Nid yw'r swydd honno yno mwyach.",
  "p.jobs.export_h": "Allforio cynlluniau",
  "p.jobs.export_rules":
    "Dim ond cynlluniau y gallwch eu darllen, hyd at 100,000. Mae cyfeiriadau at bobl wedi'u cuddio oni bai eich bod yn gofyn am allforyn llawn, sy'n gofyn am yr hawl dinistriol.",
  "p.jobs.format": "Fformat y ffeil",
  "p.jobs.full": "Allforyn llawn, gyda chyfeiriadau at bobl",
  "p.jobs.kind_filter": "Math o gynllun (dewisol)",
  "p.jobs.name_filter": "Mae'r enw'n cynnwys (dewisol)",
  "p.jobs.start_export": "Dechrau'r allforio",
  "p.jobs.export_forbidden":
    "Mae allforyn llawn yn gofyn am yr hawl dinistriol.",
  "p.jobs.export_refused":
    "Gwrthododd y gwasanaeth yr allforio: culhewch yr hidlydd (hyd at 100,000 o gynlluniau).",
  "p.jobs.could_not_export": "Methu dechrau'r allforio.",
  "p.jobs.import_h": "Mewnforio cynlluniau",
  "p.jobs.import_rules":
    "Un cynllun fesul llinell (llinellau JSON) neu fesul rhes (CSV), hyd at 100,000 o resi; mae'r gosodiad yn cyfyngu ar faint y ffeil. Nid yw anfon yr un ffeil eto yn dechrau dim byd newydd.",
  "p.jobs.file": "Ffeil",
  "p.jobs.keyless": "Rhes heb ddynodwr sy'n edrych fel cynllun sy'n bodoli",
  "p.jobs.keyless_review": "yn cael ei dal i'w hadolygu",
  "p.jobs.keyless_create": "yn cael ei chreu beth bynnag",
  "p.jobs.start_import": "Dechrau'r mewnforio",
  "p.jobs.no_file": "Dewiswch ffeil yn gyntaf.",
  "p.jobs.too_big": "Mae'r ffeil dros derfyn maint y gosodiad.",
  "p.jobs.import_refused":
    "Gwrthododd y gwasanaeth y ffeil: mae'n wag, yn rhy fawr neu nid yw yn y fformat a ddewiswyd.",
  "p.jobs.could_not_import": "Methu dechrau'r mewnforio.",
  "p.jobs.queued_ok": "Wedi dechrau: mae'r swydd ar frig y rhestr.",
  "p.jobs.replayed": "Anfonwyd y ffeil hon eisoes; mae ei swydd yn y rhestr.",
  "p.jobs.review_h": "Wedi'u dal i'w hadolygu",
  "p.jobs.review_intro":
    "Mae rhesi a oedd yn edrych fel cynllun sydd yma eisoes yn cael eu dal, nid eu creu. Penderfynwch ar bob un: ei chreu fel cynllun newydd, neu ei thaflu fel dyblygiad. Ni chynigir ei huno â'r cynllun y mae'n edrych fel: taflwch hi, yna unwch y cynlluniau o'r rhestr gynlluniau.",
  "p.jobs.review_none": "Nid oes dim wedi'i ddal i'w adolygu.",
  "p.jobs.could_not_load_review":
    "Methu llwytho'r rhesi a ddaliwyd i'w hadolygu.",
  "p.jobs.review_line": "Llinell {line} o'r ffeil",
  "p.jobs.review_matches": "Mae'n edrych fel:",
  "p.jobs.review_match": "{score} yn debyg, hyder {confidence}",
  "p.jobs.confidence_high": "uchel",
  "p.jobs.confidence_medium": "canolig",
  "p.jobs.confidence_low": "isel",
  "p.jobs.confidence_unknown": "anhysbys",
  "p.jobs.review_unnamed": "(dim enw)",
  "p.jobs.review_create": "Mae'n newydd: ei chreu",
  "p.jobs.review_discard": "Mae'n ddyblygiad: ei thaflu",
  "p.jobs.review_create_ask": "Creu “{name}” fel cynllun newydd?",
  "p.jobs.review_discard_ask": "Taflu “{name}”? Ni chrëwyd dim ohoni.",
  "p.jobs.review_created": "Crëwyd “{name}”.",
  "p.jobs.review_discarded": "Taflwyd “{name}”.",
  "p.jobs.review_already": "Mae penderfyniad eisoes ar y rhes honno.",
  "p.jobs.review_invalid":
    "Nid yw'r rhes a ddaliwyd yn gynllun dilys mwyach, felly ni ellir ei chreu.",
  "p.jobs.review_gone": "Nid yw'r rhes honno yno mwyach.",
  "p.jobs.could_not_decide": "Methu cofnodi'r penderfyniad.",
  "p.jobs.review_show": "Dangos ei rhesi a ddaliwyd",
  "p.jobs.review_all": "Dangos pob rhes a ddaliwyd",
  "p.jobs.review_one_job": "Yn dangos y rhesi a ddaliwyd gan un mewnforyn.",
  "p.plan_export.record_heading": "Cofnod y cynllun (JSON)",
  "p.plan_export.record_intro":
    "Popeth sy'n cael ei storio am y cynllun, fel JSON, ar gyfer cais am gofnodion neu fynediad. Lle mae eich mynediad yn cuddio pobl, mae pwy sy'n ei arwain a'i berchen wedi'u cuddio ac mae'r ffeil yn dweud hynny. Mae pob allforyn o'r fath yn cael ei ysgrifennu i lwybr archwilio'r cynllun.",
  "p.plan_export.record_download": "Lawrlwytho cofnod y cynllun",
  "p.template_sync.link": "Newidiadau'r templed",
  "p.template_sync.title": "Newidiadau'r templed",
  "p.template_sync.title_ppm": "Newidiadau'r templed — PPM",
  "p.template_sync.loading": "Wrthi'n llwytho…",
  "p.template_sync.could_not_load": "Methu llwytho newidiadau'r templed.",
  "p.template_sync.not_from_template":
    "Ni wnaed y cynllun hwn o dempled a gadwyd, felly nid oes dim i'w ddiweddaru.",
  "p.template_sync.made_from": "Wedi'i wneud o'r templed “{name}”.",
  "p.template_sync.versions":
    "Wedi'i ddiweddaru i fersiwn {synced}; mae'r templed ar fersiwn {version}.",
  "p.template_sync.intro":
    "Mae pob newid isod yn un o'r templed ers i'r cynllun hwn gael ei ddiweddaru ddiwethaf. Ticiwch y rhai i'w cymryd; mae'r gweddill yn aros. Mae newid i dasg y mae pobl y cynllun hwn eu hunain wedi'i golygu neu ei dileu yn cael ei roi ar waith dim ond os ydych hefyd yn ticio “Trosysgrifo golygiad y cynllun hwn”.",
  "p.template_sync.up_to_date":
    "Yn gyfredol: nid oes newid nad yw'r cynllun hwn wedi'i gymryd.",
  "p.template_sync.kind_add": "wedi'i ychwanegu",
  "p.template_sync.kind_change": "wedi'i newid",
  "p.template_sync.kind_remove": "wedi'i dileu",
  "p.template_sync.kind_unknown": "newid anhysbys",
  "p.template_sync.take": "Cymryd y newid hwn",
  "p.template_sync.edited":
    "Mae pobl y cynllun hwn eu hunain wedi golygu neu ddileu'r dasg hon.",
  "p.template_sync.overwrite": "Trosysgrifo golygiad y cynllun hwn",
  "p.template_sync.diff_title": "Teitl: {from} → {to}",
  "p.template_sync.diff_description": "Disgrifiad: {from} → {to}",
  "p.template_sync.diff_points": "Pwyntiau: {from} → {to}",
  "p.template_sync.none_value": "dim",
  "p.template_sync.apply": "Rhoi'r newidiadau a ddewiswyd ar waith",
  "p.template_sync.apply_ask":
    "Rhoi'r newidiadau a ddewiswyd ar waith yn y cynllun hwn? Mae tasgau'n cael eu hychwanegu, eu newid neu eu dileu fel y'u rhestrir, ac mae'r newid yn cael ei gofnodi.",
  "p.template_sync.choose_first": "Ticiwch o leiaf un newid yn gyntaf.",
  "p.template_sync.applied": "Wedi'u rhoi ar waith: {n}.",
  "p.template_sync.overwritten":
    "O'r rheini, yn trosysgrifo golygiadau'r cynllun hwn: {n}.",
  "p.template_sync.remaining": "Yn dal i aros: {n}.",
  "p.template_sync.refused_edited":
    "Ni roddwyd “{title}” ar waith: mae'r cynllun hwn wedi'i golygu; ticiwch “Trosysgrifo golygiad y cynllun hwn” i'w roi ar waith beth bynnag.",
  "p.template_sync.refused_removed":
    "Ni roddwyd “{title}” ar waith: dilëodd y cynllun hwn y dasg, felly nid oes dim i'w newid.",
  "p.template_sync.could_not_apply": "Methu rhoi'r newidiadau ar waith.",
  "p.template_sync.apply_refused":
    "Gwrthododd y gwasanaeth y newidiadau: efallai fod y templed wedi newid yn y cyfamser. Darllenwch y newidiadau eto.",
  "p.template_sync.plans_h": "Cynlluniau a wnaed ohono",
  "p.template_sync.plans_none":
    "Ni wnaed unrhyw gynllun y gallwch ei ddarllen ohono.",
  "p.template_sync.plans_row": "fersiwn {synced} o {version}",
  "p.template_sync.waiting": "newidiadau'n aros: {n}",
  "p.template_sync.plan_up_to_date": "yn gyfredol",
  "p.template_sync.open_changes": "Gweld y newidiadau",
  "p.template_sync.could_not_load_plans":
    "Methu llwytho'r cynlluniau a wnaed ohono.",
  "p.template_sync.revise_h": "Ei ddiwygio o gynllun",
  "p.template_sync.revise_says":
    "Mae tasgau'r goeden gynlluniau a ddewiswyd yn dod yn fersiwn nesaf y templed. Rhaid i'r goeden gadw siâp y templed: yr un cynlluniau yn yr un lleoedd, gyda chynlluniau newydd ar y diwedd yn unig. Nid yw cynlluniau a wnaed o'r templed yn cael eu newid; mae pob un yn gweld y gwahaniaeth ar ei dudalen Newidiadau'r templed.",
  "p.template_sync.revise_plan": "Coeden gynlluniau",
  "p.template_sync.revise_choose": "Dewiswch gynllun",
  "p.template_sync.revise": "Diwygio'r templed",
  "p.template_sync.revise_ask":
    "Gwneud tasgau “{name}” yn fersiwn nesaf “{template}”?",
  "p.template_sync.revised": "Bellach yn fersiwn {version}.",
  "p.template_sync.revised_omitted":
    "Gadawyd allan gynlluniau yn y goeden na allwch eu darllen: {n}.",
  "p.template_sync.revise_shape":
    "Nid oes gan y goeden gynlluniau siâp y templed mwyach: gall diwygiad newid tasgau ac ychwanegu cynlluniau ar y diwedd, nid symud nac ailenwi cynlluniau.",
  "p.template_sync.could_not_revise": "Methu diwygio'r templed.",
  "p.template_sync.revise_pick": "Dewiswch y goeden gynlluniau yn gyntaf.",
  "p.mspdi_batch.title": "Mewnforio sawl ffeil MS Project",
  "p.mspdi_batch.title_ppm": "Mewnforio sawl ffeil MS Project — PPM",
  "p.mspdi_batch.intro":
    "Dewch â hyd at ddeg ffeil MS Project (MSPDI XML) i mewn ar unwaith. Mae pob un yn mynd i gynllun a ddewiswch neu i gynllun newydd. Rhagolwg nad yw'n ysgrifennu dim yw'r cam cyntaf bob amser; mae'r un botwm wedyn yn mewnforio.",
  "p.mspdi_batch.files": "Ffeiliau (MS Project XML, hyd at ddeg)",
  "p.mspdi_batch.too_many": "Dewiswch ddim mwy na deg ffeil.",
  "p.mspdi_batch.none_chosen": "Dewiswch o leiaf un ffeil yn gyntaf.",
  "p.mspdi_batch.target": "I mewn i",
  "p.mspdi_batch.target_new": "gynllun newydd",
  "p.mspdi_batch.target_existing": "gynllun sy'n bodoli",
  "p.mspdi_batch.new_name":
    "Enw'r cynllun newydd (dewisol: enw'r prosiect yn y ffeil)",
  "p.mspdi_batch.existing_plan": "Cynllun",
  "p.mspdi_batch.choose_plan": "Dewiswch gynllun",
  "p.mspdi_batch.choose_plan_first":
    "Dewiswch y cynllun ar gyfer “{file}” yn gyntaf.",
  "p.mspdi_batch.parent": "Rhoi cynlluniau newydd o dan (dewisol)",
  "p.mspdi_batch.no_parent": "dim cynllun",
  "p.mspdi_batch.preview": "Rhagweld y mewnforio",
  "p.mspdi_batch.import": "Mewnforio",
  "p.mspdi_batch.import_ask":
    "Mewnforio'r ffeiliau nawr? Mae cynlluniau'n cael eu creu a thasgau'n cael eu hysgrifennu fel y'u rhagwelwyd. Nid un trafodiad yw hwn: mae prosiect sy'n methu yn atal y gweddill, ac mae cynlluniau a grëwyd eisoes yn aros.",
  "p.mspdi_batch.start_over": "Dewis ffeiliau eraill",
  "p.mspdi_batch.result_preview_h": "Rhagolwg",
  "p.mspdi_batch.result_done_h": "Wedi'u mewnforio",
  "p.mspdi_batch.outcome_would_import": "byddai'n cael ei fewnforio",
  "p.mspdi_batch.outcome_imported": "wedi'i fewnforio",
  "p.mspdi_batch.outcome_failed": "wedi methu",
  "p.mspdi_batch.outcome_not_attempted": "heb ei geisio",
  "p.mspdi_batch.outcome_unknown": "canlyniad anhysbys",
  "p.mspdi_batch.new_plan_note": "byddai cynllun newydd yn cael ei wneud",
  "p.mspdi_batch.plan_created": "gwnaed cynllun newydd",
  "p.mspdi_batch.failed_note":
    "Methodd y prosiect hwn, felly ni roddwyd cynnig ar y rhai ar ei ôl. Trwsiwch y ffeil a mewnforiwch eto: mae cynlluniau sy'n bodoli yn cael eu diweddaru, nid eu dyblygu.",
  "p.mspdi_batch.pool_h": "Pobl ac adnoddau yn y ffeiliau",
  "p.mspdi_batch.pool_note":
    "Rhestrir adnoddau unwaith ar draws yr holl ffeiliau, gyda faint o aseiniadau sydd gan bob un. Nid ydynt yn cael eu paru â phobl: nid yw enw'n hunaniaeth.",
  "p.mspdi_batch.pool_row": "{name} — aseiniadau: {assignments}",
  "p.mspdi_batch.links_h": "Cysylltiadau rhwng y ffeiliau",
  "p.mspdi_batch.links_would":
    "Cysylltiadau rhwng y ffeiliau a fyddai'n cael eu gwneud: {n}.",
  "p.mspdi_batch.links_made": "Cysylltiadau a wnaed: {n}; eisoes yno: {m}.",
  "p.mspdi_batch.links_unresolved":
    "Cysylltiadau sy'n pwyntio y tu allan i'r ffeiliau neu at dasg goll, heb eu gwneud: {n}.",
  "p.mspdi_batch.not_finished":
    "Cadwyd y prosiectau, ond ni wnaed y cysylltiadau rhwng y ffeiliau. Mewnforiwch eto i orffen: mae cynlluniau sy'n bodoli yn cael eu diweddaru, nid eu dyblygu.",
  "p.mspdi_batch.links_after_failure":
    "Ni wnaed cysylltiadau rhwng y ffeiliau, oherwydd methodd prosiect.",
  "p.mspdi_batch.not_offered":
    "Nas cynigir yma: mapio meysydd personol y ffeiliau, paru adnoddau â phobl a mewnforio eu cyfraddau.",
  "p.mspdi_batch.could_not": "Ni weithiodd y mewnforio.",
  "p.mspdi_batch.refused":
    "Gwrthododd y gwasanaeth y ffeiliau: nid yw un yn MS Project XML, mae'n rhy fawr, neu mae'n enwi cynllun na allwch ei weld.",
  "p.mspdi_batch.link_from_jobs": "Mewnforio sawl ffeil MS Project",
  "p.mspdi_batch.read_failed": "Methu darllen “{file}”.",
  "p.components.link": "Cydrannau",
  "p.components.title": "Cydrannau",
  "p.components.title_ppm": "Cydrannau — PPM",
  "p.components.intro":
    "Mae cydrannau'n grwpio tasgau cynllun yn ôl rhan o'r gwaith, er enghraifft yr API neu'r ap symudol. Mae tasg yn perthyn i un ar y mwyaf. Mae pob tasg yn cael ei chyfrif: rhestrir y rhai nad ydynt mewn unrhyw gydran fel heb eu neilltuo.",
  "p.components.loading": "Wrthi'n llwytho…",
  "p.components.could_not_load": "Methu llwytho'r cydrannau.",
  "p.components.none": "Nid oes gan y cynllun hwn gydrannau eto.",
  "p.components.unassigned": "Heb eu neilltuo",
  "p.components.counts": "{open} ar agor, {done} wedi'u gwneud, {total} i gyd",
  "p.components.lead": "Arweinydd: {lead}",
  "p.components.no_lead": "dim arweinydd",
  "p.components.edit": "Newid",
  "p.components.save": "Cadw",
  "p.components.cancel": "Canslo",
  "p.components.remove": "Dileu",
  "p.components.remove_ask":
    "Dileu'r gydran “{name}”? Nid oes tasg yn perthyn iddi, felly nid oes dim arall yn newid.",
  "p.components.in_use":
    "Mae tasgau'n dal i berthyn iddi: {n}. Symudwch nhw i gydran arall cyn ei dileu.",
  "p.components.in_use_refused":
    "Mae tasgau'n dal i berthyn i'r gydran hon. Symudwch nhw i un arall yn gyntaf.",
  "p.components.add_h": "Ychwanegu cydran",
  "p.components.name": "Enw (hyd at 120 nod)",
  "p.components.lead_field":
    "Arweinydd (dewisol: cyfeirnod person: neu worker:)",
  "p.components.add": "Ychwanegu'r gydran",
  "p.components.name_required": "Mae angen enw.",
  "p.components.name_too_long": "Mae'r enw dros 120 nod.",
  "p.components.lead_bad":
    "Rhaid i'r arweinydd fod yn gyfeirnod person: neu worker:.",
  "p.components.taken": "Mae cydran gyda'r enw hwn eisoes yn y cynllun.",
  "p.components.too_many": "Mae cynllun yn dal 200 o gydrannau ar y mwyaf.",
  "p.components.could_not_save": "Methu cadw'r gydran.",
  "p.components.could_not_remove": "Methu dileu'r gydran.",
  "p.components.removed": "Dilëwyd “{name}”.",
  "p.components.saved": "Cadwyd “{name}”.",
  "p.components.added": "Ychwanegwyd “{name}”.",
  "p.resource_roles.heading": "Prif rolau pobl",
  "p.resource_roles.says":
    "Prif rôl person sy'n penderfynu pa res uchod sy'n cyfrif ei gapasiti a ddatganwyd fel cyflenwad. Mae gosod un yn gofyn am rôl rheolwr adnoddau neu weinyddwr; dim ond ei rôl ei hun y mae unrhyw un arall yn ei gweld.",
  "p.resource_roles.none": "Nid oes gan neb brif rôl eto.",
  "p.resource_roles.person": "Person (cyfeirnod person: neu worker:)",
  "p.resource_roles.role":
    "Rôl (hyd at 60 nod; mae gadael yn wag yn ei chlirio)",
  "p.resource_roles.set": "Gosod y rôl",
  "p.resource_roles.form": "Gosod prif rôl person",
  "p.resource_roles.person_bad":
    "Rhaid i'r person fod yn gyfeirnod person: neu worker:.",
  "p.resource_roles.role_too_long": "Mae'r rôl dros 60 nod.",
  "p.resource_roles.forbidden":
    "Mae gosod rôl yn gofyn am rôl rheolwr adnoddau neu weinyddwr.",
  "p.resource_roles.could_not_load": "Methu llwytho'r rolau.",
  "p.resource_roles.could_not_set": "Methu gosod y rôl.",
  "p.resource_roles.set_ok": "Mae gan {person} y brif rôl “{role}” bellach.",
  "p.resource_roles.cleared_ok": "Nid oes gan {person} brif rôl mwyach.",
  "p.goals.link": "Nodau",
  "p.goals.title": "Nodau",
  "p.goals.title_ppm": "Nodau — PPM",
  "p.goals.intro":
    "Yr hyn y mae'r cynllun hwn yn bwriadu ei gyflawni, mewn trefn. Caiff nod ei adnabod wrth ei le yn y rhestr, felly gwrthodir newid os newidiodd rhywun arall y nodau ar ôl i'r dudalen hon eu darllen.",
  "p.goals.loading": "Wrthi'n llwytho'r nodau…",
  "p.goals.could_not_load": "Methu llwytho'r nodau.",
  "p.goals.none": "Nid oes gan y cynllun hwn nodau eto.",
  "p.goals.target": "Dyddiad targed: {date}",
  "p.goals.status": "Statws: {status}",
  "p.goals.st.NotStarted": "Heb ddechrau",
  "p.goals.st.InProgress": "Ar y gweill",
  "p.goals.st.Achieved": "Wedi'i gyflawni",
  "p.goals.st.Missed": "Wedi'i fethu",
  "p.goals.edit": "Newid",
  "p.goals.save": "Cadw'r nod",
  "p.goals.cancel": "Canslo",
  "p.goals.remove": "Tynnu",
  "p.goals.remove_ask":
    "Tynnu'r nod “{title}”? Mae'r nodau ar ei ôl yn symud i fyny un lle.",
  "p.goals.add_h": "Ychwanegu nod",
  "p.goals.title_field": "Teitl (hyd at 512 nod)",
  "p.goals.description_field": "Disgrifiad (dewisol)",
  "p.goals.target_field": "Dyddiad targed (dewisol)",
  "p.goals.status_field": "Cyflwr",
  "p.goals.status_none": "Dim statws",
  "p.goals.status_custom": "Statws arall, wedi'i enwi isod",
  "p.goals.custom_field": "Enw'r statws",
  "p.goals.add": "Ychwanegu'r nod",
  "p.goals.title_required": "Mae angen teitl.",
  "p.goals.title_too_long": "Mae'r teitl dros 512 nod.",
  "p.goals.date_bad": "Rhaid i'r dyddiad targed fod yn ddiwrnod go iawn.",
  "p.goals.custom_required": "Enwch y statws, neu dewiswch un arall.",
  "p.goals.full": "Mae cynllun yn dal 256 o nodau ar y mwyaf.",
  "p.goals.changed":
    "Newidiodd y nodau ar ôl i'r dudalen hon eu darllen, felly ni chadwyd dim. Maen nhw wedi'u darllen eto: gwiriwch nhw, yna rhowch gynnig arall arni.",
  "p.goals.gone":
    "Nid yw'r nod hwnnw yno mwyach. Mae'r nodau wedi'u darllen eto.",
  "p.goals.could_not_save": "Methu cadw'r nod.",
  "p.goals.could_not_remove": "Methu tynnu'r nod.",
  "p.goals.added": "Ychwanegwyd “{title}”.",
  "p.goals.saved": "Cadwyd “{title}”.",
  "p.goals.removed": "Tynnwyd “{title}”.",
  "p.custom_fields.title": "Meysydd personol",
  "p.custom_fields.title_ppm": "Meysydd personol — PPM",
  "p.custom_fields.intro":
    "Meysydd y mae gweinyddwr yn eu hychwanegu at bob cynllun neu dasg, pob un â math y gwirir ei werthoedd yn ei erbyn. Mae'r gwerthoedd yn byw ar wahân i'r cynllun, felly nid ydynt byth yn effeithio ar baru.",
  "p.custom_fields.loading": "Wrthi'n llwytho'r meysydd personol…",
  "p.custom_fields.could_not_load": "Methu llwytho'r meysydd personol.",
  "p.custom_fields.for.plan": "Meysydd ar gynlluniau",
  "p.custom_fields.for.task": "Meysydd ar dasgau",
  "p.custom_fields.none": "Dim wedi'u datgan eto.",
  "p.custom_fields.type.text": "Testun",
  "p.custom_fields.type.date": "Dyddiad",
  "p.custom_fields.type.bool": "Ie neu na",
  "p.custom_fields.type.integer": "Rhif cyfan",
  "p.custom_fields.type.list": "Un dewis o restr",
  "p.custom_fields.type.multi_list": "Sawl dewis o restr",
  "p.custom_fields.is_required": "gofynnol",
  "p.custom_fields.kinds_only": "dim ond ar gyfer cynlluniau o fath: {kinds}",
  "p.custom_fields.choices": "dewisiadau: {options}",
  "p.custom_fields.withdraw": "Tynnu'n ôl",
  "p.custom_fields.withdraw_ask":
    "Tynnu'r maes “{label}” yn ôl? Mae gwerthoedd sydd eisoes wedi'u storio yn dal yn ddarllenadwy, wedi'u nodi fel rhai a dynnwyd yn ôl, ac ni ellir gosod rhai newydd.",
  "p.custom_fields.withdrawn": "Tynnwyd “{label}” yn ôl.",
  "p.custom_fields.could_not_withdraw": "Methu tynnu'r maes yn ôl.",
  "p.custom_fields.declare_h": "Datgan maes",
  "p.custom_fields.key_field":
    "Allwedd (llythrennau bach, digidau a thanlinellau, yn dechrau â llythyren)",
  "p.custom_fields.label_field": "Label (hyd at 100 nod)",
  "p.custom_fields.type_field": "Math o werth",
  "p.custom_fields.applies_field": "Yn berthnasol i",
  "p.custom_fields.applies.plan": "Cynlluniau",
  "p.custom_fields.applies.task": "Tasgau",
  "p.custom_fields.kinds_field":
    "Dim ond ar gyfer y mathau hyn o gynllun (dewisol, wedi'u gwahanu gan atalnodau)",
  "p.custom_fields.options_field":
    "Dewisiadau, un i bob llinell (hyd at 100, pob un hyd at 100 nod)",
  "p.custom_fields.required_field": "Rhaid i bob cynllun neu dasg gael gwerth",
  "p.custom_fields.declare": "Datgan y maes",
  "p.custom_fields.key_bad":
    "Rhaid i'r allwedd fod yn llythrennau bach, digidau a thanlinellau, dechrau â llythyren, a bod yn 100 nod ar y mwyaf.",
  "p.custom_fields.label_bad": "Mae angen label, 100 nod ar y mwyaf.",
  "p.custom_fields.options_none": "Mae angen o leiaf un dewis ar faes rhestr.",
  "p.custom_fields.options_long":
    "Mae rhestr yn dal 100 dewis ar y mwyaf, pob un yn 100 nod ar y mwyaf.",
  "p.custom_fields.options_twice":
    "Dim ond unwaith y caiff pob dewis ymddangos.",
  "p.custom_fields.key_taken":
    "Mae maes gyda'r allwedd hon eisoes yn bodoli ar gyfer y math hwnnw o bwnc.",
  "p.custom_fields.could_not_declare": "Methu datgan y maes.",
  "p.custom_fields.declared": "Datganwyd “{label}”.",
  "p.custom_fields.search_h": "Dod o hyd yn ôl gwerth maes",
  "p.custom_fields.field_field": "Maes",
  "p.custom_fields.choose": "Dewiswch…",
  "p.custom_fields.value_field": "Gwerth",
  "p.custom_fields.yes": "Ie",
  "p.custom_fields.no": "Na",
  "p.custom_fields.search": "Chwilio",
  "p.custom_fields.found.plan": "Cynlluniau cyfatebol y gallwch eu gweld: {n}",
  "p.custom_fields.found.task": "Tasgau cyfatebol y gallwch eu gweld: {n}",
  "p.custom_fields.truncated":
    "Mae mwy na 5,000 o werthoedd wedi'u storio ar gyfer y maes hwn; dim ond y 5,000 cyntaf a archwiliwyd.",
  "p.custom_fields.field_required": "Dewiswch faes.",
  "p.custom_fields.value_required": "Rhowch werth i chwilio amdano.",
  "p.custom_fields.value_integer": "Rhaid i'r gwerth fod yn rhif cyfan.",
  "p.custom_fields.value_date": "Rhaid i'r gwerth fod yn ddiwrnod go iawn.",
  "p.custom_fields.could_not_search": "Methu chwilio'r maes.",
  "p.custom_fields.link": "Meysydd personol",
  "p.custom_fields.values_title": "Meysydd personol y cynllun hwn",
  "p.custom_fields.values_title_ppm": "Meysydd personol y cynllun — PPM",
  "p.custom_fields.values_intro":
    "Gwerthoedd y meysydd a ddatganodd gweinyddwr ar gyfer cynlluniau o'r math hwn. Mae cadw'n anfon dim ond yr hyn a newidiodd; os yw un gwerth yn anghywir, ni chedwir dim.",
  "p.custom_fields.values_could_not_load":
    "Methu llwytho meysydd personol y cynllun hwn.",
  "p.custom_fields.values_missing": "Meysydd gofynnol heb werth eto: {fields}",
  "p.custom_fields.values_none":
    "Nid oes maes personol yn berthnasol i fath y cynllun hwn eto. Caiff meysydd eu datgan ar y dudalen",
  "p.custom_fields.values_h": "Gwerthoedd",
  "p.custom_fields.values_required_label": "{label} (gofynnol)",
  "p.custom_fields.values_unset": "Dim gwerth",
  "p.custom_fields.values_save": "Cadw'r gwerthoedd",
  "p.custom_fields.values_unchanged":
    "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.custom_fields.values_saved": "Cadwyd y gwerthoedd.",
  "p.custom_fields.values_could_not_save": "Methu cadw'r gwerthoedd.",
  "p.custom_fields.values_withdrawn_h":
    "Gwerthoedd meysydd a dynnwyd yn ôl (darllen yn unig)",
  "p.custom_fields.v_integer": "{label}: rhaid i'r gwerth fod yn rhif cyfan.",
  "p.custom_fields.v_date":
    "{label}: rhaid i'r gwerth fod yn ddiwrnod go iawn.",
  "p.custom_fields.v_choice": "{label}: dewiswch un o ddewisiadau'r maes.",
  "p.custom_fields.v_too_long": "{label}: mae'r testun dros 1,000 nod.",
  "p.custom_fields.v_required":
    "Mae {label} yn ofynnol ac ni ellir ei adael yn wag.",
  "p.onboarding_templates.title": "Templedi rhestrau gwirio",
  "p.onboarding_templates.title_ppm": "Templedi rhestrau gwirio — PPM",
  "p.onboarding_templates.intro":
    "Y rhestr wirio y mae pob achos ymuno neu adael yn dechrau ohoni, gyda phryd mae pob eitem yn ddyledus o'r dyddiad y daw i rym. Mae achos sydd eisoes wedi dechrau yn cadw ei eitemau.",
  "p.onboarding_templates.loading": "Wrthi'n llwytho'r rhestrau gwirio…",
  "p.onboarding_templates.could_not_load": "Methu llwytho'r rhestrau gwirio.",
  "p.onboarding_templates.is_custom":
    "Mae gan y math hwn ei restr wirio ei hun.",
  "p.onboarding_templates.is_builtin":
    "Mae'r math hwn yn defnyddio'r rhestr wirio adeiledig; eitemau'r gwasanaeth yw ei heitemau, yn Saesneg.",
  "p.onboarding_templates.before": "diwrnodau cyn y dyddiad: {n}",
  "p.onboarding_templates.after": "diwrnodau ar ôl y dyddiad: {n}",
  "p.onboarding_templates.on_the_day": "ar y dyddiad",
  "p.onboarding_templates.edit": "Newid",
  "p.onboarding_templates.reset": "Mynd yn ôl i'r rhestr wirio adeiledig",
  "p.onboarding_templates.reset_ask":
    "Mynd yn ôl i'r rhestr wirio adeiledig ar gyfer “{kind}”? Caiff yr un bersonol ei dileu; mae achosion sydd eisoes wedi dechrau yn cadw eu heitemau.",
  "p.onboarding_templates.reset_done":
    "Mae “{kind}” yn defnyddio'r rhestr wirio adeiledig eto.",
  "p.onboarding_templates.could_not_reset":
    "Methu mynd yn ôl i'r rhestr wirio adeiledig.",
  "p.onboarding_templates.item_title":
    "Eitem {n}: beth i'w wneud (hyd at 200 nod)",
  "p.onboarding_templates.item_offset":
    "Eitem {n}: diwrnodau o'r dyddiad (−365 i 365; mae negatif yn golygu cyn)",
  "p.onboarding_templates.up": "Symud eitem {n} i fyny",
  "p.onboarding_templates.down": "Symud eitem {n} i lawr",
  "p.onboarding_templates.remove": "Tynnu eitem {n}",
  "p.onboarding_templates.add": "Ychwanegu eitem",
  "p.onboarding_templates.save": "Cadw'r rhestr wirio",
  "p.onboarding_templates.cancel": "Canslo",
  "p.onboarding_templates.count_bad":
    "Mae gan restr wirio rhwng 1 a {max} eitem.",
  "p.onboarding_templates.title_bad":
    "Eitem {n}: mae angen teitl, hyd at 200 nod.",
  "p.onboarding_templates.offset_bad":
    "Eitem {n}: rhaid i'r diwrnodau fod yn rhif cyfan o −365 i 365.",
  "p.onboarding_templates.saved": "Cadwyd y rhestr wirio ar gyfer “{kind}”.",
  "p.onboarding_templates.could_not_save": "Methu cadw'r rhestr wirio.",
  "p.onboarding_templates.forbidden":
    "Mae newid rhestr wirio yn gofyn am y caniatâd i reoli pobl.",
  "p.frameworks.version_n": "Fersiwn {n}",
  "p.frameworks.behind":
    "Mae'r cynllun hwn yn dilyn fersiwn {from}; y fersiwn diweddaraf yw {to}.",
  "p.frameworks.move": "Symud i fersiwn {n}",
  "p.frameworks.move_ask":
    "Symud y cynllun hwn i fersiwn {to} o “{name}”? Mae'n dilyn fersiwn {from} nawr; bydd y testun diweddaraf wedyn yn berthnasol iddo.",
  "p.frameworks.moved": "Mae'r cynllun hwn bellach yn dilyn fersiwn {n}.",
  "p.frameworks.behind_inherited":
    "Cynllun uwchlaw'r un hwn sy'n penderfynu pa fersiwn sy'n berthnasol; symudwch ef yno.",
  "p.frameworks.show_versions": "Dangos y fersiynau",
  "p.frameworks.could_not_load_versions": "Methu llwytho'r fersiynau.",
  "p.frameworks.versions_heading": "Fersiynau “{name}”, y diweddaraf yn gyntaf",
  "p.frameworks.plans_following": "cynlluniau sy'n dilyn: {n}",
  "p.frameworks.newest": "diweddaraf",
  "p.frameworks.this_plan": "y cynllun hwn",
  "p.frameworks.pin": "Dilyn fersiwn {n}",
  "p.frameworks.pin_ask":
    "Gwneud i'r cynllun hwn ddilyn fersiwn {n} o “{name}”? Mae'n cadw'r fersiwn honno nes ei symud.",
  "p.frameworks.pinned": "Mae'r cynllun hwn bellach yn dilyn fersiwn {n}.",
  "p.processes.not_yours":
    "Dim ond y person a ddiffiniodd y broses hon, neu weinyddwr, all ei newid neu ei hymddeol.",
  "p.processes.unchanged": "Ni newidiodd dim, felly ni wnaed fersiwn.",
  "p.processes.changed":
    "Cadwyd “{name}” fel fersiwn {v}; mae rhediadau sydd eisoes ar waith yn cadw eu fersiwn.",
  "p.processes.retire_ask":
    "Ymddeol “{name}”? Ni all rhediad newydd ohoni ddechrau; mae rhediadau sydd eisoes ar waith yn parhau.",
  "p.processes.retired": "Ymddeolwyd “{name}”.",
  "p.processes.edit": "Newid “{name}”",
  "p.processes.retire": "Ymddeol “{name}”",
  "p.processes.edit_heading": "Newid “{name}” (fersiwn {v} nawr)",
  "p.processes.edit_note":
    "Mae cadw yn gwneud fersiwn newydd; mae rhediadau sydd eisoes ar waith yn cadw'r fersiwn y dechreuon nhw â hi.",
  "p.processes.save_version": "Cadw fel fersiwn newydd",
  "p.processes.cancel_edit": "Canslo",
  "p.processes.versions": "Fersiynau, y diweddaraf yn gyntaf",
  "p.processes.current": "cyfredol",
  "p.announcements.title_bad": "Mae angen teitl, hyd at 120 nod.",
  "p.announcements.body_bad": "Mae angen neges, hyd at 4,000 nod.",
  "p.announcements.time_bad": "Methu darllen amser; dewiswch ef eto.",
  "p.announcements.expires_bad":
    "Rhaid i'r dyddiad dod i ben ddod ar ôl yr amser cyhoeddi.",
  "p.announcements.saved": "Cadwyd “{title}”.",
  "p.announcements.could_not_save": "Methu cadw'r cyhoeddiad.",
  "p.announcements.change_h": "Newid “{title}”",
  "p.announcements.change": "Newid",
  "p.announcements.publish_at": "Cyhoeddwyd o",
  "p.announcements.save": "Cadw'r newidiadau",
  "p.announcements.cancel": "Canslo",
  "p.approvals.title": "Cymeradwyaethau",
  "p.approvals.title_ppm": "Cymeradwyaethau — PPM",
  "p.approvals.intro":
    "Gofyn i un person gymeradwyo cynllun, tasg neu bwnc arall, y tu allan i unrhyw broses gymeradwyo. Mae penderfyniad yn derfynol, ac mae gwrthod yn dweud pam.",
  "p.approvals.loading": "Wrthi'n llwytho'r cymeradwyaethau…",
  "p.approvals.could_not_load": "Methu llwytho'r cymeradwyaethau.",
  "p.approvals.waiting_h": "Yn aros amdanoch chi",
  "p.approvals.waiting_none": "Does dim yn aros amdanoch chi.",
  "p.approvals.asked_by": "Gofynnwyd gan {who} ar {at}",
  "p.approvals.comment_field": "Sylw (gofynnol i wrthod; hyd at 2,000 nod)",
  "p.approvals.approve": "Cymeradwyo",
  "p.approvals.reject": "Gwrthod",
  "p.approvals.approved_done": "Cofnodwyd eich cymeradwyaeth.",
  "p.approvals.rejected_done": "Cofnodwyd eich gwrthodiad.",
  "p.approvals.asked_h": "Yr hyn y gofynnoch amdano",
  "p.approvals.asked_none": "Nid ydych wedi gofyn i neb eto.",
  "p.approvals.asked_of": "Gofynnwyd i {approver}",
  "p.approvals.their_comment": "Eu sylw: {comment}",
  "p.approvals.from_process":
    "Wedi'i godi gan broses gymeradwyo: canslwch ei rhediad i'w atal.",
  "p.approvals.withdraw": "Tynnu'n ôl",
  "p.approvals.withdraw_ask":
    "Tynnu'r cais hwn yn ôl? Ni all y person y gofynnwyd iddo ei benderfynu mwyach.",
  "p.approvals.withdrawn_done": "Tynnwyd y cais yn ôl.",
  "p.approvals.ask_h": "Gofyn am gymeradwyaeth",
  "p.approvals.subject_kind_field": "Am beth mae",
  "p.approvals.subject_field": "Ei ddynodydd (UUID)",
  "p.approvals.approver_field": "Pwy a ofynnir (person: neu worker: ac UUID)",
  "p.approvals.message_field": "Nodyn iddynt (dewisol)",
  "p.approvals.ask": "Gofyn am y gymeradwyaeth",
  "p.approvals.asked_done": "Gofynnwyd i {approver} gymeradwyo.",
  "p.approvals.subject_bad": "Rhaid i ddynodydd y pwnc fod yn UUID.",
  "p.approvals.approver_bad":
    "Rhaid i'r person a ofynnir fod yn person: neu worker: ac yna UUID.",
  "p.approvals.text_long": "Mae nodyn neu sylw yn 2,000 nod ar y mwyaf.",
  "p.approvals.why_required":
    "Rhaid i wrthodiad ddweud pam: ysgrifennwch sylw.",
  "p.approvals.already_settled":
    "Penderfynwyd neu tynnwyd y cais hwn yn ôl eisoes, ac mae penderfyniad yn derfynol. Darllenwyd y rhestrau eto.",
  "p.approvals.not_found":
    "Nid yw'r pwnc neu'r cais hwnnw yno, neu ni chewch ei ddarllen.",
  "p.approvals.not_approver":
    "Dim ond y person y gofynnwyd iddo all benderfynu'r cais hwn.",
  "p.approvals.not_requester":
    "Dim ond y person a ofynnodd all dynnu'r cais hwn yn ôl.",
  "p.approvals.could_not_request": "Methu gofyn am y gymeradwyaeth.",
  "p.approvals.could_not_decide": "Methu cofnodi'r penderfyniad.",
  "p.approvals.could_not_withdraw": "Methu tynnu'r cais yn ôl.",
  "p.approvals.status.pending": "Yn aros",
  "p.approvals.status.approved": "Cymeradwywyd",
  "p.approvals.status.rejected": "Gwrthodwyd",
  "p.approvals.status.withdrawn": "Tynnwyd yn ôl",
  "p.approvals.kind.plan": "Cynllun",
  "p.approvals.kind.task": "Tasg",
  "p.approvals.kind.risk": "Risg",
  "p.approvals.kind.proposal": "Cynnig",
  "p.approvals.kind.idea": "Syniad",
  "p.approvals.kind.canvas_item": "Eitem cynfas",
  "p.approvals.kind.budget_line": "Llinell gyllideb",
  "p.approvals.kind.scenario": "Senario",
  "p.approvals.kind.document_version": "Fersiwn dogfen",
  "p.custom_fields.task_values_none":
    "Nid oes maes personol wedi'i ddatgan ar gyfer tasgau eto. Caiff meysydd eu datgan ar y dudalen",
  "p.custom_fields.task_values_could_not_load":
    "Methu llwytho meysydd personol y dasg hon.",
  "p.product_roadmap.title": "Map ffordd y cynnyrch",
  "p.product_roadmap.title_ppm": "Map ffordd y cynnyrch — PPM",
  "p.product_roadmap.intro":
    "Beth mae'r cynnyrch hwn yn ei wneud nawr, nesaf ac yn nes ymlaen, fel y mae ei fap ffordd cyhoeddus yn ei ddangos. Mae map ffordd yn perthyn i gynllun o fath Product.",
  "p.product_roadmap.loading": "Wrthi'n llwytho'r map ffordd…",
  "p.product_roadmap.could_not_load": "Methu llwytho'r map ffordd.",
  "p.product_roadmap.not_product":
    "Dim ond cynllun o fath Product sydd â map ffordd cyhoeddus. Newidiwch fath y cynllun i wneud un.",
  "p.product_roadmap.state_h": "Ei gyflwr",
  "p.product_roadmap.published": "Wedi'i gyhoeddi",
  "p.product_roadmap.not_published": "Heb ei gyhoeddi",
  "p.product_roadmap.fresh.fresh": "Ffres",
  "p.product_roadmap.fresh.stale": "Hen: angen adolygiad",
  "p.product_roadmap.fresh.unknown": "Heb ei adolygu erioed",
  "p.product_roadmap.reviewed_on": "adolygwyd ddiwethaf {date}",
  "p.product_roadmap.stale_rule":
    "Mae map ffordd yn hen {days} diwrnod ar ôl ei adolygiad diwethaf.",
  "p.product_roadmap.mark_reviewed": "Nodi ei fod wedi'i adolygu heddiw",
  "p.product_roadmap.reviewed_done": "Nodwyd ei fod wedi'i adolygu heddiw.",
  "p.product_roadmap.own_h": "Y map ffordd",
  "p.product_roadmap.make_h": "Gwneud y map ffordd",
  "p.product_roadmap.f_title": "Teitl (hyd at 200 nod)",
  "p.product_roadmap.f_slug":
    "Cyfeiriad (llythrennau bach, digidau a chysylltnodau sengl, hyd at 64)",
  "p.product_roadmap.f_slug_new":
    "Cyfeiriad (dewisol; caiff ei wneud o'r teitl os yw'n wag)",
  "p.product_roadmap.f_vision": "Gweledigaeth (dewisol, hyd at 2,000 nod)",
  "p.product_roadmap.f_service":
    "Beth yw'r cynnyrch, i rywun newydd iddo (dewisol, hyd at 2,000 nod)",
  "p.product_roadmap.save": "Cadw'r map ffordd",
  "p.product_roadmap.make": "Gwneud y map ffordd nawr",
  "p.product_roadmap.made": "Gwnaed y map ffordd.",
  "p.product_roadmap.saved": "Cadwyd y map ffordd.",
  "p.product_roadmap.unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.product_roadmap.items_h": "Eitemau",
  "p.product_roadmap.no_items": "Dim eitemau eto.",
  "p.product_roadmap.placement.recently_delivered": "Cyflwynwyd yn ddiweddar",
  "p.product_roadmap.placement.now": "Nawr",
  "p.product_roadmap.placement.next": "Nesaf",
  "p.product_roadmap.placement.later": "Yn nes ymlaen",
  "p.product_roadmap.placement.delivered_this_year": "Cyflwynwyd eleni",
  "p.product_roadmap.placement.not_doing": "Ddim yn ei wneud",
  "p.product_roadmap.placement.none": "Heb ei leoli",
  "p.product_roadmap.phase_is": "Cam: {phase}",
  "p.product_roadmap.tags_are": "Tagiau: {tags}",
  "p.product_roadmap.outcome_is": "Canlyniad disgwyliedig: {outcome}",
  "p.product_roadmap.change_item": "Newid “{title}”",
  "p.product_roadmap.save_item": "Cadw'r eitem",
  "p.product_roadmap.cancel": "Canslo",
  "p.product_roadmap.change": "Newid",
  "p.product_roadmap.up": "I fyny",
  "p.product_roadmap.down": "I lawr",
  "p.product_roadmap.move_to": "Symud i",
  "p.product_roadmap.move": "Symud",
  "p.product_roadmap.remove": "Tynnu",
  "p.product_roadmap.remove_ask":
    "Tynnu “{title}” ({id})? Ni roddir ei ddynodydd cyhoeddus i eitem arall byth.",
  "p.product_roadmap.add_h": "Ychwanegu eitem",
  "p.product_roadmap.f_placement": "Ble mae'n mynd",
  "p.product_roadmap.f_description":
    "Beth yw'r gwaith (dewisol, hyd at 2,000 nod)",
  "p.product_roadmap.f_outcome":
    "Beth sy'n newid, ac i bwy (dewisol, hyd at 2,000 nod)",
  "p.product_roadmap.f_phase":
    "Cam, yng ngeiriau'r cynnyrch ei hun (dewisol, hyd at 100 nod)",
  "p.product_roadmap.f_tags":
    "Tagiau, wedi'u gwahanu gan atalnodau (dewisol; hyd at 20, pob un hyd at 50 nod)",
  "p.product_roadmap.add": "Ychwanegu'r eitem",
  "p.product_roadmap.item_added": "Ychwanegwyd “{title}”.",
  "p.product_roadmap.item_saved": "Cadwyd “{title}”.",
  "p.product_roadmap.item_moved": "Symudwyd “{title}” i {placement}.",
  "p.product_roadmap.item_removed": "Tynnwyd “{title}”.",
  "p.product_roadmap.title_bad": "Mae angen teitl, hyd at 200 nod.",
  "p.product_roadmap.slug_bad":
    "Rhaid i'r cyfeiriad fod yn llythrennau bach, digidau a chysylltnodau sengl, hyd at 64 nod.",
  "p.product_roadmap.text_long": "Mae testun yn 2,000 nod ar y mwyaf.",
  "p.product_roadmap.phase_long": "Mae'r cam yn 100 nod ar y mwyaf.",
  "p.product_roadmap.tags_many": "20 tag ar y mwyaf.",
  "p.product_roadmap.tag_long": "Mae tag yn 50 nod ar y mwyaf.",
  "p.product_roadmap.tag_twice": "Dim ond unwaith y caiff pob tag ymddangos.",
  "p.product_roadmap.slug_taken":
    "Mae gan fap ffordd arall y cyfeiriad hwnnw, neu roedd ganddo; dewiswch un arall.",
  "p.product_roadmap.gone":
    "Nid yw'r map ffordd na'r eitem yno mwyach; darllenwyd y dudalen eto.",
  "p.product_roadmap.could_not_save": "Methu cadw'r map ffordd.",
  "p.product_roadmap.could_not_change_item": "Methu newid yr eitem.",
  "p.product_roadmap.publish": "Ei gyhoeddi…",
  "p.product_roadmap.unpublish": "Ei dynnu oddi ar y darllenydd cyhoeddus…",
  "p.product_roadmap.preview_h": "Beth fyddai cyhoeddi yn ei wneud",
  "p.product_roadmap.preview_nothing":
    "Nid yw hyn yn newid dim: mae'r map ffordd eisoes fel y gofynnwyd.",
  "p.product_roadmap.preview_conflicts":
    "Newidiodd rhywun arall y rhain ers i'r dudalen hon eu darllen, felly ni ellir cyhoeddi dim:",
  "p.product_roadmap.preview_problems":
    "Byddai'r gwasanaeth yn gwrthod y set newidiadau hon:",
  "p.product_roadmap.publish_now": "Cyhoeddi'r set newidiadau",
  "p.product_roadmap.published_done": "Cyhoeddwyd y set newidiadau.",
  "p.product_roadmap.conflict_refused":
    "Newidiodd rhywun arall y map ffordd yn y cyfamser, felly ni chyhoeddwyd dim. Darllenwyd y dudalen eto.",
  "p.product_roadmap.change_line": "{field}: o {from} i {to}",
  "p.product_roadmap.item_change_line": "“{title}”, {field}: o {from} i {to}",
  "p.product_roadmap.new_item_line": "Eitem newydd: “{title}”",
  "p.product_roadmap.conflict_gone": "Nid yw “{title}” yno mwyach",
  "p.product_roadmap.yes": "ydy",
  "p.product_roadmap.no": "nac ydy",
  "p.product_roadmap.none": "dim",
  "p.product_roadmap.field.title": "Teitl",
  "p.product_roadmap.field.vision": "Gweledigaeth",
  "p.product_roadmap.field.service_description": "Beth yw'r cynnyrch",
  "p.product_roadmap.field.category_pid": "Categori",
  "p.product_roadmap.field.published":
    "Wedi'i gyhoeddi ar y darllenydd cyhoeddus",
  "p.product_roadmap.field.description": "Disgrifiad",
  "p.product_roadmap.field.expected_outcome": "Canlyniad disgwyliedig",
  "p.product_roadmap.field.phase": "Cam",
  "p.product_roadmap.field.tags": "Tagiau",
  "p.product_roadmap.field.organization_pids": "Sefydliadau",
  "p.product_roadmap.field.details": "Manylion",
  "p.product_roadmap.field.placement": "Lleoliad",
  "p.product_roadmap.field.item": "Yr eitem",
  "p.product_roadmap.could_not_publish": "Methu cyhoeddi'r set newidiadau.",
  "p.product_roadmaps.title": "Mapiau ffordd cynnyrch",
  "p.product_roadmaps.title_ppm": "Mapiau ffordd cynnyrch — PPM",
  "p.product_roadmaps.intro":
    "Pob map ffordd cynnyrch y cewch ei ddarllen, wedi'i gyhoeddi neu beidio, a pha rai sydd angen adolygiad. Agorwch un i'w newid.",
  "p.product_roadmaps.loading": "Wrthi'n llwytho'r mapiau ffordd…",
  "p.product_roadmaps.could_not_load": "Methu llwytho'r mapiau ffordd.",
  "p.product_roadmaps.due_h": "Angen adolygiad",
  "p.product_roadmaps.due_none": "Mae pob map ffordd yn ffres.",
  "p.product_roadmaps.all_h": "Pob map ffordd",
  "p.product_roadmaps.all_none":
    "Dim map ffordd eto. Mae cynllun Product yn gwneud un ar ei dudalen map ffordd ei hun.",
  "p.product_roadmaps.counts":
    "eitemau wedi'u lleoli: {placed}; heb eu lleoli: {unplaced}",
  "p.product_roadmaps.in_family": "teulu: {family}",
  "p.product_roadmaps.families_h": "Teuluoedd cynnyrch",
  "p.product_roadmaps.families_none": "Dim teulu cynnyrch eto.",
  "p.product_roadmaps.products": "cynhyrchion: {n}",
  "p.roadmap_categories.title": "Categorïau mapiau ffordd",
  "p.roadmap_categories.title_ppm": "Categorïau mapiau ffordd — PPM",
  "p.roadmap_categories.intro":
    "Y categorïau y caiff map ffordd cynnyrch ei ffeilio odanynt. Caiff categori ei ddiffinio unwaith, felly mae ailenwi un yn ei ailenwi ar bob map ffordd sy'n ei ddefnyddio.",
  "p.roadmap_categories.back": "Yn ôl i fapiau ffordd y cynhyrchion",
  "p.roadmap_categories.loading": "Wrthi'n llwytho'r categorïau…",
  "p.roadmap_categories.could_not_load": "Methu llwytho'r categorïau.",
  "p.roadmap_categories.none": "Dim categori eto.",
  "p.roadmap_categories.is_retired": "wedi'i ymddeol",
  "p.roadmap_categories.translations_are": "cyfieithiadau: {list}",
  "p.roadmap_categories.change_h": "Newid “{name}”",
  "p.roadmap_categories.f_name": "Enw (hyd at 100 nod)",
  "p.roadmap_categories.f_translations":
    "Ei enw mewn ieithoedd eraill, un i bob llinell: cod iaith, colon, yr enw (cy: Cleifion)",
  "p.roadmap_categories.save": "Cadw'r categori",
  "p.roadmap_categories.cancel": "Canslo",
  "p.roadmap_categories.change": "Newid",
  "p.roadmap_categories.retire": "Ymddeol",
  "p.roadmap_categories.restore": "Adfer",
  "p.roadmap_categories.retire_ask":
    "Ymddeol “{name}”? Ni ellir ei ddewis mwyach; mae map ffordd sydd ag ef yn ei gadw.",
  "p.roadmap_categories.retired": "Ymddeolwyd “{name}”.",
  "p.roadmap_categories.restored": "Adferwyd “{name}”.",
  "p.roadmap_categories.add_h": "Ychwanegu categori",
  "p.roadmap_categories.add": "Ychwanegu'r categori",
  "p.roadmap_categories.added": "Ychwanegwyd “{name}”.",
  "p.roadmap_categories.saved": "Cadwyd “{name}”.",
  "p.roadmap_categories.name_bad": "Mae angen enw, hyd at 100 nod.",
  "p.roadmap_categories.code_bad":
    "Mae pob cyfieithiad yn dechrau â chod iaith fel cy neu zh-cn, yna colon.",
  "p.roadmap_categories.text_bad":
    "Mae pob cyfieithiad yn 1 i 100 nod ar ôl ei golon.",
  "p.roadmap_categories.code_twice":
    "Dim ond unwaith y caiff pob iaith ei rhoi.",
  "p.roadmap_categories.too_many": "50 cyfieithiad ar y mwyaf.",
  "p.roadmap_categories.taken":
    "Mae categori gyda'r enw hwnnw yn bodoli eisoes.",
  "p.roadmap_categories.forbidden":
    "Mae newid y categorïau yn gofyn am weinyddwr.",
  "p.roadmap_categories.could_not_save": "Methu cadw'r categori.",
  "p.product_roadmap.f_category": "Categori (dewisol)",
  "p.product_roadmap.no_category": "Dim categori",
  "p.product_roadmap.manage_categories": "Newid y categorïau",
  "p.roadmap_family.title": "Teulu cynhyrchion",
  "p.roadmap_family.title_ppm": "Teulu cynhyrchion — PPM",
  "p.roadmap_family.intro":
    "Cynllun sy'n dal cynlluniau cynnyrch. Mae ei liw yn nodi ei gynhyrchion ar y mapiau ffordd cyhoeddus; gellir dewis unrhyw liw, a dangosir sut mae'n darllen.",
  "p.roadmap_family.loading": "Wrthi'n llwytho'r teulu…",
  "p.roadmap_family.could_not_load": "Methu llwytho'r teulu.",
  "p.roadmap_family.products": "cynhyrchion yn y teulu: {n}",
  "p.roadmap_family.colour_is": "lliw: {colour}",
  "p.roadmap_family.with_white": "gyda thestun gwyn: {ratio} i 1",
  "p.roadmap_family.with_black": "gyda thestun du: {ratio} i 1",
  "p.roadmap_family.meets_aa": "yn bodloni AA ar gyfer testun corff (4.5 i 1)",
  "p.roadmap_family.below_aa": "yn brin o AA ar gyfer testun corff (4.5 i 1)",
  "p.roadmap_family.better_white": "Mae testun gwyn yn darllen yn well arno.",
  "p.roadmap_family.better_black": "Mae testun du yn darllen yn well arno.",
  "p.roadmap_family.no_colour": "Dim lliw eto.",
  "p.roadmap_family.set_h": "Ei liw a'i enwau",
  "p.roadmap_family.f_colour": "Lliw (# a chwe digid hecsadegol, fel #rrggbb)",
  "p.roadmap_family.f_picker": "Neu ei ddewis",
  "p.roadmap_family.f_translations":
    "Ei enw mewn ieithoedd eraill, un i bob llinell: cod iaith, colon, yr enw (cy: Arian)",
  "p.roadmap_family.save": "Cadw'r lliw",
  "p.roadmap_family.remove": "Tynnu'r lliw",
  "p.roadmap_family.remove_ask":
    "Tynnu'r lliw? Mae ei enwau mewn ieithoedd eraill yn mynd gydag ef.",
  "p.roadmap_family.removed": "Tynnwyd y lliw a'i gyfieithiadau.",
  "p.roadmap_family.saved": "Cadwyd y teulu.",
  "p.roadmap_family.unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.roadmap_family.colour_bad":
    "Mae'r lliw yn # a chwe digid hecsadegol, fel #rrggbb.",
  "p.roadmap_family.could_not_save": "Methu cadw'r teulu.",
  "p.roadmap_family.link": "Teulu cynhyrchion",
  "p.product_roadmap.tr_h": "Cyfieithiadau",
  "p.product_roadmap.tr_intro":
    "Y map ffordd a'i eitemau mewn ieithoedd eraill, maes wrth faes. Caiff cyfieithiad ei nodi pan fo'i ffynhonnell wedi newid ers ei wneud.",
  "p.product_roadmap.tr_lang": "Cod iaith (fel cy neu zh-cn)",
  "p.product_roadmap.tr_lang_review": "{lang} (angen adolygu: {n})",
  "p.product_roadmap.tr_roadmap_h": "Meysydd y map ffordd ei hun",
  "p.product_roadmap.tr_item": "Eitem: {title}",
  "p.product_roadmap.tr_source": "ffynhonnell: {text}",
  "p.product_roadmap.tr_needs_review":
    "newidiodd ei ffynhonnell ers hynny: gwiriwch ef",
  "p.product_roadmap.tr_save": "Cadw'r cyfieithiad",
  "p.product_roadmap.tr_saved": "Cadwyd y cyfieithiad i {lang}.",
  "p.product_roadmap.tr_lang_bad": "Rhowch god iaith fel cy neu zh-cn.",
  "p.product_roadmap.tr_tags_count":
    "{field}: rhowch gymaint o dagiau ag sydd gan y ffynhonnell, wedi'u gwahanu gan atalnodau.",
  "p.product_roadmap.tr_too_long": "{field}: mae'r cyfieithiad yn rhy hir.",
  "p.product_roadmap.tr_tag_long": "{field}: mae tag yn 50 nod ar y mwyaf.",
  "p.organizations.col_short": "Enw byr",
  "p.organizations.col_code": "Cod",
  "p.organizations.name_national": "{name} (cenedlaethol)",
  "p.organizations.names_btn": "Enwau",
  "p.organizations.names_for": "Newid enwau {name}",
  "p.organizations.edit_h": "Enwau {name}",
  "p.organizations.f_name": "Enw (1 i 200 nod)",
  "p.organizations.f_short": "Enw byr (dewisol, hyd at 50 nod)",
  "p.organizations.f_code":
    "Cod (dewisol: llythyren neu ddigid, yna hyd at 19 llythyren, digid neu gysylltnod)",
  "p.organizations.f_national":
    "Cenedlaethol: yr un sefydliad â chwmpas cenedlaethol, a restrir gyntaf",
  "p.organizations.f_translations":
    "Enwau mewn ieithoedd eraill, un i bob llinell fel cod: enw | enw byr (mae'r enw byr yn ddewisol)",
  "p.organizations.save": "Cadw'r enwau",
  "p.organizations.cancel": "Canslo",
  "p.organizations.saved": "Cadwyd enwau {name}.",
  "p.organizations.unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.organizations.taken_409":
    "Mae gan sefydliad arall yr enw neu'r cod hwnnw; dewiswch un arall.",
  "p.organizations.name_bad": "Rhaid i'r enw fod yn 1 i 200 nod.",
  "p.organizations.name_taken": "Mae gan sefydliad arall yr enw hwnnw.",
  "p.organizations.short_bad": "Mae'r enw byr yn 50 nod ar y mwyaf.",
  "p.organizations.code_bad":
    "Mae cod yn llythyren neu ddigid, yna hyd at 19 llythyren, digid neu gysylltnod.",
  "p.organizations.code_taken": "Mae gan sefydliad arall y cod hwnnw.",
  "p.organizations.national_taken":
    "Mae sefydliad arall eisoes yn genedlaethol; tynnwch hynny oddi arno yn gyntaf.",
  "p.organizations.tr_too_many": "Enwau mewn 50 iaith ar y mwyaf.",
  "p.organizations.tr_code_bad":
    "Mae pob llinell yn dechrau â chod iaith fel cy neu zh-cn, yna colon.",
  "p.organizations.tr_name_bad": "Rhaid i enw pob iaith fod yn 1 i 200 nod.",
  "p.organizations.tr_short_bad": "Mae enw byr pob iaith yn 50 nod ar y mwyaf.",
  "p.organizations.tr_code_twice": "Gall pob iaith ymddangos unwaith yn unig.",
  "p.product_roadmap.f_details":
    "Manylion (dewisol: llinell yr un, dau fwlch yn ddyfnach ar gyfer pob lefel, dwy lefel ar y mwyaf)",
  "p.product_roadmap.f_orgs": "Ar gyfer pwy (dewisol)",
  "p.product_roadmap.orgs_are": "Ar gyfer: {orgs}",
  "p.product_roadmap.org_retired": "{name} (wedi'i ymddeol)",
  "p.product_roadmap.detail_long":
    "Mae llinell fanylion yn 300 nod ar y mwyaf.",
  "p.product_roadmap.detail_deep":
    "Mae'r llinell fanylion gyntaf ar y brig, a phob llinell un lefel yn ddyfnach na'r un uwch ei phen ar y mwyaf, dwy lefel i mewn ar y mwyaf.",
  "p.product_roadmap.details_many": "50 llinell fanylion ar y mwyaf.",
  "p.product_roadmap.orgs_many": "50 sefydliad ar y mwyaf.",
  "p.product_roadmap.gather_h": "Casglu golygiadau",
  "p.product_roadmap.gather_intro":
    "Gyda chasglu ymlaen, caiff pob newid ar y dudalen hon heblaw adolygiad ei ddal yn y tab hwn yn lle ei gadw, yna eu rhagweld a'u cyhoeddi gyda'i gilydd fel un set newidiadau. Gellir rhoi eitem a dynnwyd yn ôl tan hynny. Ni chedwir dim a gasglwyd yn storfa'r porwr: mae gadael neu ail-lwytho'n gofyn yn gyntaf.",
  "p.product_roadmap.gather_on": "Casglu fy ngolygiadau yn un set newidiadau",
  "p.product_roadmap.pending_n": "Yn aros: {n}",
  "p.product_roadmap.pending_added": "Wedi'i gasglu; {n} yn aros.",
  "p.product_roadmap.pending_preview": "Rhagweld y newidiadau sy'n aros",
  "p.product_roadmap.pending_discard": "Taflu'r newidiadau sy'n aros",
  "p.product_roadmap.pending_discard_ask":
    "Taflu pob un o'r {n} newid sy'n aros? Nid oes dim wedi'i anfon ar eu cyfer.",
  "p.product_roadmap.pending_discarded": "Taflwyd y newidiadau sy'n aros.",
  "p.product_roadmap.field.slug": "Cyfeiriad",
  "p.product_roadmap.field.translations": "Cyfieithiadau",
  "p.product_roadmap.tr_unfit":
    "Nid yw cyfieithiad a gasglwyd yn cyd-fynd â'r testun newydd mwyach, felly fe'i gollyngwyd.",
  "p.product_roadmap.typed_first":
    "Rydych wedi teipio newidiadau nad ydynt wedi'u cadw na'u casglu. Cadwch nhw, neu rhowch nhw'n ôl, yn gyntaf.",
  "p.product_roadmap.lang_held":
    "Mae'r hyn a deipioch ar gyfer “{lang}”. I'w gadw, rhowch god yr iaith yn ôl i {lang}. I newid yr iaith, rhowch y testun yn ôl fel yr oedd yn gyntaf.",
  "p.product_roadmap.placements_say":
    "Mae'r lleoliadau'n dweud beth sy'n dod nawr, nesaf ac yn ddiweddarach. Nid oes dyddiadau ynddynt, a'r drefn ddarllen yw'r drefn o fewn pob un, nid blaenoriaeth.",
  "p.product_roadmap.publish_nothing_placed":
    "Nid oes eitem wedi'i lleoli, felly ni fydd darllenwyr yn gweld yr un.",
  "p.product_roadmap.publish_pending_too":
    "Nid yw'n gyhoeddus nawr, ac mae eich newidiadau sy'n aros yn mynd gydag ef.",
  "p.product_roadmap.reviewed_failed":
    "Cyhoeddwyd, ond heb ei nodi fel wedi'i adolygu. Nodwch ei fod wedi'i adolygu ar wahân.",
  "p.product_roadmap.overtaken":
    "{field}: cadwodd rhywun arall “{value}” yn y cyfamser. Mae eich testun yn y blwch o hyd; bydd ei gadw'n disodli eu testun nhw.",
  "p.product_roadmap.not_reread":
    "Cadwyd eich newid, ond nid oedd modd darllen y dudalen eto. Ail-lwythwch hi cyn newid dim byd arall.",
  "p.product_roadmap.typed_gone":
    "Collwyd y cyfieithiad a deipiwyd gennych ar gyfer “{title}”, gan fod yr eitem wedi'i thynnu neu ar fin cael ei thynnu.",
  "p.product_roadmap.reload": "Ail-lwytho'r map ffordd",
  "p.product_roadmap.gather_always":
    "Mae'r map ffordd hwn wedi'i gyhoeddi, felly caiff pob newid heblaw adolygiad ei gasglu yma nes i chi ei gyhoeddi.",
  "p.product_roadmap.publish_ask":
    "Cyhoeddi'r newidiadau hyn i “{title}”? Gall unrhyw un eu darllen ar y darllenydd cyhoeddus cyn gynted ag y'u cyhoeddir.",
  "p.product_roadmap.published_meanwhile":
    "Cyhoeddwyd y map ffordd hwn ers i'r dudalen hon ei ddarllen, felly ni chadwyd dim. Caiff newidiadau eu casglu nawr: gwnewch yr un hwn eto.",
  "p.product_roadmap.field_in_lang": "{field} yn {lang}",
  "p.product_roadmap.line_needs_review":
    "{line}; mae ei ffynhonnell wedi newid, felly bydd angen ei adolygu",
  "p.product_roadmap.removed_item_line": "Tynnwyd: “{title}”",
  "p.product_roadmap.order_line": "Trefn {placement}: o {from} i {to}",
  "p.product_roadmap.put_back": "Rhoi'n ôl",
  "p.product_roadmap.drop_new": "Ei ollwng",
  "p.product_roadmap.clash_item_field": "Yn “{title}”: {field}",
  "p.product_roadmap.clash_saved": "Wedi'i gadw nawr: {value}",
  "p.product_roadmap.clash_mine": "Eich un chi: {value}",
  "p.product_roadmap.clash_order": "Trefn {placement}",
  "p.product_roadmap.clash_removed":
    "Mae “{title}”, a dynnwyd gennych, wedi newid ers hynny: {fields}",
  "p.product_roadmap.clash_keep_item": "Cadw'r eitem",
  "p.product_roadmap.clash_remove_item": "Ei thynnu o hyd",
  "p.product_roadmap.clash_taken":
    "Mae'r cyfeiriad {slug} yn perthyn, neu wedi perthyn, i fap ffordd arall",
  "p.product_roadmap.clash_shape":
    "{field}: mae gan y testun y'i cyfieithwyd ohono nifer gwahanol o rannau nawr, felly rhaid ei gyfieithu eto",
  "p.product_roadmap.clash_dropped": "Caiff eich newid iddo ei ollwng.",
  "p.product_roadmap.clash_choose":
    "Dewiswch un ar gyfer pob gwrthdaro yn gyntaf.",
  "p.product_roadmap.review_again": "Adolygu eto",
  "p.plan_access.link": "Pwy sy'n gallu ei weld",
  "p.plan_access.title": "Pwy sy'n gallu gweld y cynllun hwn",
  "p.plan_access.title_ppm": "Pwy sy'n gallu gweld y cynllun hwn — PPM",
  "p.plan_access.intro":
    "A yw'r cynllun yn breifat, pwy yw ei aelodau, a pha westeion allanol a gaiff ei ddarllen neu roi sylwadau arno.",
  "p.plan_access.could_not_load":
    "Methu llwytho pwy sy'n gallu gweld y cynllun hwn.",
  "p.plan_access.could_not_save": "Methu cadw hynny.",
  "p.plan_access.not_addressable":
    "Mae cynllun preifat angen i chi fod yn aelod, ac nid oes gan eich mewngofnodi ddynodwr defnyddiwr y gall y gwasanaeth ei enwi; gofynnwch i weinyddwr.",
  "p.plan_access.who_h": "Preifat neu beidio",
  "p.plan_access.is_private":
    "Mae'r cynllun hwn yn breifat: dim ond ei aelodau a gweinyddwyr sy'n ei weld.",
  "p.plan_access.is_open":
    "Nid yw'r cynllun hwn yn breifat: mae pawb a gaiff ddarllen cynlluniau yn ei weld.",
  "p.plan_access.f_private":
    "Preifat: dim ond ei aelodau a gweinyddwyr sy'n ei weld",
  "p.plan_access.f_members":
    "Aelodau (dynodwyr defnyddwyr, un i bob llinell; 200 ar y mwyaf)",
  "p.plan_access.members_note":
    "Pan fyddwch yn gwneud y cynllun yn breifat cewch eich ychwanegu fel aelod, felly nid yw byth wedi'i gloi oddi wrthych. Mae gweinyddwyr bob amser yn ei weld.",
  "p.plan_access.save": "Cadw pwy sy'n gallu ei weld",
  "p.plan_access.unchanged": "Ni newidiodd dim, felly ni anfonwyd dim.",
  "p.plan_access.saved_private": "Mae'r cynllun yn breifat nawr.",
  "p.plan_access.saved_open": "Nid yw'r cynllun yn breifat nawr.",
  "p.plan_edit.refused_changed":
    "Newidiwyd y cynllun hwn ar ôl i chi ei agor, felly ni chadwyd dim. Mae eich golygiadau wedi’u cadw, ac mae’r meysydd na wnaethoch eu golygu bellach yn dangos y gwerthoedd mwy newydd. Bydd cadw eto’n disodli gwerthoedd mwy newydd y meysydd a olygwyd gennych.",
  "p.plan_access.opens_roadmap_ask":
    "Mae'r map ffordd “{title}” wedi'i gyhoeddi. Cyn gynted ag na fydd y cynllun hwn yn breifat, gall unrhyw un ei ddarllen ar y darllenydd cyhoeddus. Gwneud y cynllun yn un nad yw'n breifat?",
  "p.plan_access.member_bad":
    "Mae pob aelod yn ddynodwr defnyddiwr, fel 3f2c6b7e-0000-4000-8000-000000000001.",
  "p.plan_access.members_many": "Mae gan gynllun 200 aelod ar y mwyaf.",
  "p.plan_access.guests_h": "Gwesteion",
  "p.plan_access.guests_intro":
    "Cydweithwyr allanol a gaiff ddarllen y cynllun hwn neu roi sylwadau arno, a dim arall. Mae gwestai'n gweld y cynllun heb enwau pobl.",
  "p.plan_access.no_guests": "Nid oes unrhyw westai wedi cael mynediad.",
  "p.plan_access.access_read": "Caiff ddarllen",
  "p.plan_access.access_comment": "Caiff ddarllen a rhoi sylwadau",
  "p.plan_access.state_live": "yn fyw",
  "p.plan_access.state_revoked": "wedi'i ddirymu",
  "p.plan_access.state_expired": "wedi dod i ben",
  "p.plan_access.until": "tan {date}",
  "p.plan_access.no_end": "tan ei ddirymu",
  "p.plan_access.granted_by": "rhoddwyd gan {who}",
  "p.plan_access.revoke": "Dirymu",
  "p.plan_access.revoke_ask":
    "Dirymu mynediad gwestai {guest}? Daw i ben ar eu cais nesaf.",
  "p.plan_access.revoked": "Dirymwyd mynediad gwestai {guest}.",
  "p.plan_access.grant_h": "Rhoi mynediad i westai",
  "p.plan_access.f_guest": "Dynodwr defnyddiwr y gwestai",
  "p.plan_access.f_access": "Mynediad",
  "p.plan_access.f_expires": "Yn dod i ben (dewisol)",
  "p.plan_access.grant": "Rhoi mynediad",
  "p.plan_access.granted": "Rhoddwyd mynediad i westai {guest}.",
  "p.plan_access.guest_bad":
    "Mae'r gwestai'n ddynodwr defnyddiwr, fel 3f2c6b7e-0000-4000-8000-000000000001.",
  "p.plan_access.access_bad":
    "Mynediad yw darllen, neu ddarllen a rhoi sylwadau.",
  "p.plan_access.expires_bad": "Rhowch y diwedd fel dyddiad ac amser.",
  "p.plan_access.expires_past": "Rhaid i'r diwedd fod yn y dyfodol.",
  "p.audit.about.access": "Mynediad",
  "p.audit.about.access_review": "Adolygiad mynediad",
  "p.audit.about.adoption": "Mabwysiadu",
  "p.audit.about.allocation": "Dyraniad",
  "p.audit.about.announcement": "Cyhoeddiad",
  "p.audit.about.approval": "Cymeradwyaeth",
  "p.audit.about.attachment": "Atodiad",
  "p.audit.about.automation": "Awtomatiad",
  "p.audit.about.availability": "Argaeledd",
  "p.audit.about.benefit": "Budd",
  "p.audit.about.break_glass": "Mynediad brys",
  "p.audit.about.budget_actual": "Swm a wariwyd",
  "p.audit.about.budget_baseline": "Llinell sylfaen y gyllideb",
  "p.audit.about.budget_line_allocation": "Cyllid llinell gyllideb",
  "p.audit.about.budget_line_estimate": "Amcangyfrif llinell gyllideb",
  "p.audit.about.budget_line_source": "Ffynhonnell gyllid llinell gyllideb",
  "p.audit.about.buffer": "Byffer",
  "p.audit.about.buffer_action": "Cam i adfer y byffer",
  "p.audit.about.bulk_export": "Allforio swmp",
  "p.audit.about.bulk_import": "Mewnforio swmp",
  "p.audit.about.bulk_job": "Tasg swmp",
  "p.audit.about.import_row": "Rhes mewn mewnforiad",
  "p.audit.about.business_case": "Targed yr achos busnes",
  "p.audit.about.calendar": "Calendr",
  "p.audit.about.canvas": "Cynfas",
  "p.audit.about.capacity_commitment": "Ymrwymiad capasiti",
  "p.audit.about.ceremony": "Cyfarfod sbrint",
  "p.audit.about.change_request": "Cais am newid",
  "p.audit.about.comment": "Sylw",
  "p.audit.about.component": "Cydran",
  "p.audit.about.contingent_worker": "Gweithiwr allanol",
  "p.audit.about.control": "Rheolydd",
  "p.audit.about.standard_controls": "Rheolyddion safonol",
  "p.audit.about.control_reading": "Darlleniad rheolydd",
  "p.audit.about.control_action": "Cam rheoli",
  "p.audit.about.cost_code": "Cod cost",
  "p.audit.about.cost_rate": "Cyfradd gost",
  "p.audit.about.cost_rate_table": "Tabl cyfraddau cost",
  "p.audit.about.custom_field": "Maes pwrpasol",
  "p.audit.about.custom_values": "Gwerthoedd meysydd pwrpasol",
  "p.audit.about.cutover": "Penderfyniad mynd yn fyw",
  "p.audit.about.cutover_criteria": "Meini prawf mynd yn fyw",
  "p.audit.about.deescalation": "Maen prawf dod i lawr",
  "p.audit.about.deescalation_evidence": "Tystiolaeth dod i lawr",
  "p.audit.about.delivery_confidence": "Hyder cyflawni",
  "p.audit.about.delivery_exception": "Eithriad cyflawni",
  "p.audit.about.delivery_model": "Model cyflawni",
  "p.audit.about.dependency": "Dibyniaeth",
  "p.audit.about.deployment": "Gosodiad y system",
  "p.audit.about.go_live": "Dyddiad mynd yn fyw",
  "p.audit.about.deployment_move": "Symud dyddiad mynd yn fyw",
  "p.audit.about.devops_event": "Digwyddiad o’r offer peirianneg",
  "p.audit.about.director_pack": "Pecyn cyfarwyddwyr",
  "p.audit.about.pack_schedule": "Amserlen y pecyn cyfarwyddwyr",
  "p.audit.about.pack_subscription": "Tanysgrifiad i’r pecyn cyfarwyddwyr",
  "p.audit.about.document": "Dogfen",
  "p.audit.about.ev_method": "Dull gwerth a enillwyd",
  "p.audit.about.percent_method": "Dull canran gyflawn",
  "p.audit.about.effort": "Amser a weithiwyd",
  "p.audit.about.non_working": "Amser i ffwrdd",
  "p.audit.about.escalation": "Uwchgyfeiriad",
  "p.audit.about.escalation_level": "Lefel uwchgyfeirio",
  "p.audit.about.framework": "Fframwaith",
  "p.audit.about.funding": "Cyllid",
  "p.audit.about.funding_source": "Ffynhonnell gyllid",
  "p.audit.about.guest": "Mynediad gwestai",
  "p.audit.about.hammock": "Tasg sy’n rhychwantu eraill",
  "p.audit.about.hammock_link": "Dolen tasg sy’n rhychwantu eraill",
  "p.audit.about.handling_mark": "Marc trin",
  "p.audit.about.issue": "Mater",
  "p.audit.about.issue_type": "Math o fater",
  "p.audit.about.plan_issue_types": "Mathau o faterion cynllun",
  "p.audit.about.key_person": "Person allweddol",
  "p.audit.about.key_result": "Canlyniad allweddol",
  "p.audit.about.kpi": "Dangosydd perfformiad",
  "p.audit.about.kpi_reading": "Darlleniad dangosydd perfformiad",
  "p.audit.about.labour": "Costau llafur",
  "p.audit.about.lesson": "Gwers",
  "p.audit.about.meeting": "Cyfarfod",
  "p.audit.about.meeting_tasks": "Tasgau o gyfarfod",
  "p.audit.about.milestone_signoff": "Cymeradwyo carreg filltir",
  "p.audit.about.milestone_links": "Tasgau carreg filltir",
  "p.audit.about.mspdi": "Ffeil Microsoft Project",
  "p.audit.about.jira": "Ffeil Jira",
  "p.audit.about.asana": "Ffeil Asana",
  "p.audit.about.sink": "Cyrchfan hysbysiadau",
  "p.audit.about.objective": "Amcan",
  "p.audit.about.onboarding": "Rhestr wirio sefydlu",
  "p.audit.about.onboarding_item": "Cam sefydlu",
  "p.audit.about.onboarding_template": "Templed sefydlu",
  "p.audit.about.organization": "Sefydliad",
  "p.audit.about.organization_role": "Rôl yn y sefydliad",
  "p.audit.about.outbox": "Digwyddiadau sy’n mynd allan",
  "p.audit.about.audit_trail": "Trywydd archwilio",
  "p.audit.about.audit_feed": "Ffrwd archwilio",
  "p.audit.about.evidence_pack": "Pecyn tystiolaeth",
  "p.audit.about.plan_access": "Pwy sy’n gallu gweld cynllun",
  "p.audit.about.plan_link": "Dolen rhwng cynlluniau",
  "p.audit.about.plan_modules": "Offer cynllun",
  "p.audit.about.plan_role": "Rôl ar gynllun",
  "p.audit.about.plan_template": "Templed cynllun",
  "p.audit.about.drum": "Yr adnodd prinnaf",
  "p.audit.about.primary_aim": "Prif nod",
  "p.audit.about.strategic_aim": "Nod strategol",
  "p.audit.about.process": "Proses",
  "p.audit.about.programme": "Rhaglen",
  "p.audit.about.tradeoff": "Cyfaddawd cynnig",
  "p.audit.about.roadmap": "Map ffordd cyhoeddus",
  "p.audit.about.roadmap_item": "Eitem map ffordd cyhoeddus",
  "p.audit.about.roadmap_category": "Categori map ffordd",
  "p.audit.about.roadmap_family": "Teulu cynnyrch",
  "p.audit.about.raci": "Pwy sy’n gyfrifol am beth",
  "p.audit.about.register": "Cofrestr cynlluniau",
  "p.audit.about.report": "Adroddiad",
  "p.audit.about.report_run": "Rhediad adroddiad",
  "p.audit.about.report_schedule": "Amserlen adroddiad",
  "p.audit.about.reporting_method": "Dull adrodd",
  "p.audit.about.resource_role": "Rôl person",
  "p.audit.about.retention": "Cofnodion wedi dod i ben",
  "p.audit.about.review": "Adolygiad",
  "p.audit.about.risk_cost": "Cost risg",
  "p.audit.about.risk_delay": "Oedi oherwydd risg",
  "p.audit.about.satisfaction": "Boddhad",
  "p.audit.about.schedule": "Amserlen",
  "p.audit.about.scheduled_action": "Gweithred wedi’i hamserlennu",
  "p.audit.about.scheduled_job": "Tasg wedi’i hamserlennu",
  "p.audit.about.scorecard": "Cerdyn sgorio",
  "p.audit.about.scorecard_kpis": "Dangosyddion cerdyn sgorio",
  "p.audit.about.scoring": "Mewnbynnau sgorio",
  "p.audit.about.skill_pool": "Cronfa sgiliau",
  "p.audit.about.slot": "Amser wedi’i gynllunio",
  "p.audit.about.snapshot": "Ciplun o’r portffolio",
  "p.audit.about.sprint_note": "Nodyn sbrint",
  "p.audit.about.start": "Dechrau rhaglen",
  "p.audit.about.start_queue": "Lle yn y ciw dechrau",
  "p.audit.about.status_cadence": "Rhythm diweddariadau statws",
  "p.audit.about.status_update": "Diweddariad statws",
  "p.audit.about.person_data": "Data person",
  "p.audit.about.assignment": "Aseiniad tasg",
  "p.audit.about.task_contour": "Lledaeniad gwaith tasg",
  "p.audit.about.task_cost": "Cost tasg",
  "p.audit.about.task_estimate": "Amcangyfrif tasg",
  "p.audit.about.task_ccpm": "Amcangyfrifon tynn a diogel tasg",
  "p.audit.about.task_order": "Trefn tasgau",
  "p.audit.about.task_relation": "Perthynas rhwng tasgau",
  "p.audit.about.task_schedule": "Amserlen tasg",
  "p.audit.about.threshold": "Trothwy",
  "p.audit.about.timesheet": "Taflen amser",
  "p.audit.about.time_zone": "Cylchfa amser heddiw",
  "p.audit.about.tolerance": "Goddefiant",
  "p.audit.about.tpc": "Perfformiad technegol",
  "p.audit.about.value": "Gwerth",
  "p.audit.about.webhook": "Neges i system arall",
  "p.audit.about.workflow": "Llif gwaith",
  "p.audit.about.working_time": "Amser gweithio",
  "p.audit.did.confirmed": "cadarnhawyd",
  "p.audit.did.recorded": "cofnodwyd",
  "p.audit.did.read": "darllenwyd",
  "p.audit.did.added": "ychwanegwyd",
  "p.audit.did.committed": "ymrwymwyd",
  "p.audit.did.removed": "tynnwyd",
  "p.audit.did.resolved": "datryswyd",
  "p.audit.did.handed_over": "trosglwyddwyd",
  "p.audit.did.changed": "newidiwyd",
  "p.audit.did.published": "cyhoeddwyd",
  "p.audit.did.withdrawn": "tynnwyd yn ôl",
  "p.audit.did.requested": "gofynnwyd amdano",
  "p.audit.did.approved": "cymeradwywyd",
  "p.audit.did.rejected": "gwrthodwyd",
  "p.audit.did.refused_by_scan": "gwrthodwyd gan y sgan firysau",
  "p.audit.did.created": "crëwyd",
  "p.audit.did.turned_on": "trowyd ymlaen",
  "p.audit.did.turned_off": "diffoddwyd",
  "p.audit.did.ran": "rhedwyd",
  "p.audit.did.dependent_moved": "symudwyd cynllun sy’n dilyn",
  "p.audit.did.set": "gosodwyd",
  "p.audit.did.classified": "dosbarthwyd",
  "p.audit.did.realized": "gwireddwyd",
  "p.audit.did.validated": "dilyswyd",
  "p.audit.did.opened": "agorwyd",
  "p.audit.did.used": "defnyddiwyd",
  "p.audit.did.revoked": "diddymwyd",
  "p.audit.did.released": "rhyddhawyd",
  "p.audit.did.red": "yn y parth coch",
  "p.audit.did.frozen": "rhewyd",
  "p.audit.did.closed": "caewyd",
  "p.audit.did.exported": "allforiwyd",
  "p.audit.did.finished": "gorffennwyd",
  "p.audit.did.cancel_requested": "gofynnwyd am ganslo",
  "p.audit.did.cancelled": "canslwyd",
  "p.audit.did.promoted": "dyrchafwyd",
  "p.audit.did.held": "cynhaliwyd",
  "p.audit.did.drafted": "drafftiwyd",
  "p.audit.did.relinked": "cysylltwyd â chofnodion eraill",
  "p.audit.did.submitted": "cyflwynwyd",
  "p.audit.did.under_review": "dan adolygiad",
  "p.audit.did.baselined": "cymerwyd yn llinell sylfaen",
  "p.audit.did.implemented": "gweithredwyd",
  "p.audit.did.converted": "trowyd yn waith",
  "p.audit.did.linked": "cysylltwyd",
  "p.audit.did.new_version": "fersiwn newydd",
  "p.audit.did.cosigned": "cydlofnodwyd",
  "p.audit.did.decided": "penderfynwyd",
  "p.audit.did.assessed": "aseswyd",
  "p.audit.did.worsened": "gwaethygodd",
  "p.audit.did.bound": "clymwyd wrth ei gronfa ddata",
  "p.audit.did.renamed": "ailenwyd",
  "p.audit.did.moved": "symudwyd",
  "p.audit.did.refused": "nacawyd",
  "p.audit.did.received": "derbyniwyd oddi yno",
  "p.audit.did.drafted_by_schedule": "drafftiwyd gan ei amserlen",
  "p.audit.did.reissue_drafted": "drafftiwyd argraffiad newydd",
  "p.audit.did.reviewed": "adolygwyd",
  "p.audit.did.issued": "rhoddwyd allan",
  "p.audit.did.returned_to_draft": "dychwelwyd yn ddrafft",
  "p.audit.did.made_effective": "mewn grym",
  "p.audit.did.superseded": "disodlwyd gan fersiwn ddiweddarach",
  "p.audit.did.acknowledged": "cydnabuwyd",
  "p.audit.did.level_raised": "codwyd un lefel",
  "p.audit.did.unlinked": "datgysylltwyd",
  "p.audit.did.planned": "cynlluniwyd",
  "p.audit.did.given": "rhoddwyd",
  "p.audit.did.voted": "pleidleisiwyd drosto",
  "p.audit.did.dismissed": "diystyrwyd",
  "p.audit.did.from_canvas": "gwnaed o eitem cynfas",
  "p.audit.did.checked_in": "cofnodwyd cynnydd",
  "p.audit.did.completed": "cwblhawyd",
  "p.audit.did.reopened": "ailagorwyd",
  "p.audit.did.signed_off": "cymeradwywyd yn derfynol",
  "p.audit.did.imported": "mewnforiwyd",
  "p.audit.did.batch_imported": "mewnforiwyd gydag eraill",
  "p.audit.did.erased": "dilëwyd",
  "p.audit.did.merged": "unwyd â chopi dyblyg",
  "p.audit.did.merged_into": "unwyd â chynllun arall",
  "p.audit.did.saved": "cadwyd",
  "p.audit.did.instantiated": "defnyddiwyd ar gyfer cynllun newydd",
  "p.audit.did.synced": "cymhwyswyd at gynllun a wnaed ohono",
  "p.audit.did.retired": "ymddeolwyd",
  "p.audit.did.started": "dechreuwyd",
  "p.audit.did.failed": "methodd",
  "p.audit.did.triaged": "brysbennwyd",
  "p.audit.did.paused": "seibiwyd",
  "p.audit.did.resumed": "ailddechreuwyd",
  "p.audit.did.stopped": "stopiwyd",
  "p.audit.did.translated": "cyfieithwyd",
  "p.audit.did.reordered": "aildrefnwyd",
  "p.audit.did.incomplete": "anghyflawn, gyda rhybudd",
  "p.audit.did.scheduled": "amserlennwyd",
  "p.audit.did.invited": "gwahoddwyd adolygydd",
  "p.audit.did.accepted": "derbyniwyd",
  "p.audit.did.declined": "gwrthodwyd y gwahoddiad",
  "p.audit.did.escalated": "uwchgyfeiriwyd",
  "p.audit.did.generated": "cynhyrchwyd",
  "p.audit.did.rolled_back": "dadwnaed",
  "p.audit.did.from_template": "gwnaed o dempled",
  "p.audit.did.allowed_over_limit": "caniatawyd dros y terfyn",
  "p.audit.did.reminded": "anfonwyd nodyn atgoffa",
  "p.audit.did.pseudonymised": "disodlwyd gan ffugenw",
  "p.audit.did.bulk_edited": "newidiwyd gydag eraill",
  "p.audit.did.moved_plan": "symudwyd i gynllun arall",
  "p.audit.did.copied": "copïwyd",
  "p.audit.did.duplicate": "caewyd fel copi dyblyg",
  "p.audit.did.assigned": "aseiniwyd",
  "p.audit.did.leveled": "symudwyd gan lefelu",
  "p.audit.did.exception_opened": "agorwyd eithriad",
  "p.audit.did.attached": "ychwanegwyd at eithriad",
  "p.audit.did.resent": "anfonwyd eto",
  "p.audit.did.replaced": "disodlwyd",
  "p.audit.did.already_held": "eisoes gan y person newydd",
  "p.automations.run_incomplete": "nid yw’r rheol yn dweud digon i wneud hyn",
  "p.automations.run_only_task": "dim ond i dasg y gellir gwneud hyn",
  "p.automations.run_only_dates":
    "dim ond pan fydd dyddiad gorffen cynllun yn newid y gellir gwneud hyn",
  "p.automations.run_task_gone": "mae’r dasg wedi’i dileu",
  "p.automations.run_same_state": "roedd y dasg eisoes yn y cyflwr hwnnw",
  "p.automations.run_opted_out":
    "mae’r person wedi diffodd y math hwn o hysbysiad",
  "p.automations.run_bad_days": "mae nifer y dyddiau’n rhy fawr",
  "p.automations.run_has_label": "mae’r label hwnnw eisoes ar y cynllun",
  "p.automations.run_no_dates": "ni ellid darllen y newid i’r dyddiad gorffen",
  "p.automations.run_no_dependents": "nid oes cynllun yn dilyn yr un hwn",
  "p.automations.run_unknown_action":
    "nid yw’r fersiwn hon yn adnabod y weithred",
  "p.automations.run_notified": "hysbyswyd: {who}",
  "p.automations.run_scheduled": "i’w wneud ar {when}",
  "p.automations.run_labelled": "label y cynllun: {label}",
  "p.automations.run_proposed":
    "cynlluniau â dyddiadau newydd wedi’u cynnig: {count}",
  "p.automations.run_moved": "cynlluniau a symudwyd: {count} o {total}",
  "p.automations.run_shift":
    "dechrau newydd: {start}; gorffen newydd: {end}; diwrnodau calendr a symudwyd: {days}",
  "p.automations.run_violated":
    "roedd y bwlch ar ôl y cynllun o’i flaen eisoes yn rhy fyr",
  "p.automations.run_other": "manylyn nad yw’r dudalen hon yn ei adnabod",
  "p.auditor.any_action": "Unrhyw weithred",
  "p.plans.pid.earned_value.lights_values":
    "effeithlonrwydd amserlen a chost (SPI a CPI) yn wyrdd o {green}, yn goch islaw {red}; effeithlonrwydd cost sydd ei angen o hyd (TCPI) yn wyrdd hyd at {needGreen}, yn goch uwchlaw {needRed}",
  "p.plans.pid.what_if.unplaced_work":
    "▲ Gwaith wedi'i aseinio heb ddiwrnod gwaith i'w brisio arno, felly heb gost: {before} cynt, {after} wedyn.",
  "p.moves.cost_unknown":
    "ddim yn hysbys, gan na ellid prisio rhywfaint o'r gwaith neu'r cyfan ohono",
  "p.value.absent_unrealized_money": "ni chofnodwyd unrhyw werth mewn arian",
  "p.value.roi_amounts":
    "{realized} o werth yn erbyn {spent} o gost wirioneddol",
  "p.value.roi_spent": "cost wirioneddol: {spent}",
  "p.value.points_not_money_one":
    "Nid yw {n} pwynt gwerth yn arian, felly nid yw yn yr elw.",
  "p.value.points_not_money_two":
    "Nid yw {n} bwynt gwerth yn arian, felly nid ydynt yn yr elw.",
  "p.value.points_not_money_few":
    "Nid yw {n} phwynt gwerth yn arian, felly nid ydynt yn yr elw.",
  "p.value.points_not_money_many":
    "Nid yw {n} phwynt gwerth yn arian, felly nid ydynt yn yr elw.",
  "p.value.points_not_money_other":
    "Nid yw {n} pwynt gwerth yn arian, felly nid ydynt yn yr elw.",
  "p.common.board_cut":
    "Darllenwyd {read} o {tasks} tasg y cynllun, felly mae'r ffigurau hyn yn gadael rhai allan.",
  "p.plans.pid.board.standup_cut":
    "Digwyddodd mwy nag a ddarllenir ar unwaith: dim ond y {n} digwyddiad diweddaraf a gyfrifir.",
  "p.exceptions.cut":
    "Dangosir {shown} o {matching} eithriad. Hidlwch y rhestr i weld rhai eraill.",
  "p.exceptions.cut_elsewhere":
    "Ni ddarllenwyd pob eithriad, felly gall un o'r rhaglen hon fod ar goll yma.",
  "p.commitments.cut":
    "Dim ond y misoedd diweddaraf a ddarllenwyd, felly gall ymrwymiad cynharach fod ar goll.",
  "p.frontier.broken_cap":
    "Mae'r gost a gynlluniwyd, {total}, dros y cap o {cap}.",
  "p.frontier.member_deleted":
    "Dilëwyd {name}. Nid yw mewn unrhyw ffigur, ac ni ellir ymrwymo'r senario: gwnewch ef eto hebddo.",
  "p.frontier.must_include_missing":
    "Rhaid cynnwys {name}, ac nid yw wedi'i gynnwys.",
  "p.funding.left_allocation":
    "Gadawodd y llinell ei dyraniad hefyd, gan mai arian yr hen ffynhonnell ydyw.",
  "l.import_view.parent_loop":
    "byddai'r rhieni a osodwyd yn y cynllun yn rhoi'r dasg oddi tani hi ei hun, felly gadawyd ei rhiant fel yr oedd",
  "p.readings.rollup_board_cut_one":
    "Mae gan {n} cynllun fwy o dasgau nag a ddarllenwyd, felly mae'r ffigurau hyn yn gadael rhai allan.",
  "p.readings.rollup_board_cut_two":
    "Mae gan {n} gynllun fwy o dasgau nag a ddarllenwyd, felly mae'r ffigurau hyn yn gadael rhai allan.",
  "p.readings.rollup_board_cut_few":
    "Mae gan {n} chynllun fwy o dasgau nag a ddarllenwyd, felly mae'r ffigurau hyn yn gadael rhai allan.",
  "p.readings.rollup_board_cut_many":
    "Mae gan {n} chynllun fwy o dasgau nag a ddarllenwyd, felly mae'r ffigurau hyn yn gadael rhai allan.",
  "p.readings.rollup_board_cut_other":
    "Mae gan {n} cynllun fwy o dasgau nag a ddarllenwyd, felly mae'r ffigurau hyn yn gadael rhai allan.",
  "p.plans.pid.what_if.labour_unknown":
    "Cost llafur cynlluniedig: ddim yn hysbys, gan na ellid prisio rhywfaint o'r gwaith neu'r cyfan ohono.",
  "p.plans.pid.what_if.unrated_work":
    "▲ Gwaith heb gyfradd i'w brisio, felly heb gost: {before} cynt, {after} wedyn.",
  "p.plans.pid.what_if.left_out_differs":
    "▲ Nid yw'r gwaith a adawyd allan yr un fath cynt ac wedyn, felly nid yw'r newid hwn yn cymharu tebyg â'i debyg.",
  "p.moves.requester_partial":
    "▲ Ni ellid prisio rhywfaint o'r gwaith y tu ôl i hyn.",
  "p.frontier.member_deleted_since":
    "Mae {name} wedi'i ddileu. Nid yw mewn unrhyw ffigur.",
  "p.plans.pid.costs.labour": "Llafur",
  "p.plans.pid.costs.expenses": "Treuliau",
  "l.enum.health_check.missing_logic": "Rhesymeg ar goll",
  "l.enum.health_check.leads": "Achub y blaen (oediad negyddol)",
  "l.enum.health_check.lags": "Oediadau (oediad cadarnhaol)",
  "l.enum.health_check.relationship_types":
    "Mathau o berthynas (cyfran gorffen i ddechrau)",
  "l.enum.health_check.hard_constraints": "Cyfyngiadau caled",
  "l.enum.health_check.high_float": "Llac uchel",
  "l.enum.health_check.negative_float": "Llac negyddol",
  "l.enum.health_check.high_duration": "Hyd uchel",
  "l.enum.health_check.invalid_dates": "Dyddiadau annilys",
  "l.enum.health_check.missed_tasks": "Tasgau a fethwyd",
  "l.enum.health_check.critical_path_test": "Prawf y llwybr critigol",
  "l.enum.health_check.cpli": "Mynegai hyd y llwybr critigol",
  "l.enum.health_check.bei": "Mynegai cyflawni'r llinell sylfaen",
  "l.enum.health_of.incomplete": "tasg anghyflawn",
  "l.enum.health_of.links": "perthynas i dasgau anghyflawn",
  "l.enum.health_of.scheduled": "tasg anghyflawn ar yr amserlen",
  "l.enum.health_of.with_duration": "tasg anghyflawn â hyd",
  "l.enum.health_of.timed": "tasg anghyflawn â hyd mwy na sero",
  "l.enum.health_of.all": "tasg",
  "l.enum.health_of.due":
    "tasg i fod i orffen erbyn dyddiad y statws yn ôl y llinell sylfaen",
  "l.enum.funnel_phase.idea": "Syniad",
  "l.enum.funnel_phase.proposal": "Cynnig",
  "l.enum.funnel_phase.in_delivery": "Yn cael ei gyflawni",
  "l.enum.funnel_phase.gated_complete": "Wedi'i gwblhau wrth borth",
  "l.enum.funnel_phase.benefits": "Buddion",
  "l.enum.funnel_phase.closed": "Ar gau",
  "l.enum.forecast_lead.cpi":
    "tybir y bydd yr effeithlonrwydd cost hyd yma yn parhau",
  "l.enum.forecast_lead.cpi_spi":
    "mae'r amserlen y tu ôl i'r llinell ambr, felly tybir y bydd pwysau cost ac amserlen ill dau yn parhau",
  "l.enum.forecast_lead.budget_rate":
    "nid oes ffigur perfformiad cost y gellir ei ddefnyddio eto, felly ystyrir y gorwariant hyd yma yn un untro",
  "l.enum.forecast_formula.budget_rate":
    "AC + (BAC − EV): un untro yw'r gorwariant hyd yma",
  "l.enum.forecast_formula.cpi":
    "AC + (BAC − EV) ÷ CPI: mae effeithlonrwydd cost heddiw yn parhau",
  "l.enum.forecast_formula.cpi_spi":
    "AC + (BAC − EV) ÷ (CPI × SPI): mae pwysau cost ac amserlen ill dau yn parhau",
  "l.enum.forecast_formula.bottom_up":
    "AC + amcangyfrif y cynllun ei hun i gwblhau",
  "l.enum.no_drum.named_pool_retired":
    "mae'r gronfa a enwyd fel y drwm wedi'i hymddeol neu wedi mynd: enwch un arall neu cliriwch yr enwi",
  "l.enum.no_drum.no_skill_pools":
    "nid oes drwm wedi'i enwi ac nid oes cronfeydd sgiliau i ddewis ohonynt",
  "l.enum.no_drum.no_overloaded_pool":
    "nid oes drwm wedi'i enwi ac nid oes cronfa sgiliau yn brin o gyflenwad yn y misoedd a ddangosir",
  "l.enum.no_buffer_point.no_buffer": "nid oes maint i'r byffer hwn",
  "l.enum.no_buffer_point.no_baseline": "nid oes llinell sylfaen amserlen",
  "l.enum.no_buffer_point.no_chain":
    "nid oes gan y gadwyn waith wedi'i gynllunio i fesur cwblhau yn ei erbyn",
  "l.enum.no_buffer_point.no_forecast":
    "ni ellir rhagweld diwedd y gadwyn nawr",
  "l.scheduling_view.person_number": "Unigolyn {n}",
};
