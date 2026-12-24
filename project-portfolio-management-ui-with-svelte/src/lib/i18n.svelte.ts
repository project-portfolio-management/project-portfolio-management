// i18n for the Portfolio SPA: a per-locale strings catalog (`STRINGS`, English
// is the source of truth) formatted by Sveltia I18n (`@sveltia/i18n`,
// Unicode MessageFormat 2), behind a reactive `$state` current-locale (Svelte
// 5 runes) and a `t(key, values?)` accessor. The locale set and its pure
// helpers (URL prefixes, Accept-Language) live in `./locales.ts`.
//
// The locale is **in the URL**: every page is served under `/<locale>/…`
// (`/en-001/plans`, `/cy-001/plans`); a two-letter prefix (`/en/…`) is not a locale and has
// no forwarding. The root layout calls `i18n.set(data.locale)` from
// the URL, so the URL, not localStorage, decides what is shown; the choice is
// still remembered (localStorage here, a cookie set by the server hooks) only
// to pick the locale for a bare, unprefixed URL.
//
// Supported locales (family-wide set, sorted by code): Arabic (`ar-001`,
// RTL), Welsh (`cy-001`, for the public-sector Welsh-language duty),
// German (`de-de`), English (`en-001`, the source of truth), Spanish (`es-001`), French
// (`fr-001`), Hindi (`hi-001`), and Simplified Chinese for China
// (`zh-cn`). `-001` is the UN M.49 code for "world": a language with no
// regional variant. An unknown key/locale falls back to `en-001`, then to
// the key string itself.

import { browser } from "$app/env";
import {
  _ as format,
  addMessages,
  init as initSveltia,
  locale as sveltiaLocale,
} from "@sveltia/i18n";

import {
  LOCALES,
  DEFAULT_LOCALE,
  LOCALE_LABELS,
  RTL_LOCALES,
  isRtl,
  localeOfPath,
  localizePath,
  normalizeLocale,
  type Locale,
} from "./locales.js";
import { PAGES_EN, PAGE_KEYS } from "./i18n-pages";

export { LOCALES, DEFAULT_LOCALE, LOCALE_LABELS, RTL_LOCALES, isRtl };
export type { Locale };

/**
 * localStorage key under which the chosen UI locale is persisted. Exported
 * so a locale control can share it — the i18n store is the single source of
 * truth for the chosen locale, and the control persists to the same key.
 */
export const LOCALE_KEY = "mxi.case.locale";

// Every translatable UI string, keyed by a stable dotted key. `en` is the
// source of truth; every other locale must cover the same key set so a
// missing translation is a type error (the `StringKey` union below).
const STRINGS = {
  "ar-001": {
    // Merge page (/plans/merge)
    "nav.merge": "دمج",
    "merge.title": "دمج الخطط",
    "merge.mainId": "معرّف الخطة الباقية",
    "merge.mainIdHint": "الخطة التي يُحتفظ بها.",
    "merge.dupId": "معرّف الخطة المكرّرة",
    "merge.dupIdHint": "الخطة التي تُدمج ثم تُحذف حذفًا مبدئيًا.",
    "merge.reason": "السبب",
    "merge.reasonHint": "اختياري؛ يُسجَّل في سجل الدمج.",
    "merge.reasonPlaceholder": "تكرار مؤكَّد",
    "merge.loadPreview": "تحميل المعاينة",
    "merge.merging": "جارٍ الدمج…",
    "merge.merge": "دمج",
    "merge.bothIdsRequired": "معرّفا الخطتين مطلوبان.",
    "merge.mustDiffer": "يجب أن تختلف الخطة الباقية عن الخطة المكرّرة.",
    "merge.preview": "معاينة",
    "merge.main": "الخطة الباقية",
    "merge.duplicate": "الخطة المكرّرة",
    "merge.completed": "اكتمل الدمج",
    "merge.viewMain": "عرض الخطة الباقية",
    "merge.recent": "عمليات الدمج الأخيرة",
    "merge.recentEmpty": "لا توجد عمليات دمج مسجَّلة بعد.",
    "merge.mergedAt": "تاريخ الدمج",
    "merge.actor": "المنفِّذ",
    "merge.tooLong":
      "تحتوي الخطتان معًا على أكثر مما يُسمح به لخطة واحدة، مثل عدد كبير جدًا من الكلمات المفتاحية أو الأسماء البديلة. اختصر إحداهما ثم ادمج مرة أخرى.",
    "merge.linked":
      "لم تُدمج الخطتان: هناك خطط أخرى مرتبطة بالخطة المكرّرة أو بمهامها. أزل تلك الروابط أولاً ثم ادمج مرة أخرى.",
    "merge.confirm":
      "هل تريد دمج {dup} في {main}؟ ستُحذف الخطة المكرّرة حذفًا مبدئيًا.",
    "ppm.nav.engineering": "الهندسة",
    "ppm.nav.calendar": "التقويم",
    "ppm.common.board": "اللوحة",
    "ppm.nav.board": "مجلس الإدارة",
    "ppm.nav.auditor": "المدقق",
    "ppm.nav.compliance": "الامتثال",
    "ppm.nav.risk": "المخاطر",
    "ppm.nav.security": "الأمن",
    "ppm.nav.regulator": "الجهة التنظيمية",
    "ppm.nav.executive": "التنفيذية",
    "ppm.nav.financials": "المالية",
    "ppm.nav.technology": "التقنية",
    "ppm.nav.gantt": "جانت",
    "brand.name": "Main X · الخطط",
    "nav.toggle": "تبديل التنقل",
    "nav.cases": "الخطط",
    "nav.newCase": "خطة جديدة",
    "chrome.language": "اللغة",
    "nav.share": "مشاركة",
    "nav.text_size": "حجم النص",
    "share.copy_link": "نسخ الرابط",
    "share.copied": "تم نسخ الرابط",
    "share.copy_failed": "تعذر النسخ — انسخه من شريط العنوان",
    "chrome.theme": "السمة",
    "chrome.theme_system": "اتّباع هذا الجهاز",
    "session.title": "الجلسة",
    "session.tokenAttached": "الرمز مرفق.",
    "session.clearToken": "مسح الرمز",
    "session.noToken": "لا يوجد رمز.",
    "session.signIn": "تسجيل الدخول",
    "session.pasteToken": "لصق رمز",
    "session.accessToken": "رمز الوصول",
    "session.pastePlaceholder": "الصق رمز الوصول",
    "session.useToken": "استخدام الرمز",
    "session.hint": "من authentication-service (تسجيل الدخول برابط سحري).",
    "list.title": "الخطط",
    "list.new": "خطة جديدة",
    "list.loading": "جارٍ التحميل…",
    "list.empty": "لا توجد خطط بعد.",
    "list.createOne": "أنشئ واحدة",
    "list.loadFailed": "فشل تحميل الخطط",
    "detail.loading": "جارٍ التحميل…",
    "detail.notFound": "غير موجود",
    "detail.caseType": "النوع:",
    "detail.status": "الحالة:",
    "detail.priority": "الأولوية:",
    "detail.agency": "المؤسسة المالكة:",
    "detail.caseNumber": "الرمز:",
    "detail.opened": "الخطة الأم:",
    "detail.subjects": "الوسوم:",
    "detail.identifiers": "المعرفات:",
    "detail.keywords": "الكلمات المفتاحية:",
    "detail.id": "المعرف:",
    "detail.edit": "تحرير",
    "detail.checkDuplicates": "فحص التكرارات",
    "detail.checking": "جارٍ الفحص…",
    "detail.checkFailed": "فشل الفحص",
    "detail.delete": "حذف",
    "detail.potentialDuplicates": "تكرارات محتملة",
    "detail.noneAboveThreshold": "لا شيء فوق حد التطابق.",
    "new.title": "خطة جديدة",
    "new.create": "إنشاء",
    "edit.title": "تحرير الخطة",
    "edit.loading": "جارٍ التحميل…",
    "edit.notFound": "غير موجود",
    "edit.saveChanges": "حفظ التغييرات",
    "form.title": "الاسم",
    "form.caseType": "النوع",
    "form.status": "الحالة",
    "form.priority": "الأولوية",
    "form.caseNumber": "الرمز",
    "form.openedDate": "الخطة الأم (pid)",
    "form.agencyId": "معرّف المؤسسة المالكة",
    "form.agencyName": "اسم المؤسسة المالكة",
    "form.alternateTitles": "عناوين بديلة",
    "form.subjects": "الوسوم",
    "form.keywords": "الكلمات المفتاحية",
    "form.sameAs": "روابط مطابق لـ",
    "form.languages": "اللغة",
    "form.commaSeparated": "(مفصولة بفواصل)",
    "form.commaSeparatedIso": "(رمز لغة واحد، مثل en أو ar)",
    "form.identifiers": "المعرفات",
    "form.valuePlaceholder": "قيمة",
    "form.remove": "إزالة",
    "form.addIdentifier": "+ إضافة معرف",
    "form.empty": "—",
    "form.save": "حفظ",
    "form.saving": "جارٍ الحفظ…",
    "form.titleRequired": "الاسم مطلوب.",
    "form.saveFailed": "فشل الحفظ",
    "form.sessionEnded":
      "انتهت جلستك. ما كتبته لا يزال هنا: سجّل الدخول مرة أخرى في علامة تبويب جديدة، ثم احفظ.",
    "form.signInNewTab": "سجّل الدخول مرة أخرى (يفتح علامة تبويب جديدة)",
    "form.leaveUnsaved":
      "لديك تغييرات لم تُحفظ. هل تريد مغادرة هذه الصفحة على أي حال؟",
    // PPM catalogue views (added 2026-07-18)
    "ppm.nav.dashboard": "لوحة المتابعة",
    "ppm.nav.proposals": "المقترحات",
    "ppm.nav.ideas": "الأفكار",
    "ppm.nav.scenarios": "السيناريوهات",
    "ppm.nav.objectives": "الأهداف",
    "ppm.nav.capacity": "السعة",
    "ppm.nav.reports": "التقارير",
    "ppm.common.loadFailed": "فشل التحميل",
    "ppm.common.actionFailed": "فشل الإجراء",
    "ppm.common.loading": "جارٍ التحميل…",
    "ppm.common.asOf": "حتى تاريخ",
    "ppm.common.governance": "الحوكمة",
    "ppm.common.schedule": "الجدول الزمني",
    "ppm.dashboard.title": "لوحة متابعة المحفظة",
    "ppm.dashboard.workItems": "عناصر العمل",
    "ppm.dashboard.openProposals": "مقترحات مفتوحة",
    "ppm.dashboard.materializedRisks": "مخاطر متحققة",
    "ppm.dashboard.exposure": "إجمالي التعرض للمخاطر المفتوحة",
    "ppm.dashboard.violations": "انتهاكات الجدول",
    "ppm.dashboard.overAllocated": "أشخاص محمّلون فوق طاقتهم",
    "ppm.dashboard.collection": "المجموعة",
    "ppm.dashboard.total": "الإجمالي",
    "ppm.dashboard.red": "أحمر",
    "ppm.dashboard.amber": "كهرماني",
    "ppm.dashboard.green": "أخضر",
    "ppm.dashboard.stages": "المراحل",
    "ppm.proposals.title": "استقبال الأعمال",
    "ppm.proposals.formTitle": "عنوان المقترح",
    "ppm.proposals.formSummary": "الملخص",
    "ppm.proposals.requested": "المطلوب (بالوحدات الرئيسية)",
    "ppm.proposals.open": "فتح مقترح",
    "ppm.proposals.filter": "تصفية:",
    "ppm.proposals.allOpen": "كل المفتوح",
    "ppm.proposals.duplicates": "تكرارات؟",
    "ppm.proposals.noDuplicates": "لم يُعثر على طلب مكرر.",
    "ppm.proposals.workItem": "عنصر عمل",
    "ppm.ideas.title": "الأفكار",
    "ppm.ideas.formTitle": "عنوان الفكرة",
    "ppm.ideas.formPitch": "العرض الموجز",
    "ppm.ideas.capture": "تسجيل",
    "ppm.ideas.convertTarget": "هدف التحويل:",
    "ppm.ideas.toProposal": "إلى مقترح",
    "ppm.ideas.dismiss": "استبعاد",
    "ppm.ideas.empty": "لا أفكار مفتوحة — سجّل واحدة أعلاه.",
    "ppm.scenarios.title": "تخطيط السيناريوهات",
    "ppm.scenarios.name": "اسم السيناريو",
    "ppm.scenarios.cap": "سقف الميزانية (رئيسي)",
    "ppm.scenarios.create": "إنشاء",
    "ppm.scenarios.evaluate": "تقييم",
    "ppm.scenarios.commit": "اعتماد",
    "ppm.scenarios.feasible": "قابل للتنفيذ",
    "ppm.scenarios.exposure": "التعرض",
    "ppm.scenarios.alignment": "المواءمة",
    "ppm.objectives.title": "الأهداف (OKR)",
    "ppm.objectives.formTitle": "عنوان الهدف",
    "ppm.objectives.register": "تسجيل",
    "ppm.objectives.alignment": "المواءمة",
    "ppm.objectives.totalWeight": "الوزن الإجمالي",
    "ppm.objectives.mapHint": "اربط العناصر بالأهداف من لوحة حوكمة كل عنصر.",
    "ppm.capacity.title": "سعة الموارد",
    "ppm.capacity.person": "الشخص",
    "ppm.capacity.allocated": "المخصص",
    "ppm.capacity.load": "الحمل",
    "ppm.capacity.apply": "تطبيق",
    "ppm.capacity.empty": "لا تخصيصات بعد — أضفها من لوحة حوكمة عنصر.",
    "ppm.reports.title": "التقارير",
    "ppm.reports.name": "اسم التقرير",
    "ppm.reports.save": "حفظ",
    "ppm.reports.run": "تشغيل",
    "ppm.reports.rows": "صفوف",
    "ppm.gov.title": "الحوكمة",
    "ppm.gov.backToItem": "← عودة إلى عنصر العمل",
    "ppm.gov.gates": "مسار البوابات",
    "ppm.gov.recordDecision": "تسجيل القرار",
    "ppm.gov.journeyComplete": "اكتمل مسار البوابات.",
    "ppm.gov.risks": "المخاطر",
    "ppm.gov.raise": "تسجيل",
    "ppm.gov.escalate": "تصعيد",
    "ppm.gov.budget": "الميزانية",
    "ppm.gov.addLine": "إضافة بند",
    "ppm.gov.benefits": "المنافع",
    "ppm.gov.declare": "إعلان",
    "ppm.gov.realize": "تحقيق",
    "ppm.gov.objectives": "الأهداف",
    "ppm.gov.map": "ربط",
    "ppm.gov.noMappings": "لا روابط أهداف بعد.",
    "ppm.gov.milestones": "المعالم",
    "ppm.gov.add": "إضافة",
    "ppm.gov.complete": "إكمال",
    "ppm.gov.overdue": "متأخر",
    "ppm.gov.done": "تم",
    "ppm.gov.allocations": "التخصيصات",
    "ppm.gov.allocate": "تخصيص",
    "ppm.schedule.title": "الجدول الزمني للمحفظة",
    "ppm.schedule.dependencies": "التبعيات",
    "ppm.schedule.undated": "بدون تاريخ",
    "ppm.schedule.critical": "حرج",
    "ppm.schedule.portfoliosOnly": "تُرسم الجداول لكل محفظة مظلّية.",
    "auth.signin": "تسجيل الدخول",
    "auth.signout": "تسجيل الخروج",
    "share.email": "إرسال الرابط بالبريد",
    "share.linkedin": "المشاركة على LinkedIn",
    "share.reddit": "المشاركة على Reddit",
    "share.bluesky": "المشاركة على Bluesky",
    "share.mastodon": "المشاركة على Mastodon",
    "splash.hero.secondary": "اكتشف ما بالداخل",
    "splash.benefits.title": "لماذا تختارها الفرق",
    "splash.features.title": "ما يمكنك فعله",
    "splash.trust.title": "مصمَّم للثقة",
    "splash.trust.1.title": "تسجيل دخول بلا كلمة مرور",
    "splash.trust.1.body":
      "رابط سحري يصل إلى بريدك الإلكتروني: لا كلمة مرور لتُسرَّب أو يُعاد استخدامها.",
    "splash.trust.2.title": "أذونات قائمة على السمات",
    "splash.trust.2.body":
      "قواعد دقيقة تحدد من يجوز له القراءة أو الكتابة أو الدمج أو الحذف.",
    "splash.trust.3.title": "سجل تدقيق يكشف العبث",
    "splash.trust.3.body": "سجل للإضافة فقط يوثّق كل تغيير ومن أجراه.",
    "splash.trust.4.title": "ضوابط الخصوصية",
    "splash.trust.4.body":
      "تُخفى التفاصيل الحساسة ما لم يكن من حقك الاطلاع عليها.",
    "splash.trust.5.title": "معايير مفتوحة",
    "splash.trust.5.body":
      "REST مع OpenAPI، وHL7 FHIR حيثما تحتاجه الأنظمة الصحية.",
    "splash.trust.6.title": "يتحدث لغتك",
    "splash.trust.6.body":
      "العربية والصينية والألمانية والإنجليزية والفرنسية والهندية والإسبانية والويلزية.",
    "splash.cta.title": "هل أنت مستعد للبدء؟",
    "splash.cta.body":
      "سجّل الدخول برابط سحري يصلك على بريدك الإلكتروني. لا حاجة لكلمة مرور.",
    "splash.hero.title": "كل خطة في رؤية واحدة متصلة",
    "splash.hero.subtitle":
      "أدر المحافظ والمشاريع والمنتجات في شجرة خطط واحدة متداخلة، من الفكرة الأولى حتى التسليم، مع حوكمة وجداول زمنية وسجل تدقيق مدمجة.",
    "splash.benefits.1.title": "شجرة خطط واحدة",
    "splash.benefits.1.body":
      "يمكن لأي خطة أن تحتوي على أي خطة أخرى، من المحفظة كاملة إلى مهمة واحدة.",
    "splash.benefits.2.title": "الصحة بنظرة واحدة",
    "splash.benefits.2.body":
      "تجمع لوحات المعلومات حالة المرحلة والمخاطر والميزانية عبر كل الخطط.",
    "splash.benefits.3.title": "خطط مكررة أقل",
    "splash.benefits.3.body":
      "تنبّه المطابقة إلى الخطة المكررة المحتملة لحظة إنشائها، ويُبقي الدمج واحدة فقط.",
    "splash.benefits.4.title": "قرارات مبنية على الأدلة",
    "splash.benefits.4.body":
      "تُظهر العروض التنفيذية والمالية والتقنية ما يحتاج إلى اهتمام الآن.",
    "splash.benefits.5.title": "عمل يسير بسلاسة",
    "splash.benefits.5.body":
      "تُظهر لوحات كانبان ومخططات الإنجاز التقدم الفعلي لا الحالة المتمنّاة.",
    "splash.benefits.6.title": "من الفكرة إلى التسليم",
    "splash.benefits.6.body":
      "تتحول الأفكار إلى مقترحات ثم إلى خطط عبر مسار يراه الجميع.",
    "splash.features.1.title": "خطط متداخلة",
    "splash.features.1.body":
      "تصنيف اختياري للنوع ورابط إلى الخطة الأم، مع تجميع للنتائج عبر كل مستوى.",
    "splash.features.2.title": "لوحات المهام",
    "splash.features.2.body":
      "لوحة كانبان وسباقات عمل ومخطط إنجاز صادق لكل خطة.",
    "splash.features.3.title": "الحوكمة",
    "splash.features.3.body":
      "بوابات المراحل والمخاطر وبنود الميزانية والفوائد والمعالم في لوحة واحدة.",
    "splash.features.4.title": "الجدول الزمني وغانت",
    "splash.features.4.body":
      "خطط فرعية مؤرَّخة واعتماديات والمسار الحرج على مخطط غانت.",
    "splash.features.5.title": "الاستقبال والسيناريوهات",
    "splash.features.5.body":
      "التقط الأفكار وصوّت على المقترحات وقارن محافظ «ماذا لو».",
    "splash.features.6.title": "الأهداف والسعة",
    "splash.features.6.body":
      "اربط الخطط بأهداف OKR وشاهد عبء كل شخص مع تنبيه على الإفراط في التكليف.",
    "nav.tour": "جولة",
    "splash.hero.tour": "ابدأ الجولة",
    "tour.head": "ابدأ الجولة",
    "tour.toc": "في هذه الصفحة",
    "tour.open": "افتح هذه الشاشة",
    "tour.top": "العودة إلى الأعلى",
    "tour.start.title": "قبل أن تبدأ",
    "tour.start.summary":
      "تحتاج إلى حساب للعمل مع البيانات الفعلية. يستغرق تسجيل الدخول أقل من دقيقة ولا يتطلب كلمة مرور.",
    "tour.start.step.1":
      "اختر «تسجيل الدخول» في أعلى اليمين وأدخل بريدك الإلكتروني.",
    "tour.start.step.2":
      "افتح الرابط السحري الذي نرسله إلى بريدك. يعمل مرة واحدة وتنتهي صلاحيته سريعًا.",
    "tour.start.step.3":
      "تعود إلى التطبيق وقد سجّلت الدخول، دون شيء لتتذكره أو تعيده.",
    "tour.start.step.4":
      "استخدم الأزرار بجوار «تسجيل الدخول» لتغيير السمة واللغة وحجم النص أو لمشاركة الصفحة.",
    "tour.intro":
      "جولة إرشادية في سجل الخطط: كيف تنشئ خطة، وتدير لوحة تسليمها، وتقرأ تدفقها، وتنقل فكرة حتى تصبح خطة، وتوجّهها عبر الحوكمة.",
    "tour.s1.title": "إنشاء خطة",
    "tour.s1.summary":
      "سجّل خطة باسم وتسمية نوع اختيارية وخطة أم، لتقع ضمن شجرة الخطط الواحدة.",
    "tour.s1.step.1":
      "افتح الخطط واختر جديد (أو انتقل مباشرة إلى نموذج الخطة الجديدة).",
    "tour.s1.step.2":
      "املأ حقل الاسم وهو إلزامي، ثم اختر اختياريًا النوع والحالة والأولوية، وأضف رمزًا والجهة المالكة ووسومًا وكلمات مفتاحية.",
    "tour.s1.step.3":
      "حدّد معرّف المحفظة الأم (pid) لوضع الخطة داخل خطة أخرى، وأضف أي معرّفات لديك بالفعل.",
    "tour.s1.step.4": "اختر إنشاء. تُحفظ الخطة وتصل إلى صفحة تفاصيلها.",
    "tour.s2.title": "العثور على خطة ومعالجة التكرارات",
    "tour.s2.summary":
      "صفِّ قائمة الخطط وافتح سجلًا وتحقق مما إذا كان يكرر خطة أخرى قبل دمجه.",
    "tour.s2.step.1":
      "في الخطط، استخدم مرشح الشبكة للتضييق بحسب الاسم، ثم افتح خطة لرؤية نوعها وحالتها ورمزها وجهتها المالكة ووسومها ومعرّفاتها.",
    "tour.s2.step.2":
      "في صفحة التفاصيل اختر فحص التكرارات. تظهر التطابقات المحتملة تحت التكرارات المحتملة مع درجاتها.",
    "tour.s2.step.3":
      "افتح الخطة المطابقة للمقارنة بين الاثنتين، ثم استخدم تعديل لتصحيح أي من السجلين.",
    "tour.s2.step.4":
      "في الدمج، أدخل معرّف الخطة الباقية ومعرّف الخطة المكررة، واختر تحميل المعاينة ثم دمج. يُحذف المكرر حذفًا منطقيًا ويُدرج ضمن عمليات الدمج الأخيرة.",
    "tour.s3.title": "إدارة لوحة التسليم",
    "tour.s3.summary":
      "لكل خطة لوحة كانبان مع سباقات ومخطط احتراق لتتبع مهامها.",
    "tour.s3.step.1": "افتح خطة واختر اللوحة.",
    "tour.s3.step.2":
      "أدخل عنوان مهمة جديدة ونقاط قصة اختيارية وسباقًا، ثم اختر Add task.",
    "tour.s3.step.3":
      "اسحب بطاقة بين Todo وIn progress وIn review وDone وBlocked. يُحفظ كل سحب كتغيير في الحالة.",
    "tour.s3.step.4":
      "تحت Sprints، أدخل اسم سباق مع تاريخ البدء والانتهاء واختر Add sprint. حدّده لرؤية مخطط الاحتراق، واستخدم أقسام الاجتماع اليومي وملاحظات المراجعة والسرعة.",
    "tour.s4.title": "قراءة تدفق الخطة",
    "tour.s4.summary":
      "يُظهر التحليل المبني على الزمن أين يذهب الوقت التقويمي للخطة، لا مجرد انشغال الناس.",
    "tour.s4.step.1": "افتح خطة واختر Flow.",
    "tour.s4.step.2":
      "اقرأ أولًا البطاقات الرئيسية: Service level expectation وFlow efficiency وFirst pass yield وWork in progress.",
    "tour.s4.step.3":
      "راجع Aging work in progress لمعرفة العناصر التي انتظرت أطول من المتوقع، ثم Blocked وRework.",
    "tour.s4.step.4":
      "استخدم نافذة Cumulative flow وترتيب Constraints وDistributions لمعرفة ما يبطئ التسليم. لا شيء هنا يرتّب الأفراد.",
    "tour.s5.title": "من الفكرة إلى الخطة",
    "tour.s5.summary":
      "التقط فكرة ودع الناس يصوّتون، ثم انقلها عبر مقترح إلى خطة حقيقية.",
    "tour.s5.step.1":
      "افتح الأفكار واستخدم تسجيل مع عنوان الفكرة وعرضها. يصوّت الناس بالسهم لأعلى وتأتي الأفكار الأكثر أصواتًا أولًا.",
    "tour.s5.step.2":
      "اختر هدف التحويل ثم إلى مقترح. يمكن رفض فكرة لن يعمل عليها أحد.",
    "tour.s5.step.3":
      "افتح المقترحات (استقبال الأعمال). يُقدَّم المسودة ثم تُراجع ثم تُعتمد أو تُرفض. استخدم duplicates? للتحقق من الطلب المتكرر.",
    "tour.s5.step.4":
      "اختر promote على مقترح معتمد. يصبح خطة، ويقودك رابط عنصر العمل إليها.",
    "tour.s6.title": "توجيه خطة عبر الحوكمة",
    "tour.s6.summary":
      "تجمع لوحة واحدة بوابات الخطة ومخاطرها وميزانيتها وفوائدها ومعالمها وتخصيصاتها.",
    "tour.s6.step.1": "افتح خطة واختر الحوكمة.",
    "tour.s6.step.2":
      "تحت مسار البوابات، اختر قرارًا (approved أو approved_with_conditions أو hold أو rejected) ثم تسجيل القرار للانتقال إلى البوابة التالية.",
    "tour.s6.step.3":
      "أضف خطرًا جديدًا وصعّده إن تفاقم. أضف بنود ميزانية بفئة ومبلغ مخطط، وأعلن الفوائد ثم حقّقها عند حصولها.",
    "tour.s6.step.4":
      "أضف معالم وعلّمها مكتملة، واستخدم Allocate لمنح الأشخاص سعة. يرسم رابط الجدول الزمني التواريخ والتبعيات.",
    "signin.sso": "تسجيل الدخول عبر SSO",
    "signin.oidc": "تسجيل الدخول باستخدام {provider}",
    "signin.oidcError": "لم يكتمل تسجيل الدخول. يرجى المحاولة مرة أخرى.",
    "signin.oidcDenied": "تم إلغاء تسجيل الدخول أو لم تسمح به مؤسستك.",
    "signin.oidcUnavailable":
      "خدمة تسجيل الدخول غير متاحة. يرجى المحاولة لاحقًا.",
  },
  "bn-001": {
    "nav.merge": "একত্রীকরণ",
    "merge.title": "পরিকল্পনা একত্র করুন",
    "merge.mainId": "টিকে থাকা পরিকল্পনার আইডি",
    "merge.mainIdHint": "যে পরিকল্পনাটি রাখা হবে।",
    "merge.dupId": "সদৃশ পরিকল্পনার আইডি",
    "merge.dupIdHint": "যে পরিকল্পনাটি মূলটিতে মিশে যাবে এবং সফট-ডিলিট হবে।",
    "merge.reason": "কারণ",
    "merge.reasonHint": "ঐচ্ছিক; একত্রীকরণের ইতিহাসে লিপিবদ্ধ হয়।",
    "merge.reasonPlaceholder": "সদৃশ হওয়া নিশ্চিত",
    "merge.loadPreview": "প্রিভিউ লোড করুন",
    "merge.merging": "একত্র করা হচ্ছে…",
    "merge.merge": "একত্র করুন",
    "merge.bothIdsRequired": "দুটি পরিকল্পনার আইডিই প্রয়োজন।",
    "merge.mustDiffer": "টিকে থাকা ও সদৃশ পরিকল্পনা আলাদা হতে হবে।",
    "merge.preview": "প্রিভিউ",
    "merge.main": "টিকে থাকা পরিকল্পনা",
    "merge.duplicate": "সদৃশ পরিকল্পনা",
    "merge.completed": "একত্রীকরণ সম্পন্ন হয়েছে",
    "merge.viewMain": "টিকে থাকা পরিকল্পনা দেখুন",
    "merge.recent": "সাম্প্রতিক একত্রীকরণ",
    "merge.recentEmpty": "এখনো কোনো একত্রীকরণ লিপিবদ্ধ হয়নি।",
    "merge.mergedAt": "একত্র করার সময়",
    "merge.actor": "সম্পাদনকারী",
    "merge.tooLong":
      "দুটি পরিকল্পনা একসঙ্গে একটি পরিকল্পনার অনুমোদিত সীমার চেয়ে বেশি ধারণ করে, যেমন অতিরিক্ত কীওয়ার্ড বা বিকল্প নাম। একটি ছোট করুন, তারপর আবার একত্র করুন।",
    "merge.linked":
      "পরিকল্পনা দুটি একত্র করা হয়নি: অন্য পরিকল্পনা সদৃশ পরিকল্পনাটির বা এর কাজগুলির সঙ্গে যুক্ত। আগে সেই সংযোগগুলি সরান, তারপর আবার একত্র করুন।",
    "merge.confirm": "{dup}-কে {main}-এর সঙ্গে একত্র করবেন? সদৃশটি সফট-ডিলিট হবে।",
    "ppm.nav.engineering": "প্রকৌশল",
    "ppm.nav.calendar": "ক্যালেন্ডার",
    "ppm.common.board": "বোর্ড",
    "ppm.nav.board": "বোর্ড",
    "ppm.nav.auditor": "নিরীক্ষক",
    "ppm.nav.compliance": "সম্মতি",
    "ppm.nav.risk": "ঝুঁকি",
    "ppm.nav.security": "নিরাপত্তা",
    "ppm.nav.regulator": "নিয়ন্ত্রক",
    "ppm.nav.executive": "নির্বাহী",
    "ppm.nav.financials": "আর্থিক",
    "ppm.nav.technology": "প্রযুক্তি",
    "ppm.nav.gantt": "গ্যান্ট",
    "brand.name": "Main X · পরিকল্পনা",
    "nav.toggle": "নেভিগেশন দেখান/লুকান",
    "nav.cases": "পরিকল্পনা",
    "nav.newCase": "নতুন পরিকল্পনা",
    "chrome.language": "ভাষা",
    "nav.share": "শেয়ার",
    "nav.text_size": "লেখার আকার",
    "share.copy_link": "লিংক কপি করুন",
    "share.copied": "লিংক কপি হয়েছে",
    "share.copy_failed": "কপি করা যায়নি — ঠিকানা-বার থেকে কপি করুন",
    "chrome.theme": "থিম",
    "chrome.theme_system": "এই ডিভাইস অনুসরণ করুন",
    "session.title": "সেশন",
    "session.tokenAttached": "টোকেন যুক্ত আছে।",
    "session.clearToken": "টোকেন মুছুন",
    "session.noToken": "কোনো টোকেন নেই।",
    "session.signIn": "সাইন ইন",
    "session.pasteToken": "একটি টোকেন পেস্ট করুন",
    "session.accessToken": "অ্যাক্সেস টোকেন",
    "session.pastePlaceholder": "অ্যাক্সেস টোকেন পেস্ট করুন",
    "session.useToken": "টোকেন ব্যবহার করুন",
    "session.hint": "authentication-service থেকে (ম্যাজিক-লিংক সাইন-ইন)।",
    "list.title": "পরিকল্পনা",
    "list.new": "নতুন",
    "list.loading": "লোড হচ্ছে…",
    "list.empty": "এখনও কোনো পরিকল্পনা নেই।",
    "list.createOne": "একটি তৈরি করুন",
    "list.loadFailed": "পরিকল্পনাগুলি লোড করা যায়নি",
    "detail.loading": "লোড হচ্ছে…",
    "detail.notFound": "পাওয়া যায়নি",
    "detail.caseType": "ধরন:",
    "detail.status": "অবস্থা:",
    "detail.priority": "অগ্রাধিকার:",
    "detail.agency": "মালিক সংস্থা:",
    "detail.caseNumber": "কোড:",
    "detail.opened": "মূল পরিকল্পনা:",
    "detail.subjects": "ট্যাগ:",
    "detail.identifiers": "শনাক্তকারী:",
    "detail.keywords": "কীওয়ার্ড:",
    "detail.id": "আইডি:",
    "detail.edit": "সম্পাদনা",
    "detail.checkDuplicates": "সদৃশ যাচাই করুন",
    "detail.checking": "যাচাই করা হচ্ছে…",
    "detail.checkFailed": "যাচাই ব্যর্থ হয়েছে",
    "detail.delete": "মুছুন",
    "detail.potentialDuplicates": "সম্ভাব্য সদৃশ",
    "detail.noneAboveThreshold": "মিলের সীমার ওপরে কিছু নেই।",
    "new.title": "নতুন পরিকল্পনা",
    "new.create": "তৈরি করুন",
    "edit.title": "পরিকল্পনা সম্পাদনা",
    "edit.loading": "লোড হচ্ছে…",
    "edit.notFound": "পাওয়া যায়নি",
    "edit.saveChanges": "পরিবর্তন সংরক্ষণ করুন",
    "form.title": "নাম",
    "form.caseType": "ধরন",
    "form.status": "অবস্থা",
    "form.priority": "অগ্রাধিকার",
    "form.caseNumber": "কোড",
    "form.openedDate": "মূল পরিকল্পনা (pid)",
    "form.agencyId": "মালিক সংস্থার আইডি",
    "form.agencyName": "মালিক সংস্থার নাম",
    "form.alternateTitles": "বিকল্প শিরোনাম",
    "form.subjects": "ট্যাগ",
    "form.keywords": "কীওয়ার্ড",
    "form.sameAs": "একই-এর URL",
    "form.languages": "ভাষা",
    "form.commaSeparated": "(কমা দিয়ে আলাদা)",
    "form.commaSeparatedIso": "(একটি ভাষার ট্যাগ, যেমন en বা bn)",
    "form.identifiers": "শনাক্তকারী",
    "form.valuePlaceholder": "মান",
    "form.remove": "সরান",
    "form.addIdentifier": "+ শনাক্তকারী যোগ করুন",
    "form.empty": "—",
    "form.save": "সংরক্ষণ",
    "form.saving": "সংরক্ষণ করা হচ্ছে…",
    "form.titleRequired": "নাম আবশ্যক।",
    "form.saveFailed": "সংরক্ষণ ব্যর্থ হয়েছে",
    "form.sessionEnded":
      "আপনার সেশন শেষ হয়েছে। আপনি যা লিখেছেন তা এখানেই আছে: নতুন ট্যাবে আবার সাইন ইন করুন, তারপর সংরক্ষণ করুন।",
    "form.signInNewTab": "আবার সাইন ইন করুন (নতুন ট্যাব খুলবে)",
    "form.leaveUnsaved":
      "আপনার কিছু পরিবর্তন সংরক্ষিত হয়নি। তবুও কি এই পাতা ছেড়ে যাবেন?",
    "ppm.nav.dashboard": "ড্যাশবোর্ড",
    "ppm.nav.proposals": "প্রস্তাব",
    "ppm.nav.ideas": "ধারণা",
    "ppm.nav.scenarios": "পরিস্থিতি",
    "ppm.nav.objectives": "উদ্দেশ্য",
    "ppm.nav.capacity": "সক্ষমতা",
    "ppm.nav.reports": "প্রতিবেদন",
    "ppm.common.loadFailed": "লোড ব্যর্থ হয়েছে",
    "ppm.common.actionFailed": "কাজটি ব্যর্থ হয়েছে",
    "ppm.common.loading": "লোড হচ্ছে…",
    "ppm.common.asOf": "অনুযায়ী",
    "ppm.common.governance": "শাসন-ব্যবস্থা",
    "ppm.common.schedule": "সময়সূচি",
    "ppm.dashboard.title": "পোর্টফোলিও ড্যাশবোর্ড",
    "ppm.dashboard.workItems": "কাজের আইটেম",
    "ppm.dashboard.openProposals": "খোলা প্রস্তাব",
    "ppm.dashboard.materializedRisks": "বাস্তবায়িত ঝুঁকি",
    "ppm.dashboard.exposure": "খোলা ঝুঁকির এক্সপোজার",
    "ppm.dashboard.violations": "সময়সূচির লঙ্ঘন",
    "ppm.dashboard.overAllocated": "অতিরিক্ত বরাদ্দপ্রাপ্ত ব্যক্তি",
    "ppm.dashboard.collection": "সংগ্রহ",
    "ppm.dashboard.total": "মোট",
    "ppm.dashboard.red": "লাল",
    "ppm.dashboard.amber": "হলুদ",
    "ppm.dashboard.green": "সবুজ",
    "ppm.dashboard.stages": "পর্যায়",
    "ppm.proposals.title": "কাজের প্রবেশ",
    "ppm.proposals.formTitle": "প্রস্তাবের শিরোনাম",
    "ppm.proposals.formSummary": "সারসংক্ষেপ",
    "ppm.proposals.requested": "অনুরোধকৃত (প্রধান একক)",
    "ppm.proposals.open": "প্রস্তাব খুলুন",
    "ppm.proposals.filter": "ফিল্টার:",
    "ppm.proposals.allOpen": "সব খোলা",
    "ppm.proposals.duplicates": "সদৃশ?",
    "ppm.proposals.noDuplicates": "কোনো সদৃশ চাহিদা পাওয়া যায়নি।",
    "ppm.proposals.workItem": "কাজের আইটেম",
    "ppm.ideas.title": "ধারণা",
    "ppm.ideas.formTitle": "ধারণার শিরোনাম",
    "ppm.ideas.formPitch": "উপস্থাপনা",
    "ppm.ideas.capture": "ধারণ করুন",
    "ppm.ideas.convertTarget": "রূপান্তরের লক্ষ্য:",
    "ppm.ideas.toProposal": "প্রস্তাবে",
    "ppm.ideas.dismiss": "বাতিল করুন",
    "ppm.ideas.empty": "কোনো খোলা ধারণা নেই — ওপরে একটি ধারণ করুন।",
    "ppm.scenarios.title": "পরিস্থিতি পরিকল্পনা",
    "ppm.scenarios.name": "পরিস্থিতির নাম",
    "ppm.scenarios.cap": "বাজেটের সীমা (প্রধান)",
    "ppm.scenarios.create": "তৈরি করুন",
    "ppm.scenarios.evaluate": "মূল্যায়ন করুন",
    "ppm.scenarios.commit": "অনুমোদন করুন",
    "ppm.scenarios.feasible": "সম্ভবপর",
    "ppm.scenarios.exposure": "এক্সপোজার",
    "ppm.scenarios.alignment": "সামঞ্জস্য",
    "ppm.objectives.title": "উদ্দেশ্য (OKR)",
    "ppm.objectives.formTitle": "উদ্দেশ্যের শিরোনাম",
    "ppm.objectives.register": "নিবন্ধন করুন",
    "ppm.objectives.alignment": "সামঞ্জস্য",
    "ppm.objectives.totalWeight": "মোট ওজন",
    "ppm.objectives.mapHint":
      "প্রতিটি আইটেমের শাসন-ব্যবস্থা প্যানেল থেকে আইটেমগুলোকে উদ্দেশ্যের সঙ্গে যুক্ত করুন।",
    "ppm.capacity.title": "সম্পদ সক্ষমতা",
    "ppm.capacity.person": "ব্যক্তি",
    "ppm.capacity.allocated": "বরাদ্দকৃত",
    "ppm.capacity.load": "কাজের চাপ",
    "ppm.capacity.apply": "প্রয়োগ করুন",
    "ppm.capacity.empty":
      "এখনো কোনো বরাদ্দ নেই — আইটেমের শাসন-ব্যবস্থা প্যানেলে যোগ করুন।",
    "ppm.reports.title": "প্রতিবেদন",
    "ppm.reports.name": "প্রতিবেদনের নাম",
    "ppm.reports.save": "সংরক্ষণ",
    "ppm.reports.run": "চালান",
    "ppm.reports.rows": "সারি",
    "ppm.gov.title": "শাসন-ব্যবস্থা",
    "ppm.gov.backToItem": "← কাজের আইটেমে ফিরুন",
    "ppm.gov.gates": "গেট-যাত্রা",
    "ppm.gov.recordDecision": "সিদ্ধান্ত লিপিবদ্ধ করুন",
    "ppm.gov.journeyComplete": "গেট-যাত্রা সম্পূর্ণ।",
    "ppm.gov.risks": "ঝুঁকি",
    "ppm.gov.raise": "উত্থাপন",
    "ppm.gov.escalate": "উর্ধ্বতনকে জানান",
    "ppm.gov.budget": "বাজেট",
    "ppm.gov.addLine": "লাইন যোগ করুন",
    "ppm.gov.benefits": "সুবিধা",
    "ppm.gov.declare": "ঘোষণা",
    "ppm.gov.realize": "অর্জন",
    "ppm.gov.objectives": "উদ্দেশ্য",
    "ppm.gov.map": "যুক্ত করুন",
    "ppm.gov.noMappings": "এখনো কোনো উদ্দেশ্য-সংযোগ নেই।",
    "ppm.gov.milestones": "মাইলফলক",
    "ppm.gov.add": "যোগ করুন",
    "ppm.gov.complete": "সম্পন্ন",
    "ppm.gov.overdue": "বিলম্বিত",
    "ppm.gov.done": "সমাপ্ত",
    "ppm.gov.allocations": "বরাদ্দ",
    "ppm.gov.allocate": "বরাদ্দ করুন",
    "ppm.schedule.title": "পোর্টফোলিও সময়সূচি",
    "ppm.schedule.dependencies": "নির্ভরতা",
    "ppm.schedule.undated": "তারিখহীন",
    "ppm.schedule.critical": "ক্রিটিক্যাল",
    "ppm.schedule.portfoliosOnly": "সময়সূচি প্রতিটি পোর্টফোলিও-ছাতার জন্য আঁকা হয়।",
    "auth.signin": "সাইন ইন",
    "auth.signout": "সাইন আউট",
    "share.email": "লিংক ইমেল করুন",
    "share.linkedin": "LinkedIn-এ শেয়ার করুন",
    "share.reddit": "Reddit-এ শেয়ার করুন",
    "share.bluesky": "Bluesky-তে শেয়ার করুন",
    "share.mastodon": "Mastodon-এ শেয়ার করুন",
    "splash.hero.secondary": "ভেতরে কী আছে দেখুন",
    "splash.benefits.title": "কেন দলগুলো এটি বেছে নেয়",
    "splash.features.title": "আপনি কী করতে পারেন",
    "splash.trust.title": "আস্থার জন্য তৈরি",
    "splash.trust.1.title": "পাসওয়ার্ডবিহীন সাইন-ইন",
    "splash.trust.1.body":
      "আপনার ইমেলে পাঠানো একটি ম্যাজিক লিংক: ফাঁস বা পুনর্ব্যবহারের মতো কোনো পাসওয়ার্ড নেই।",
    "splash.trust.2.title": "বৈশিষ্ট্যভিত্তিক অনুমতি",
    "splash.trust.2.body":
      "সূক্ষ্ম নিয়ম ঠিক করে কে পড়তে, লিখতে, একত্র করতে বা মুছতে পারবেন।",
    "splash.trust.3.title": "ছেঁড়াফাঁড়া ধরা পড়ে এমন নিরীক্ষা-খতিয়ান",
    "splash.trust.3.body":
      "শুধু-যোগ-করা ইতিহাসে প্রতিটি পরিবর্তন ও কে করেছেন তা লিপিবদ্ধ থাকে।",
    "splash.trust.4.title": "গোপনীয়তা নিয়ন্ত্রণ",
    "splash.trust.4.body":
      "সংবেদনশীল তথ্য ঢাকা থাকে, যদি না আপনি তা দেখার অধিকারী হন।",
    "splash.trust.5.title": "মুক্ত মান",
    "splash.trust.5.body":
      "OpenAPI-সহ REST, এবং স্বাস্থ্য ব্যবস্থার প্রয়োজনে HL7 FHIR।",
    "splash.trust.6.title": "আপনার ভাষায় কথা বলে",
    "splash.trust.6.body":
      "আরবি, চীনা, ইংরেজি, ফরাসি, জার্মান, হিন্দি, স্প্যানিশ ও ওয়েলশ।",
    "splash.cta.title": "শুরু করতে প্রস্তুত?",
    "splash.cta.body":
      "ইমেলে পাঠানো ম্যাজিক লিংক দিয়ে সাইন ইন করুন। কোনো পাসওয়ার্ড লাগবে না।",
    "splash.hero.title": "প্রতিটি পরিকল্পনা, একটি সংযুক্ত দৃশ্য",
    "splash.hero.subtitle":
      "পোর্টফোলিও, প্রকল্প ও পণ্য একটি পুনরাবৃত্তিমূলক পরিকল্পনা-বৃক্ষে পরিচালনা করুন, প্রথম ধারণা থেকে বাস্তবায়ন পর্যন্ত, শাসন-ব্যবস্থা, সময়সূচি ও নিরীক্ষা-খতিয়ান সহ।",
    "splash.benefits.1.title": "একটি পরিকল্পনা-বৃক্ষ",
    "splash.benefits.1.body":
      "প্রতিটি পরিকল্পনা অন্য যেকোনো পরিকল্পনাকে ধারণ করতে পারে, পুরো পোর্টফোলিও থেকে একটি কাজ পর্যন্ত।",
    "splash.benefits.2.title": "এক নজরে সুস্থতা",
    "splash.benefits.2.body":
      "ড্যাশবোর্ড সব পরিকল্পনার পর্যায়, ঝুঁকি ও বাজেটের অবস্থা একত্র করে দেখায়।",
    "splash.benefits.3.title": "কম সদৃশ পরিকল্পনা",
    "splash.benefits.3.body":
      "পরিকল্পনা তৈরির সময়ই মিলকরণ সম্ভাব্য সদৃশ চিহ্নিত করে, আর একত্রীকরণ একটি রাখে।",
    "splash.benefits.4.title": "প্রমাণসহ সিদ্ধান্ত",
    "splash.benefits.4.body":
      "নির্বাহী, অর্থ ও প্রযুক্তি দৃশ্য দেখায় এখন কী মনোযোগ চায়।",
    "splash.benefits.5.title": "প্রবাহমান কাজ",
    "splash.benefits.5.body":
      "কানবান বোর্ড ও বার্নডাউন চার্ট বাস্তব অগ্রগতি দেখায়, আশাবাদী অবস্থা নয়।",
    "splash.benefits.6.title": "ধারণা থেকে বাস্তবায়ন",
    "splash.benefits.6.body":
      "ধারণা প্রস্তাব হয়, তারপর পরিকল্পনা, এমন এক ধারায় যা সবাই দেখতে পায়।",
    "splash.features.1.title": "পুনরাবৃত্তিমূলক পরিকল্পনা",
    "splash.features.1.body":
      "একটি ঐচ্ছিক ধরন-লেবেল ও মূল-লিংক, প্রতিটি স্তরের মধ্য দিয়ে সংকলনসহ।",
    "splash.features.2.title": "কাজের বোর্ড",
    "splash.features.2.body":
      "প্রতিটি পরিকল্পনার জন্য একটি কানবান বোর্ড, স্প্রিন্ট ও সৎ বার্নডাউন।",
    "splash.features.3.title": "শাসন-ব্যবস্থা",
    "splash.features.3.body":
      "পর্যায়-গেট, ঝুঁকি, বাজেট-লাইন, সুবিধা ও মাইলফলক একটি প্যানেলে।",
    "splash.features.4.title": "সময়সূচি ও Gantt",
    "splash.features.4.body":
      "তারিখযুক্ত উপ-পরিকল্পনা, নির্ভরতা ও ক্রিটিক্যাল পাথ Gantt চার্টে।",
    "splash.features.5.title": "প্রবেশ ও পরিস্থিতি",
    "splash.features.5.body":
      "ধারণা ধারণ করুন, প্রস্তাবে ভোট দিন এবং ধরা-যাক পোর্টফোলিওগুলো তুলনা করুন।",
    "splash.features.6.title": "উদ্দেশ্য ও সক্ষমতা",
    "splash.features.6.body":
      "পরিকল্পনাকে OKR-এর সঙ্গে মেলান এবং ব্যক্তিপ্রতি কাজের চাপ দেখুন, অতিরিক্ত বরাদ্দ চিহ্নিতসহ।",
    "nav.tour": "ভ্রমণ",
    "splash.hero.tour": "ভ্রমণ শুরু করুন",
    "tour.head": "ভ্রমণ শুরু করুন",
    "tour.toc": "এই পাতায়",
    "tour.open": "এই পর্দা খুলুন",
    "tour.top": "ওপরে ফিরুন",
    "tour.start.title": "শুরু করার আগে",
    "tour.start.summary":
      "প্রকৃত তথ্য নিয়ে কাজ করতে একটি অ্যাকাউন্ট লাগবে। সাইন ইন করতে এক মিনিটেরও কম লাগে এবং পাসওয়ার্ড লাগে না।",
    "tour.start.step.1":
      "ওপরে ডানদিকে সাইন ইন বেছে নিন এবং আপনার ইমেল ঠিকানা লিখুন।",
    "tour.start.step.2":
      "আমরা যে ম্যাজিক লিংক ইমেল করি তা খুলুন। এটি একবারই কাজ করে এবং দ্রুত মেয়াদ শেষ হয়।",
    "tour.start.step.3":
      "আপনি সাইন-ইন অবস্থায় অ্যাপে ফিরে আসবেন; মনে রাখার বা রিসেট করার কিছু নেই।",
    "tour.start.step.4":
      "থিম, ভাষা ও লেখার আকার বদলাতে বা পাতাটি শেয়ার করতে সাইন ইনের পাশের বোতামগুলো ব্যবহার করুন।",
    "tour.intro":
      "পরিকল্পনা-নিবন্ধনের একটি নির্দেশিত পরিক্রমা: কীভাবে পরিকল্পনা তৈরি করবেন, তার বাস্তবায়ন বোর্ড চালাবেন, প্রবাহ পড়বেন, একটি ধারণাকে পরিকল্পনা পর্যন্ত নিয়ে যাবেন এবং শাসন-ব্যবস্থার মাধ্যমে পরিচালনা করবেন।",
    "tour.s1.title": "একটি পরিকল্পনা তৈরি করুন",
    "tour.s1.summary":
      "একটি নাম, ঐচ্ছিক ধরন-লেবেল ও একটি মূল পরিকল্পনাসহ পরিকল্পনা নিবন্ধন করুন, যাতে এটি একটি পরিকল্পনা-বৃক্ষে বসে।",
    "tour.s1.step.1":
      "পরিকল্পনা খুলুন এবং নতুন বেছে নিন (অথবা সরাসরি নতুন-পরিকল্পনা ফর্মে যান)।",
    "tour.s1.step.2":
      "নাম পূরণ করুন, যা আবশ্যক, তারপর ঐচ্ছিকভাবে ধরন, অবস্থা ও অগ্রাধিকার বেছে নিন, এবং কোড, মালিক সংস্থা, ট্যাগ ও কীওয়ার্ড যোগ করুন।",
    "tour.s1.step.3":
      "পরিকল্পনাটিকে অন্য পরিকল্পনার ভেতরে রাখতে মূল পোর্টফোলিও (pid) ঠিক করুন এবং আপনার কাছে থাকা শনাক্তকারীগুলো যোগ করুন।",
    "tour.s1.step.4":
      "তৈরি করুন বেছে নিন। পরিকল্পনাটি সংরক্ষিত হয় এবং আপনি তার বিবরণ পাতায় পৌঁছান।",
    "tour.s2.title": "পরিকল্পনা খুঁজুন ও সদৃশ সামলান",
    "tour.s2.summary":
      "পরিকল্পনার তালিকা ফিল্টার করুন, একটি নথি খুলুন এবং একত্র করার আগে দেখুন সেটি অন্য পরিকল্পনার পুনরাবৃত্তি কি না।",
    "tour.s2.step.1":
      "পরিকল্পনা পাতায় গ্রিড ফিল্টার দিয়ে নাম অনুযায়ী তালিকা ছোট করুন, তারপর একটি পরিকল্পনা খুলে তার ধরন, অবস্থা, কোড, মালিক সংস্থা, ট্যাগ ও শনাক্তকারী দেখুন।",
    "tour.s2.step.2":
      "বিবরণ পাতায় সদৃশ যাচাই করুন বেছে নিন। সম্ভাব্য মিলগুলো স্কোরসহ সম্ভাব্য সদৃশ-এর অধীনে দেখা যায়।",
    "tour.s2.step.3":
      "দুটি তুলনা করতে মিলে যাওয়া পরিকল্পনা খুলুন, তারপর যেকোনো নথি ঠিক করতে সম্পাদনা ব্যবহার করুন।",
    "tour.s2.step.4":
      "একত্রীকরণ পাতায় টিকে থাকা পরিকল্পনার আইডি ও সদৃশ পরিকল্পনার আইডি দিন, প্রিভিউ লোড করুন বেছে নিন, তারপর একত্র করুন। সদৃশটি সফট-ডিলিট হয় এবং সাম্প্রতিক একত্রীকরণ-এর অধীনে তালিকাভুক্ত হয়।",
    "tour.s3.title": "বাস্তবায়ন বোর্ড চালান",
    "tour.s3.summary":
      "প্রতিটি পরিকল্পনার একটি কানবান বোর্ড আছে, স্প্রিন্ট ও বার্নডাউনসহ, কাজ ট্র্যাক করতে।",
    "tour.s3.step.1": "একটি পরিকল্পনা খুলুন এবং বোর্ড বেছে নিন।",
    "tour.s3.step.2":
      "নতুন কাজের শিরোনাম, ঐচ্ছিক স্টোরি পয়েন্ট ও একটি স্প্রিন্ট দিন, তারপর কাজ যোগ করুন বেছে নিন।",
    "tour.s3.step.3":
      "একটি কার্ড করণীয়, চলমান, পর্যালোচনাধীন, সম্পন্ন ও অবরুদ্ধ-এর মধ্যে টেনে আনুন। প্রতিটি টানা অবস্থা-পরিবর্তন হিসেবে সংরক্ষিত হয়।",
    "tour.s3.step.4":
      "স্প্রিন্ট-এর অধীনে শুরু ও শেষের তারিখসহ একটি স্প্রিন্টের নাম দিন এবং স্প্রিন্ট যোগ করুন বেছে নিন। বার্নডাউন দেখতে সেটি নির্বাচন করুন, এবং স্ট্যান্ডআপ, রেট্রো নোট ও গতি অংশগুলো ব্যবহার করুন।",
    "tour.s4.title": "একটি পরিকল্পনার প্রবাহ পড়ুন",
    "tour.s4.summary":
      "সময়-ভিত্তিক বিশ্লেষণ দেখায় একটি পরিকল্পনার ক্যালেন্ডার-সময় কোথায় যায়, শুধু মানুষ কতটা ব্যস্ত তা নয়।",
    "tour.s4.step.1": "একটি পরিকল্পনা খুলুন এবং প্রবাহ বেছে নিন।",
    "tour.s4.step.2":
      "প্রথমে প্রধান টাইলগুলো পড়ুন: সেবা-স্তরের প্রত্যাশা, প্রবাহ দক্ষতা, প্রথমবারে উত্তীর্ণের হার এবং চলমান কাজ।",
    "tour.s4.step.3":
      "প্রত্যাশার চেয়ে বেশি সময় অপেক্ষমাণ আইটেমের জন্য চলমান কাজের বয়স দেখুন, তারপর অবরুদ্ধ ও পুনঃকাজ দেখুন।",
    "tour.s4.step.4":
      "কী বিতরণ ধীর করছে তা দেখতে ক্রমপুঞ্জিত প্রবাহ উইন্ডো, সীমাবদ্ধতার র‍্যাঙ্কিং ও বিন্যাসগুলো ব্যবহার করুন। এখানে কোনো ব্যক্তিকে র‍্যাঙ্ক করা হয় না।",
    "tour.s5.title": "ধারণা থেকে পরিকল্পনা",
    "tour.s5.summary":
      "একটি ধারণা ধারণ করুন, মানুষকে ভোট দিতে দিন, তারপর প্রস্তাবের মধ্য দিয়ে একটি প্রকৃত পরিকল্পনায় নিয়ে যান।",
    "tour.s5.step.1":
      "ধারণা খুলুন এবং ধারণার শিরোনাম ও উপস্থাপনা দিয়ে ধারণ করুন ব্যবহার করুন। মানুষ ওপর-তীর দিয়ে ভোট দেয়, এবং সবচেয়ে বেশি ভোট পাওয়া ধারণা আগে আসে।",
    "tour.s5.step.2":
      "রূপান্তরের লক্ষ্য বেছে নিন এবং প্রস্তাবে বেছে নিন। যে ধারণায় কেউ কাজ করবে না তা বরং বাতিল করা যায়।",
    "tour.s5.step.3":
      "প্রস্তাব (কাজের প্রবেশ) খুলুন। একটি খসড়া জমা হয়, তারপর পর্যালোচিত হয়, তারপর অনুমোদিত বা প্রত্যাখ্যাত হয়। পুনরাবৃত্ত চাহিদা যাচাই করতে সদৃশ? ব্যবহার করুন।",
    "tour.s5.step.4":
      "অনুমোদিত প্রস্তাবে promote বেছে নিন। এটি একটি পরিকল্পনা হয়ে যায়, এবং কাজের আইটেমের লিংক আপনাকে সেখানে নিয়ে যায়।",
    "tour.s6.title": "শাসন-ব্যবস্থা দিয়ে পরিকল্পনা পরিচালনা করুন",
    "tour.s6.summary":
      "একটি প্যানেলে একটি পরিকল্পনার গেট, ঝুঁকি, বাজেট, সুবিধা, মাইলফলক ও বরাদ্দ থাকে।",
    "tour.s6.step.1": "একটি পরিকল্পনা খুলুন এবং শাসন-ব্যবস্থা বেছে নিন।",
    "tour.s6.step.2":
      "গেট-যাত্রা-র অধীনে একটি সিদ্ধান্ত (অনুমোদিত, শর্তসাপেক্ষে অনুমোদিত, স্থগিত বা প্রত্যাখ্যাত) বেছে নিন এবং পরের গেটে যেতে সিদ্ধান্ত লিপিবদ্ধ করুন।",
    "tour.s6.step.3":
      "নতুন ঝুঁকি উত্থাপন করুন এবং তা বাড়লে উর্ধ্বতনকে জানান। ক্যাটেগরি ও পরিকল্পিত অঙ্কসহ বাজেট লাইন যোগ করুন, এবং সুবিধা ঘোষণা করুন, তারপর সেগুলো আসার সঙ্গে সঙ্গে অর্জন করুন।",
    "tour.s6.step.4":
      "মাইলফলক যোগ করুন, সম্পন্ন চিহ্নিত করুন, এবং মানুষকে সক্ষমতা দিতে বরাদ্দ করুন ব্যবহার করুন। সময়সূচি লিংক তারিখ ও নির্ভরতা আঁকে।",
    "signin.sso": "SSO দিয়ে সাইন ইন করুন",
    "signin.oidc": "{provider} দিয়ে সাইন ইন করুন",
    "signin.oidcError": "সাইন-ইন সম্পন্ন হয়নি। অনুগ্রহ করে আবার চেষ্টা করুন।",
    "signin.oidcDenied":
      "সাইন-ইন বাতিল হয়েছে অথবা আপনার প্রতিষ্ঠান তা অনুমোদন করে না।",
    "signin.oidcUnavailable":
      "সাইন-ইন সেবায় পৌঁছানো যাচ্ছে না। অনুগ্রহ করে পরে আবার চেষ্টা করুন।",
  },
  "cy-001": {
    // Merge page (/plans/merge)
    "nav.merge": "Uno",
    "merge.title": "Uno cynlluniau",
    "merge.mainId": "ID y cynllun sy'n goroesi",
    "merge.mainIdHint": "Y cynllun sy'n cael ei gadw.",
    "merge.dupId": "ID y cynllun dyblyg",
    "merge.dupIdHint": "Y cynllun sy'n cael ei uno a'i ddileu'n feddal.",
    "merge.reason": "Rheswm",
    "merge.reasonHint": "Dewisol; caiff ei gofnodi yn hanes yr uno.",
    "merge.reasonPlaceholder": "Dyblyg wedi'i gadarnhau",
    "merge.loadPreview": "Llwytho rhagolwg",
    "merge.merging": "Yn uno…",
    "merge.merge": "Uno",
    "merge.bothIdsRequired": "Mae angen y ddau ID cynllun.",
    "merge.mustDiffer":
      "Rhaid i'r cynllun sy'n goroesi a'r dyblyg fod yn wahanol.",
    "merge.preview": "Rhagolwg",
    "merge.main": "Cynllun sy'n goroesi",
    "merge.duplicate": "Cynllun dyblyg",
    "merge.completed": "Uno wedi'i gwblhau",
    "merge.viewMain": "Gweld y cynllun sy'n goroesi",
    "merge.recent": "Unoiadau diweddar",
    "merge.recentEmpty": "Dim unoiadau wedi'u cofnodi eto.",
    "merge.mergedAt": "Amser uno",
    "merge.actor": "Gweithredwr",
    "merge.tooLong":
      "Mae'r ddau gynllun gyda'i gilydd yn dal mwy nag y caiff un cynllun, er enghraifft gormod o allweddeiriau neu enwau amgen. Byrhewch un ohonynt, yna unwch eto.",
    "merge.linked":
      "Ni chafodd y cynlluniau eu huno: mae cynlluniau eraill wedi'u cysylltu â'r cynllun dyblyg neu â'i dasgau. Tynnwch y cysylltiadau hynny yn gyntaf, yna unwch eto.",
    "merge.confirm":
      "Uno {dup} i mewn i {main}? Caiff y dyblyg ei ddileu'n feddal.",
    "ppm.nav.engineering": "Peirianneg",
    "ppm.nav.calendar": "Calendr",
    "ppm.common.board": "Bwrdd",
    "ppm.nav.board": "Bwrdd",
    "ppm.nav.auditor": "Archwilydd",
    "ppm.nav.compliance": "Cydymffurfiaeth",
    "ppm.nav.risk": "Risg",
    "ppm.nav.security": "Diogelwch",
    "ppm.nav.regulator": "Rheoleiddiwr",
    "ppm.nav.executive": "Gweithredol",
    "ppm.nav.financials": "Cyllid",
    "ppm.nav.technology": "Technoleg",
    "ppm.nav.gantt": "Gantt",
    "brand.name": "Main X · Cynlluniau",
    "nav.toggle": "Toglo'r llywio",
    "nav.cases": "Cynlluniau",
    "nav.newCase": "Cynllun newydd",
    "chrome.language": "Iaith",
    "nav.share": "Rhannu",
    "nav.text_size": "Maint testun",
    "share.copy_link": "Copïo dolen",
    "share.copied": "Dolen wedi'i chopïo",
    "share.copy_failed": "Methu copïo — copïwch o'r bar cyfeiriad",
    "chrome.theme": "Thema",
    "chrome.theme_system": "Dilyn y ddyfais hon",
    "session.title": "Sesiwn",
    "session.tokenAttached": "Tocyn ynghlwm.",
    "session.clearToken": "Clirio'r tocyn",
    "session.noToken": "Dim tocyn.",
    "session.signIn": "Mewngofnodi",
    "session.pasteToken": "Gludo tocyn",
    "session.accessToken": "Tocyn mynediad",
    "session.pastePlaceholder": "Gludo tocyn mynediad",
    "session.useToken": "Defnyddio tocyn",
    "session.hint": "O'r authentication-service (mewngofnodi dolen-hud).",
    "list.title": "Cynlluniau",
    "list.new": "Cynllun newydd",
    "list.loading": "Yn llwytho…",
    "list.empty": "Dim cynlluniau eto.",
    "list.createOne": "Creu un",
    "list.loadFailed": "Methwyd llwytho'r cynlluniau",
    "detail.loading": "Yn llwytho…",
    "detail.notFound": "Heb ei ganfod",
    "detail.caseType": "Math:",
    "detail.status": "Statws:",
    "detail.priority": "Blaenoriaeth:",
    "detail.agency": "Sefydliad perchennog:",
    "detail.caseNumber": "Cod:",
    "detail.opened": "Cynllun rhiant:",
    "detail.subjects": "Tagiau:",
    "detail.identifiers": "Dynodyddion:",
    "detail.keywords": "Allweddeiriau:",
    "detail.id": "ID:",
    "detail.edit": "Golygu",
    "detail.checkDuplicates": "Gwirio dyblygiadau",
    "detail.checking": "Yn gwirio…",
    "detail.checkFailed": "Methodd y gwiriad",
    "detail.delete": "Dileu",
    "detail.potentialDuplicates": "Dyblygiadau posibl",
    "detail.noneAboveThreshold": "Dim un uwchlaw'r trothwy cydweddu.",
    "new.title": "Cynllun newydd",
    "new.create": "Creu",
    "edit.title": "Golygu'r cynllun",
    "edit.loading": "Yn llwytho…",
    "edit.notFound": "Heb ei ganfod",
    "edit.saveChanges": "Cadw newidiadau",
    "form.title": "Enw",
    "form.caseType": "Math",
    "form.status": "Statws",
    "form.priority": "Blaenoriaeth",
    "form.caseNumber": "Cod",
    "form.openedDate": "Cynllun rhiant (pid)",
    "form.agencyId": "ID y sefydliad perchennog",
    "form.agencyName": "Enw'r sefydliad perchennog",
    "form.alternateTitles": "Teitlau eraill",
    "form.subjects": "Tagiau",
    "form.keywords": "Allweddeiriau",
    "form.sameAs": "URLau yr un â",
    "form.languages": "Iaith",
    "form.commaSeparated": "(wedi'u gwahanu gan goma)",
    "form.commaSeparatedIso": "(un tag iaith, megis en neu cy)",
    "form.identifiers": "Dynodyddion",
    "form.valuePlaceholder": "gwerth",
    "form.remove": "Tynnu",
    "form.addIdentifier": "+ Ychwanegu dynodydd",
    "form.empty": "—",
    "form.save": "Cadw",
    "form.saving": "Yn cadw…",
    "form.titleRequired": "Mae angen enw.",
    "form.saveFailed": "Methodd y cadw",
    "form.sessionEnded":
      "Mae eich sesiwn wedi dod i ben. Mae'r hyn a deipioch yma o hyd: mewngofnodwch eto mewn tab newydd, yna cadwch.",
    "form.signInNewTab": "Mewngofnodi eto (yn agor tab newydd)",
    "form.leaveUnsaved":
      "Mae gennych newidiadau heb eu cadw. Gadael y dudalen hon beth bynnag?",
    // PPM catalogue views (added 2026-07-18)
    "ppm.nav.dashboard": "Dangosfwrdd",
    "ppm.nav.proposals": "Cynigion",
    "ppm.nav.ideas": "Syniadau",
    "ppm.nav.scenarios": "Senarios",
    "ppm.nav.objectives": "Amcanion",
    "ppm.nav.capacity": "Capasiti",
    "ppm.nav.reports": "Adroddiadau",
    "ppm.common.loadFailed": "methodd y llwytho",
    "ppm.common.actionFailed": "methodd y weithred",
    "ppm.common.loading": "Wrthi'n llwytho…",
    "ppm.common.asOf": "fel ar",
    "ppm.common.governance": "Llywodraethu",
    "ppm.common.schedule": "Amserlen",
    "ppm.dashboard.title": "Dangosfwrdd portffolio",
    "ppm.dashboard.workItems": "eitemau gwaith",
    "ppm.dashboard.openProposals": "cynigion agored",
    "ppm.dashboard.materializedRisks": "risgiau a wireddwyd",
    "ppm.dashboard.exposure": "cyfanswm risg agored",
    "ppm.dashboard.violations": "toriadau amserlen",
    "ppm.dashboard.overAllocated": "pobl a orddyrannwyd",
    "ppm.dashboard.collection": "Casgliad",
    "ppm.dashboard.total": "Cyfanswm",
    "ppm.dashboard.red": "Coch",
    "ppm.dashboard.amber": "Ambr",
    "ppm.dashboard.green": "Gwyrdd",
    "ppm.dashboard.stages": "Camau",
    "ppm.proposals.title": "Derbyn gwaith",
    "ppm.proposals.formTitle": "Teitl y cynnig",
    "ppm.proposals.formSummary": "Crynodeb",
    "ppm.proposals.requested": "Gofynnwyd (prif unedau)",
    "ppm.proposals.open": "Agor cynnig",
    "ppm.proposals.filter": "Hidlo:",
    "ppm.proposals.allOpen": "pob un agored",
    "ppm.proposals.duplicates": "dyblygiadau?",
    "ppm.proposals.noDuplicates": "Ni chanfuwyd galw dyblyg.",
    "ppm.proposals.workItem": "eitem waith",
    "ppm.ideas.title": "Syniadau",
    "ppm.ideas.formTitle": "Teitl y syniad",
    "ppm.ideas.formPitch": "Cynnig byr",
    "ppm.ideas.capture": "Cofnodi",
    "ppm.ideas.convertTarget": "Targed trosi:",
    "ppm.ideas.toProposal": "I gynnig",
    "ppm.ideas.dismiss": "Diystyru",
    "ppm.ideas.empty": "Dim syniadau agored — cofnodwch un uchod.",
    "ppm.scenarios.title": "Cynllunio senarios",
    "ppm.scenarios.name": "Enw'r senario",
    "ppm.scenarios.cap": "Cap cyllideb (prif)",
    "ppm.scenarios.create": "Creu",
    "ppm.scenarios.evaluate": "Gwerthuso",
    "ppm.scenarios.commit": "Ymrwymo",
    "ppm.scenarios.feasible": "dichonadwy",
    "ppm.scenarios.exposure": "risg",
    "ppm.scenarios.alignment": "aliniad",
    "ppm.objectives.title": "Amcanion (OKRs)",
    "ppm.objectives.formTitle": "Teitl yr amcan",
    "ppm.objectives.register": "Cofrestru",
    "ppm.objectives.alignment": "Aliniad",
    "ppm.objectives.totalWeight": "cyfanswm pwysau",
    "ppm.objectives.mapHint":
      "Mapiwch eitemau at amcanion o banel llywodraethu pob eitem.",
    "ppm.capacity.title": "Capasiti adnoddau",
    "ppm.capacity.person": "Person",
    "ppm.capacity.allocated": "Dyrannwyd",
    "ppm.capacity.load": "Llwyth",
    "ppm.capacity.apply": "Cymhwyso",
    "ppm.capacity.empty":
      "Dim dyraniadau eto — ychwanegwch nhw ar banel llywodraethu eitem.",
    "ppm.reports.title": "Adroddiadau",
    "ppm.reports.name": "Enw'r adroddiad",
    "ppm.reports.save": "Cadw",
    "ppm.reports.run": "Rhedeg",
    "ppm.reports.rows": "rhesi",
    "ppm.gov.title": "Llywodraethu",
    "ppm.gov.backToItem": "← yn ôl i'r eitem waith",
    "ppm.gov.gates": "Taith y gatiau",
    "ppm.gov.recordDecision": "Cofnodi penderfyniad",
    "ppm.gov.journeyComplete": "Taith y gatiau wedi'i chwblhau.",
    "ppm.gov.risks": "Risgiau",
    "ppm.gov.raise": "Codi",
    "ppm.gov.escalate": "uwchgyfeirio",
    "ppm.gov.budget": "Cyllideb",
    "ppm.gov.addLine": "Ychwanegu llinell",
    "ppm.gov.benefits": "Buddion",
    "ppm.gov.declare": "Datgan",
    "ppm.gov.realize": "gwireddu",
    "ppm.gov.objectives": "Amcanion",
    "ppm.gov.map": "Mapio",
    "ppm.gov.noMappings": "Dim mapiau amcan eto.",
    "ppm.gov.milestones": "Cerrig milltir",
    "ppm.gov.add": "Ychwanegu",
    "ppm.gov.complete": "cwblhau",
    "ppm.gov.overdue": "hwyr",
    "ppm.gov.done": "gwnaed",
    "ppm.gov.allocations": "Dyraniadau",
    "ppm.gov.allocate": "Dyrannu",
    "ppm.schedule.title": "Amserlen portffolio",
    "ppm.schedule.dependencies": "Dibyniaethau",
    "ppm.schedule.undated": "heb ddyddiad",
    "ppm.schedule.critical": "critigol",
    "ppm.schedule.portfoliosOnly":
      "Lluniwyd amserlenni fesul ymbarél portffolio.",
    "auth.signin": "Mewngofnodi",
    "auth.signout": "Allgofnodi",
    "share.email": "E-bostio'r ddolen",
    "share.linkedin": "Rhannu ar LinkedIn",
    "share.reddit": "Rhannu ar Reddit",
    "share.bluesky": "Rhannu ar Bluesky",
    "share.mastodon": "Rhannu ar Mastodon",
    "splash.hero.secondary": "Gweld beth sydd y tu mewn",
    "splash.benefits.title": "Pam mae timau'n ei ddewis",
    "splash.features.title": "Beth allwch chi ei wneud",
    "splash.trust.title": "Wedi'i adeiladu ar gyfer ymddiriedaeth",
    "splash.trust.1.title": "Mewngofnodi heb gyfrinair",
    "splash.trust.1.body":
      "Dolen hud a anfonir i'ch e-bost: dim cyfrinair i'w ollwng na'i ailddefnyddio.",
    "splash.trust.2.title": "Caniatâd yn seiliedig ar briodoleddau",
    "splash.trust.2.body":
      "Mae rheolau manwl yn penderfynu pwy sy'n cael darllen, ysgrifennu, uno neu ddileu.",
    "splash.trust.3.title": "Llwybr archwilio sy'n dangos ymyrryd",
    "splash.trust.3.body":
      "Mae hanes atodi-yn-unig yn cofnodi pob newid a phwy a'i gwnaeth.",
    "splash.trust.4.title": "Rheolaethau preifatrwydd",
    "splash.trust.4.body":
      "Mae manylion sensitif wedi'u cuddio oni bai bod hawl gennych i'w gweld.",
    "splash.trust.5.title": "Safonau agored",
    "splash.trust.5.body":
      "REST gydag OpenAPI, a HL7 FHIR lle mae systemau iechyd ei angen.",
    "splash.trust.6.title": "Yn siarad eich iaith",
    "splash.trust.6.body":
      "Arabeg, Tsieinëeg, Almaeneg, Saesneg, Ffrangeg, Hindi, Sbaeneg a Chymraeg.",
    "splash.cta.title": "Barod i ddechrau?",
    "splash.cta.body":
      "Mewngofnodwch gyda dolen hud a anfonir i'ch e-bost. Dim angen cyfrinair.",
    "splash.hero.title": "Pob cynllun, un olwg gysylltiedig",
    "splash.hero.subtitle":
      "Rheolwch bortffolios, prosiectau a chynhyrchion mewn un goeden gynlluniau ailadroddol, o'r syniad cyntaf hyd at gyflawni, gyda llywodraethu, amserlenni a llwybr archwilio wedi'u cynnwys.",
    "splash.benefits.1.title": "Un goeden gynlluniau",
    "splash.benefits.1.body":
      "Gall pob cynllun gynnwys unrhyw un arall, o bortffolio cyfan i un dasg.",
    "splash.benefits.2.title": "Iechyd ar un olwg",
    "splash.benefits.2.body":
      "Mae dangosfyrddau'n crynhoi cyfnod, risg a chyllideb ar draws pob cynllun.",
    "splash.benefits.3.title": "Llai o gynlluniau dyblyg",
    "splash.benefits.3.body":
      "Mae paru'n nodi cynllun dyblyg tebygol wrth ei greu, ac mae uno'n cadw un.",
    "splash.benefits.4.title": "Penderfyniadau â thystiolaeth",
    "splash.benefits.4.body":
      "Mae golygon gweithredol, cyllid a thechnoleg yn dangos beth sydd angen sylw nawr.",
    "splash.benefits.5.title": "Gwaith sy'n llifo",
    "splash.benefits.5.body":
      "Mae byrddau Kanban a siartiau llosgi'n dangos cynnydd go iawn, nid statws gobeithiol.",
    "splash.benefits.6.title": "O syniad i gyflawni",
    "splash.benefits.6.body":
      "Mae syniadau'n troi'n gynigion, yna'n gynlluniau, drwy lif y gall pawb ei weld.",
    "splash.features.1.title": "Cynlluniau ailadroddol",
    "splash.features.1.body":
      "Label math dewisol a dolen at y rhiant, gyda chrynoadau drwy bob lefel.",
    "splash.features.2.title": "Byrddau tasgau",
    "splash.features.2.body":
      "Bwrdd Kanban, sbrintiau a siart llosgi gonest ar gyfer pob cynllun.",
    "splash.features.3.title": "Llywodraethu",
    "splash.features.3.body":
      "Pyrth cyfnod, risgiau, llinellau cyllideb, buddion a cherrig milltir mewn un panel.",
    "splash.features.4.title": "Amserlen a Gantt",
    "splash.features.4.body":
      "Cynlluniau plant wedi'u dyddio, dibyniaethau a'r llwybr critigol ar siart Gantt.",
    "splash.features.5.title": "Derbyn a senarios",
    "splash.features.5.body":
      "Casglwch syniadau, pleidleisiwch ar gynigion a chymharwch bortffolios beth-os.",
    "splash.features.6.title": "Amcanion a chapasiti",
    "splash.features.6.body":
      "Cysylltwch gynlluniau ag OKRau a gweld llwyth pob unigolyn, gyda gorddyrannu wedi'i nodi.",
    "nav.tour": "Taith",
    "splash.hero.tour": "Cymerwch y daith",
    "tour.head": "Cymerwch y daith",
    "tour.toc": "Ar y dudalen hon",
    "tour.open": "Agor y sgrin hon",
    "tour.top": "Yn ôl i'r brig",
    "tour.start.title": "Cyn i chi ddechrau",
    "tour.start.summary":
      "Mae angen cyfrif arnoch i weithio gyda data go iawn. Mae mewngofnodi'n cymryd llai na munud ac nid oes angen cyfrinair.",
    "tour.start.step.1":
      "Dewiswch Mewngofnodi ar y brig ar y dde a rhowch eich cyfeiriad e-bost.",
    "tour.start.step.2":
      "Agorwch y ddolen hud a anfonwn atoch. Mae'n gweithio unwaith ac yn dod i ben yn gyflym.",
    "tour.start.step.3":
      "Byddwch yn dychwelyd i'r ap wedi mewngofnodi, heb ddim i'w gofio na'i ailosod.",
    "tour.start.step.4":
      "Defnyddiwch y botymau wrth ymyl Mewngofnodi i newid y thema, yr iaith a maint y testun, neu i rannu'r dudalen.",
    "tour.intro":
      "Taith dywys drwy'r gofrestr cynlluniau: sut i greu cynllun, rhedeg ei fwrdd cyflawni, darllen ei lif, mynd â syniad yr holl ffordd at gynllun, a'i lywio drwy lywodraethu.",
    "tour.s1.title": "Creu cynllun",
    "tour.s1.summary":
      "Cofrestrwch gynllun gydag enw, label math dewisol a rhiant, fel ei fod yn eistedd yn yr un goeden gynlluniau.",
    "tour.s1.step.1":
      "Agorwch Cynlluniau a dewiswch Newydd (neu ewch yn syth i'r ffurflen cynllun newydd).",
    "tour.s1.step.2":
      "Llenwch yr Enw, sy'n orfodol, yna dewiswch Math, Statws a Blaenoriaeth yn ddewisol, ac ychwanegwch God, sefydliad perchennog, tagiau a geiriau allweddol.",
    "tour.s1.step.3":
      "Gosodwch y Portffolio rhiant (pid) i osod y cynllun y tu mewn i gynllun arall, ac ychwanegwch unrhyw ddynodwyr sydd gennych eisoes.",
    "tour.s1.step.4":
      "Dewiswch Creu. Caiff y cynllun ei gadw a byddwch yn glanio ar ei dudalen manylion.",
    "tour.s2.title": "Dod o hyd i gynllun a delio â dyblygiadau",
    "tour.s2.summary":
      "Hidlwch y rhestr cynlluniau, agorwch gofnod, a gwiriwch a yw'n ailadrodd cynllun arall cyn ei uno.",
    "tour.s2.step.1":
      "Yn Cynlluniau, defnyddiwch hidlydd y grid i gyfyngu yn ôl Enw, yna agorwch gynllun i weld ei Fath, Statws, Cod, sefydliad perchennog, tagiau a dynodwyr.",
    "tour.s2.step.2":
      "Ar y dudalen manylion dewiswch Gwirio dyblygiadau. Mae cyfatebiadau tebygol yn ymddangos dan Dyblygiadau posibl gyda'u sgorau.",
    "tour.s2.step.3":
      "Agorwch y cynllun sy'n cyfateb i gymharu'r ddau, yna defnyddiwch Golygu i gywiro'r naill gofnod neu'r llall.",
    "tour.s2.step.4":
      "Yn Uno, rhowch Id y cynllun sy'n goroesi ac Id y cynllun dyblyg, dewiswch Llwytho rhagolwg, yna Uno. Caiff y dyblyg ei ddileu'n feddal a'i restru dan Unoiadau diweddar.",
    "tour.s3.title": "Rhedeg y bwrdd cyflawni",
    "tour.s3.summary":
      "Mae gan bob cynllun fwrdd Kanban, gyda sbrintiau a siart llosgi, i olrhain ei dasgau.",
    "tour.s3.step.1": "Agorwch gynllun a dewiswch Bwrdd.",
    "tour.s3.step.2":
      "Rhowch deitl tasg newydd, pwyntiau stori dewisol a sbrint, yna dewiswch Add task.",
    "tour.s3.step.3":
      "Llusgwch gerdyn rhwng Todo, In progress, In review, Done a Blocked. Caiff pob llusgiad ei gadw fel newid statws.",
    "tour.s3.step.4":
      "Dan Sprints, rhowch enw sbrint gyda dyddiad dechrau a gorffen a dewiswch Add sprint. Dewiswch ef i weld y siart llosgi, a defnyddiwch yr adrannau standup, nodiadau ôl-drafodaeth a chyflymder.",
    "tour.s4.title": "Darllen llif cynllun",
    "tour.s4.summary":
      "Mae dadansoddi ar sail amser yn dangos i ble mae amser calendr cynllun yn mynd, nid dim ond pa mor brysur yw pobl.",
    "tour.s4.step.1": "Agorwch gynllun a dewiswch Flow.",
    "tour.s4.step.2":
      "Darllenwch y teils pennawd yn gyntaf: Service level expectation, Flow efficiency, First pass yield a Work in progress.",
    "tour.s4.step.3":
      "Gwiriwch Aging work in progress am eitemau sydd wedi aros yn hirach na'r disgwyl, yna edrychwch ar Blocked a Rework.",
    "tour.s4.step.4":
      "Defnyddiwch y ffenestr Cumulative flow, y safle Constraints a'r Distributions i weld beth sy'n arafu cyflawni. Nid oes dim yma'n graddio unigolion.",
    "tour.s5.title": "O syniad i gynllun",
    "tour.s5.summary":
      "Cofnodwch syniad, gadewch i bobl bleidleisio, yna ewch ag ef drwy gynnig i fod yn gynllun go iawn.",
    "tour.s5.step.1":
      "Agorwch Syniadau a defnyddiwch Cofnodi gyda theitl syniad a chyflwyniad. Mae pobl yn pleidleisio gyda'r saeth i fyny, ac mae'r syniadau â'r mwyaf o bleidleisiau yn dod gyntaf.",
    "tour.s5.step.2":
      "Dewiswch darged trosi a dewiswch I gynnig. Gellir gwrthod syniad na fydd neb yn gweithredu arno.",
    "tour.s5.step.3":
      "Agorwch Cynigion (derbyn gwaith). Caiff drafft ei gyflwyno, ei adolygu, yna ei gymeradwyo neu ei wrthod. Defnyddiwch duplicates? i wirio am alw sy'n ailadrodd.",
    "tour.s5.step.4":
      "Dewiswch promote ar gynnig a gymeradwywyd. Mae'n dod yn gynllun, ac mae dolen yr eitem waith yn mynd â chi ato.",
    "tour.s6.title": "Llywio cynllun drwy lywodraethu",
    "tour.s6.summary":
      "Mae un panel yn dal gatiau, risgiau, cyllideb, buddion, cerrig milltir a dyraniadau cynllun.",
    "tour.s6.step.1": "Agorwch gynllun a dewiswch Llywodraethu.",
    "tour.s6.step.2":
      "Dan Taith y gatiau, dewiswch benderfyniad (approved, approved_with_conditions, hold neu rejected) a Cofnodi penderfyniad i symud i'r glwyd nesaf.",
    "tour.s6.step.3":
      "Codwch risg newydd a'i huwchgyfeirio os bydd yn tyfu. Ychwanegwch linellau cyllideb gyda chategori a swm arfaethedig, datganwch fuddion, yna eu gwireddu wrth iddynt gyrraedd.",
    "tour.s6.step.4":
      "Ychwanegwch gerrig milltir, marciwch nhw'n gyflawn, a defnyddiwch Allocate i roi capasiti i bobl. Mae'r ddolen Amserlen yn tynnu'r dyddiadau a'r dibyniaethau.",
    "signin.sso": "Mewngofnodi gydag SSO",
    "signin.oidc": "Mewngofnodi gyda {provider}",
    "signin.oidcError":
      "Ni chwblhawyd y mewngofnodi. Rhowch gynnig arall arni.",
    "signin.oidcDenied":
      "Cafodd y mewngofnodi ei ganslo, neu nid yw eich sefydliad yn ei ganiatáu.",
    "signin.oidcUnavailable":
      "Nid yw'r gwasanaeth mewngofnodi ar gael. Rhowch gynnig arall arni yn nes ymlaen.",
  },
  "de-001": {
    // Merge page (/plans/merge)
    "nav.merge": "Zusammenführen",
    "merge.title": "Pläne zusammenführen",
    "merge.mainId": "ID des verbleibenden Plans",
    "merge.mainIdHint": "Der Plan, der erhalten bleibt.",
    "merge.dupId": "ID des doppelten Plans",
    "merge.dupIdHint": "Der Plan, der übernommen und logisch gelöscht wird.",
    "merge.reason": "Grund",
    "merge.reasonHint":
      "Optional; wird im Zusammenführungsverlauf festgehalten.",
    "merge.reasonPlaceholder": "Bestätigtes Duplikat",
    "merge.loadPreview": "Vorschau laden",
    "merge.merging": "Wird zusammengeführt…",
    "merge.merge": "Zusammenführen",
    "merge.bothIdsRequired": "Beide Plan-IDs sind erforderlich.",
    "merge.mustDiffer":
      "Verbleibender Plan und Duplikat müssen unterschiedlich sein.",
    "merge.preview": "Vorschau",
    "merge.main": "Verbleibender Plan",
    "merge.duplicate": "Doppelter Plan",
    "merge.completed": "Zusammenführung abgeschlossen",
    "merge.viewMain": "Verbleibenden Plan ansehen",
    "merge.recent": "Letzte Zusammenführungen",
    "merge.recentEmpty": "Noch keine Zusammenführungen erfasst.",
    "merge.mergedAt": "Zusammengeführt am",
    "merge.actor": "Akteur",
    "merge.tooLong":
      "Die beiden Pläne enthalten zusammen mehr, als ein Plan enthalten darf, zum Beispiel zu viele Schlagwörter oder alternative Namen. Kürzen Sie einen der Pläne und führen Sie sie dann erneut zusammen.",
    "merge.linked":
      "Die Pläne wurden nicht zusammengeführt: Andere Pläne sind mit dem doppelten Plan oder seinen Aufgaben verknüpft. Entfernen Sie zuerst diese Verknüpfungen und führen Sie die Pläne dann erneut zusammen.",
    "merge.confirm":
      "{dup} in {main} zusammenführen? Das Duplikat wird logisch gelöscht.",
    "ppm.nav.engineering": "Engineering",
    "ppm.nav.calendar": "Kalender",
    "ppm.common.board": "Board",
    "ppm.nav.board": "Vorstand",
    "ppm.nav.auditor": "Prüfer",
    "ppm.nav.compliance": "Compliance",
    "ppm.nav.risk": "Risiko",
    "ppm.nav.security": "Sicherheit",
    "ppm.nav.regulator": "Regulierer",
    "ppm.nav.executive": "Führung",
    "ppm.nav.financials": "Finanzen",
    "ppm.nav.technology": "Technologie",
    "ppm.nav.gantt": "Gantt",
    "brand.name": "Main X · Pläne",
    "nav.toggle": "Navigation umschalten",
    "nav.cases": "Pläne",
    "nav.newCase": "Neuer Plan",
    "chrome.language": "Sprache",
    "nav.share": "Teilen",
    "nav.text_size": "Textgröße",
    "share.copy_link": "Link kopieren",
    "share.copied": "Link kopiert",
    "share.copy_failed":
      "Kopieren fehlgeschlagen — bitte aus der Adressleiste kopieren",
    "chrome.theme": "Thema",
    "chrome.theme_system": "Diesem Gerät folgen",
    "session.title": "Sitzung",
    "session.tokenAttached": "Token angehängt.",
    "session.clearToken": "Token löschen",
    "session.noToken": "Kein Token.",
    "session.signIn": "Anmelden",
    "session.pasteToken": "Token einfügen",
    "session.accessToken": "Zugriffstoken",
    "session.pastePlaceholder": "Zugriffstoken einfügen",
    "session.useToken": "Token verwenden",
    "session.hint": "Vom authentication-service (Magic-Link-Anmeldung).",
    "list.title": "Pläne",
    "list.new": "Neu",
    "list.loading": "Wird geladen…",
    "list.empty": "Noch keine Pläne.",
    "list.createOne": "Einen erstellen",
    "list.loadFailed": "Pläne konnten nicht geladen werden",
    "detail.loading": "Wird geladen…",
    "detail.notFound": "Nicht gefunden",
    "detail.caseType": "Art:",
    "detail.status": "Status:",
    "detail.priority": "Priorität:",
    "detail.agency": "Eigentümerorganisation:",
    "detail.caseNumber": "Code:",
    "detail.opened": "Übergeordneter Plan:",
    "detail.subjects": "Schlagwörter:",
    "detail.identifiers": "Bezeichner:",
    "detail.keywords": "Schlüsselwörter:",
    "detail.id": "ID:",
    "detail.edit": "Bearbeiten",
    "detail.checkDuplicates": "Duplikate prüfen",
    "detail.checking": "Wird geprüft…",
    "detail.checkFailed": "Prüfung fehlgeschlagen",
    "detail.delete": "Löschen",
    "detail.potentialDuplicates": "Mögliche Duplikate",
    "detail.noneAboveThreshold": "Keine über dem Abgleichschwellenwert.",
    "new.title": "Neuer Plan",
    "new.create": "Erstellen",
    "edit.title": "Plan bearbeiten",
    "edit.loading": "Wird geladen…",
    "edit.notFound": "Nicht gefunden",
    "edit.saveChanges": "Änderungen speichern",
    "form.title": "Name",
    "form.caseType": "Art",
    "form.status": "Status",
    "form.priority": "Priorität",
    "form.caseNumber": "Code",
    "form.openedDate": "Übergeordneter Plan (pid)",
    "form.agencyId": "ID der Eigentümerorganisation",
    "form.agencyName": "Name der Eigentümerorganisation",
    "form.alternateTitles": "Alternative Titel",
    "form.subjects": "Schlagwörter",
    "form.keywords": "Schlüsselwörter",
    "form.sameAs": "Identisch-mit-URLs",
    "form.languages": "Sprache",
    "form.commaSeparated": "(durch Komma getrennt)",
    "form.commaSeparatedIso": "(ein Sprachkürzel, etwa en oder de)",
    "form.identifiers": "Bezeichner",
    "form.valuePlaceholder": "Wert",
    "form.remove": "Entfernen",
    "form.addIdentifier": "+ Bezeichner hinzufügen",
    "form.empty": "—",
    "form.save": "Speichern",
    "form.saving": "Wird gespeichert…",
    "form.titleRequired": "Name ist erforderlich.",
    "form.saveFailed": "Speichern fehlgeschlagen",
    "form.sessionEnded":
      "Ihre Sitzung ist abgelaufen. Ihre Eingaben sind noch da: Melden Sie sich in einem neuen Tab erneut an und speichern Sie dann.",
    "form.signInNewTab": "Erneut anmelden (öffnet einen neuen Tab)",
    "form.leaveUnsaved":
      "Sie haben ungespeicherte Änderungen. Diese Seite trotzdem verlassen?",
    // PPM catalogue views (added 2026-07-18)
    "ppm.nav.dashboard": "Dashboard",
    "ppm.nav.proposals": "Vorschläge",
    "ppm.nav.ideas": "Ideen",
    "ppm.nav.scenarios": "Szenarien",
    "ppm.nav.objectives": "Ziele",
    "ppm.nav.capacity": "Kapazität",
    "ppm.nav.reports": "Berichte",
    "ppm.common.loadFailed": "Laden fehlgeschlagen",
    "ppm.common.actionFailed": "Aktion fehlgeschlagen",
    "ppm.common.loading": "Wird geladen…",
    "ppm.common.asOf": "Stand",
    "ppm.common.governance": "Governance",
    "ppm.common.schedule": "Zeitplan",
    "ppm.dashboard.title": "Portfolio-Dashboard",
    "ppm.dashboard.workItems": "Arbeitselemente",
    "ppm.dashboard.openProposals": "offene Vorschläge",
    "ppm.dashboard.materializedRisks": "eingetretene Risiken",
    "ppm.dashboard.exposure": "offene Risikoexposition",
    "ppm.dashboard.violations": "Zeitplanverstöße",
    "ppm.dashboard.overAllocated": "überlastete Personen",
    "ppm.dashboard.collection": "Sammlung",
    "ppm.dashboard.total": "Gesamt",
    "ppm.dashboard.red": "Rot",
    "ppm.dashboard.amber": "Gelb",
    "ppm.dashboard.green": "Grün",
    "ppm.dashboard.stages": "Phasen",
    "ppm.proposals.title": "Arbeitsaufnahme",
    "ppm.proposals.formTitle": "Titel des Vorschlags",
    "ppm.proposals.formSummary": "Zusammenfassung",
    "ppm.proposals.requested": "Beantragt (Haupteinheiten)",
    "ppm.proposals.open": "Vorschlag eröffnen",
    "ppm.proposals.filter": "Filter:",
    "ppm.proposals.allOpen": "alle offenen",
    "ppm.proposals.duplicates": "Duplikate?",
    "ppm.proposals.noDuplicates": "Keine doppelte Nachfrage gefunden.",
    "ppm.proposals.workItem": "Arbeitselement",
    "ppm.ideas.title": "Ideen",
    "ppm.ideas.formTitle": "Titel der Idee",
    "ppm.ideas.formPitch": "Kurzbeschreibung",
    "ppm.ideas.capture": "Erfassen",
    "ppm.ideas.convertTarget": "Umwandlungsziel:",
    "ppm.ideas.toProposal": "Zum Vorschlag",
    "ppm.ideas.dismiss": "Verwerfen",
    "ppm.ideas.empty": "Keine offenen Ideen — oben eine erfassen.",
    "ppm.scenarios.title": "Szenarioplanung",
    "ppm.scenarios.name": "Name des Szenarios",
    "ppm.scenarios.cap": "Budgetobergrenze (Haupt)",
    "ppm.scenarios.create": "Erstellen",
    "ppm.scenarios.evaluate": "Bewerten",
    "ppm.scenarios.commit": "Festschreiben",
    "ppm.scenarios.feasible": "machbar",
    "ppm.scenarios.exposure": "Exposition",
    "ppm.scenarios.alignment": "Ausrichtung",
    "ppm.objectives.title": "Ziele (OKRs)",
    "ppm.objectives.formTitle": "Titel des Ziels",
    "ppm.objectives.register": "Registrieren",
    "ppm.objectives.alignment": "Ausrichtung",
    "ppm.objectives.totalWeight": "Gesamtgewicht",
    "ppm.objectives.mapHint":
      "Elemente über das Governance-Panel des jeweiligen Elements mit Zielen verknüpfen.",
    "ppm.capacity.title": "Ressourcenkapazität",
    "ppm.capacity.person": "Person",
    "ppm.capacity.allocated": "Zugewiesen",
    "ppm.capacity.load": "Auslastung",
    "ppm.capacity.apply": "Anwenden",
    "ppm.capacity.empty":
      "Noch keine Zuweisungen — über das Governance-Panel eines Elements hinzufügen.",
    "ppm.reports.title": "Berichte",
    "ppm.reports.name": "Berichtsname",
    "ppm.reports.save": "Speichern",
    "ppm.reports.run": "Ausführen",
    "ppm.reports.rows": "Zeilen",
    "ppm.gov.title": "Governance",
    "ppm.gov.backToItem": "← zurück zum Arbeitselement",
    "ppm.gov.gates": "Gate-Verlauf",
    "ppm.gov.recordDecision": "Entscheidung erfassen",
    "ppm.gov.journeyComplete": "Gate-Verlauf abgeschlossen.",
    "ppm.gov.risks": "Risiken",
    "ppm.gov.raise": "Melden",
    "ppm.gov.escalate": "eskalieren",
    "ppm.gov.budget": "Budget",
    "ppm.gov.addLine": "Position hinzufügen",
    "ppm.gov.benefits": "Nutzen",
    "ppm.gov.declare": "Deklarieren",
    "ppm.gov.realize": "realisieren",
    "ppm.gov.objectives": "Ziele",
    "ppm.gov.map": "Verknüpfen",
    "ppm.gov.noMappings": "Noch keine Zielverknüpfungen.",
    "ppm.gov.milestones": "Meilensteine",
    "ppm.gov.add": "Hinzufügen",
    "ppm.gov.complete": "abschließen",
    "ppm.gov.overdue": "überfällig",
    "ppm.gov.done": "erledigt",
    "ppm.gov.allocations": "Zuweisungen",
    "ppm.gov.allocate": "Zuweisen",
    "ppm.schedule.title": "Portfolio-Zeitplan",
    "ppm.schedule.dependencies": "Abhängigkeiten",
    "ppm.schedule.undated": "ohne Datum",
    "ppm.schedule.critical": "kritisch",
    "ppm.schedule.portfoliosOnly":
      "Zeitpläne werden je Portfolio-Dach gezeichnet.",
    "auth.signin": "Anmelden",
    "auth.signout": "Abmelden",
    "share.email": "Link per E-Mail senden",
    "share.linkedin": "Auf LinkedIn teilen",
    "share.reddit": "Auf Reddit teilen",
    "share.bluesky": "Auf Bluesky teilen",
    "share.mastodon": "Auf Mastodon teilen",
    "splash.hero.secondary": "Was Sie erwartet",
    "splash.benefits.title": "Warum Teams sich dafür entscheiden",
    "splash.features.title": "Was Sie tun können",
    "splash.trust.title": "Für Vertrauen gebaut",
    "splash.trust.1.title": "Anmeldung ohne Passwort",
    "splash.trust.1.body":
      "Ein Magic-Link per E-Mail: kein Passwort, das verloren gehen oder mehrfach verwendet werden könnte.",
    "splash.trust.2.title": "Attributbasierte Berechtigungen",
    "splash.trust.2.body":
      "Fein abgestufte Regeln legen fest, wer lesen, schreiben, zusammenführen oder löschen darf.",
    "splash.trust.3.title": "Manipulationssicheres Audit-Protokoll",
    "splash.trust.3.body":
      "Ein nur ergänzbarer Verlauf hält jede Änderung fest und wer sie vorgenommen hat.",
    "splash.trust.4.title": "Datenschutzkontrollen",
    "splash.trust.4.body":
      "Sensible Angaben sind maskiert, sofern Sie sie nicht einsehen dürfen.",
    "splash.trust.5.title": "Offene Standards",
    "splash.trust.5.body":
      "REST mit OpenAPI und HL7 FHIR, wo Gesundheitssysteme es benötigen.",
    "splash.trust.6.title": "Spricht Ihre Sprache",
    "splash.trust.6.body":
      "Arabisch, Chinesisch, Deutsch, Englisch, Französisch, Hindi, Spanisch und Walisisch.",
    "splash.cta.title": "Bereit für den Einstieg?",
    "splash.cta.body":
      "Melden Sie sich mit einem Magic-Link an, der an Ihre E-Mail-Adresse gesendet wird. Kein Passwort nötig.",
    "splash.benefits.1.title": "Ein Planbaum",
    "nav.tour": "Rundgang",
    "splash.hero.tour": "Rundgang starten",
    "tour.head": "Machen Sie den Rundgang",
    "tour.toc": "Auf dieser Seite",
    "tour.open": "Diese Ansicht öffnen",
    "tour.top": "Nach oben",
    "tour.start.title": "Bevor Sie beginnen",
    "tour.start.summary":
      "Für die Arbeit mit echten Daten benötigen Sie ein Konto. Die Anmeldung dauert weniger als eine Minute und kommt ohne Passwort aus.",
    "tour.start.step.1":
      "Wählen Sie oben rechts Anmelden und geben Sie Ihre E-Mail-Adresse ein.",
    "tour.start.step.2":
      "Öffnen Sie den Magic-Link, den wir Ihnen per E-Mail senden. Er funktioniert nur einmal und läuft schnell ab.",
    "tour.start.step.3":
      "Sie kehren angemeldet in die Anwendung zurück, ohne etwas merken oder zurücksetzen zu müssen.",
    "tour.start.step.4":
      "Mit den Schaltflächen neben Anmelden ändern Sie Thema, Sprache und Textgröße oder teilen die Seite.",
    "signin.sso": "Mit SSO anmelden",
    "signin.oidc": "Mit {provider} anmelden",
    "signin.oidcError":
      "Die Anmeldung wurde nicht abgeschlossen. Bitte versuchen Sie es erneut.",
    "signin.oidcDenied":
      "Die Anmeldung wurde abgebrochen oder von Ihrer Organisation nicht erlaubt.",
    "signin.oidcUnavailable":
      "Der Anmeldedienst ist nicht erreichbar. Bitte versuchen Sie es später erneut.",
    "splash.hero.title": "Jeder Plan, eine verbundene Sicht",
    "splash.hero.subtitle":
      "Verwalten Sie Portfolios, Projekte und Produkte in einem rekursiven Planbaum, von der ersten Idee bis zur Lieferung, mit integrierter Steuerung, Terminplänen und Audit-Protokoll.",
    "splash.benefits.1.body":
      "Jeder Plan kann jeden anderen enthalten, vom ganzen Portfolio bis zur einzelnen Aufgabe.",
    "splash.benefits.2.title": "Gesundheit auf einen Blick",
    "splash.benefits.2.body":
      "Dashboards fassen Phase, Risiko und Budgetstatus über alle Pläne zusammen.",
    "splash.benefits.3.title": "Weniger doppelte Pläne",
    "splash.benefits.3.body":
      "Der Abgleich meldet einen wahrscheinlich doppelten Plan beim Anlegen, und das Zusammenführen behält einen.",
    "splash.benefits.4.title": "Entscheidungen mit Belegen",
    "splash.benefits.4.body":
      "Ansichten für Geschäftsführung, Finanzen und Technik zeigen, was jetzt Aufmerksamkeit braucht.",
    "splash.benefits.5.title": "Arbeit, die fließt",
    "splash.benefits.5.body":
      "Kanban-Boards und Burndown-Diagramme zeigen echten Fortschritt statt Wunschstatus.",
    "splash.benefits.6.title": "Von der Idee zur Lieferung",
    "splash.benefits.6.body":
      "Ideen werden zu Vorschlägen und dann zu Plänen, in einer Pipeline, die alle sehen können.",
    "splash.features.1.title": "Rekursive Pläne",
    "splash.features.1.body":
      "Eine optionale Art-Bezeichnung und ein Elternverweis, mit Aggregation über jede Ebene.",
    "splash.features.2.title": "Aufgabenboards",
    "splash.features.2.body":
      "Ein Kanban-Board, Sprints und ein ehrliches Burndown für jeden Plan.",
    "splash.features.3.title": "Governance",
    "splash.features.3.body":
      "Gates, Risiken, Budgetpositionen, Nutzen und Meilensteine in einem Bereich.",
    "splash.features.4.title": "Zeitplan und Gantt",
    "splash.features.4.body":
      "Terminierte Teilpläne, Abhängigkeiten und der kritische Pfad in einem Gantt-Diagramm.",
    "splash.features.5.title": "Aufnahme und Szenarien",
    "splash.features.5.body":
      "Erfassen Sie Ideen, stimmen Sie über Vorschläge ab und vergleichen Sie Was-wäre-wenn-Portfolios.",
    "splash.features.6.title": "Ziele und Kapazität",
    "splash.features.6.body":
      "Richten Sie Pläne an OKRs aus und sehen Sie die Auslastung pro Person, mit markierter Überbelegung.",
    "tour.intro":
      "Ein geführter Rundgang durch das Planregister: wie Sie einen Plan anlegen, sein Lieferboard betreiben, seinen Fluss lesen, eine Idee bis zum Plan führen und ihn durch die Governance steuern.",
    "tour.s1.title": "Einen Plan anlegen",
    "tour.s1.summary":
      "Erfassen Sie einen Plan mit Namen, optionaler Art-Bezeichnung und Elternplan, sodass er im einen Planbaum steht.",
    "tour.s1.step.1":
      "Öffnen Sie „Pläne“ und wählen Sie „Neu“ (oder gehen Sie direkt zum Formular für einen neuen Plan).",
    "tour.s1.step.2":
      "Füllen Sie den Namen aus (erforderlich), wählen Sie dann optional Art, Status und Priorität und ergänzen Sie Code, Eigentümerorganisation, Tags und Schlüsselwörter.",
    "tour.s1.step.3":
      "Legen Sie „Übergeordnetes Portfolio (pid)“ fest, um den Plan in einem anderen Plan zu platzieren, und ergänzen Sie vorhandene Kennungen.",
    "tour.s1.step.4":
      "Wählen Sie „Erstellen“. Der Plan wird gespeichert, und Sie gelangen auf seine Detailseite.",
    "tour.s2.title": "Einen Plan finden und mit Duplikaten umgehen",
    "tour.s2.summary":
      "Filtern Sie die Planliste, öffnen Sie einen Datensatz und prüfen Sie, ob er einen anderen Plan wiederholt, bevor Sie ihn zusammenführen.",
    "tour.s2.step.1":
      "Grenzen Sie unter „Pläne“ die Liste mit dem Tabellenfilter nach Namen ein und öffnen Sie dann einen Plan, um Art, Status, Code, Eigentümerorganisation, Tags und Kennungen zu sehen.",
    "tour.s2.step.2":
      "Wählen Sie auf der Detailseite „Duplikate prüfen“. Wahrscheinliche Treffer erscheinen unter „Mögliche Duplikate“ mit ihren Bewertungen.",
    "tour.s2.step.3":
      "Öffnen Sie den passenden Plan, um beide zu vergleichen, und korrigieren Sie mit „Bearbeiten“ einen der Datensätze.",
    "tour.s2.step.4":
      "Geben Sie unter „Zusammenführen“ die „ID des verbleibenden Plans“ und die „ID des doppelten Plans“ ein, wählen Sie „Vorschau laden“ und dann „Zusammenführen“. Das Duplikat wird weich gelöscht und unter „Letzte Zusammenführungen“ aufgelistet.",
    "tour.s3.title": "Das Lieferboard betreiben",
    "tour.s3.summary":
      "Jeder Plan hat ein Kanban-Board mit Sprints und einem Burndown, um seine Aufgaben zu verfolgen.",
    "tour.s3.step.1": "Öffnen Sie einen Plan und wählen Sie „Board“.",
    "tour.s3.step.2":
      "Geben Sie einen Aufgabentitel (Feld „New task title“), optionale Story Points und einen Sprint ein und wählen Sie „Add task“ (diese Seite ist nur auf Englisch).",
    "tour.s3.step.3":
      "Ziehen Sie eine Karte zwischen „Todo“, „In progress“, „In review“, „Done“ und „Blocked“ (offen, in Arbeit, in Prüfung, erledigt, blockiert). Jedes Ziehen wird als Statusänderung gespeichert.",
    "tour.s3.step.4":
      "Geben Sie unter „Sprints“ einen Sprintnamen mit Start- und Enddatum ein und wählen Sie „Add sprint“. Wählen Sie ihn, um das Burndown zu sehen, und nutzen Sie die Bereiche für Standup, Retro-Notizen und Velocity.",
    "tour.s4.title": "Den Fluss eines Plans lesen",
    "tour.s4.summary":
      "Die zeitbasierte Analyse zeigt, wohin die Kalenderzeit eines Plans geht, nicht nur, wie ausgelastet die Menschen sind.",
    "tour.s4.step.1": "Öffnen Sie einen Plan und wählen Sie „Flow“.",
    "tour.s4.step.2":
      "Lesen Sie zuerst die Kennzahlenkacheln: „Service level expectation“, „Flow efficiency“, „First pass yield“ und „Work in progress“ (diese Seite ist nur auf Englisch).",
    "tour.s4.step.3":
      "Prüfen Sie „Aging work in progress“ auf Einträge, die länger als erwartet gewartet haben, und sehen Sie sich dann „Blocked“ und „Rework“ an.",
    "tour.s4.step.4":
      "Nutzen Sie das Fenster „Cumulative flow“, das Ranking „Constraints“ und die „Distributions“, um zu sehen, was die Lieferung bremst. Nichts davon bewertet einzelne Personen.",
    "tour.s5.title": "Von der Idee zum Plan",
    "tour.s5.summary":
      "Erfassen Sie eine Idee, lassen Sie abstimmen und führen Sie sie über einen Vorschlag in einen echten Plan.",
    "tour.s5.step.1":
      "Öffnen Sie „Ideen“ und nutzen Sie „Erfassen“ mit einem Titel der Idee und einer Kurzbeschreibung. Mit dem Pfeil nach oben wird abgestimmt, und die meistbewerteten Ideen stehen zuerst.",
    "tour.s5.step.2":
      "Wählen Sie ein Umwandlungsziel und dann „Zum Vorschlag“. Eine Idee, die niemand verfolgt, lässt sich stattdessen verwerfen.",
    "tour.s5.step.3":
      "Öffnen Sie „Vorschläge“ (Arbeitsaufnahme). Ein Entwurf wird eingereicht, dann geprüft und schließlich genehmigt oder abgelehnt. Mit „Duplikate?“ prüfen Sie auf wiederholte Nachfrage.",
    "tour.s5.step.4":
      "Wählen Sie bei einem genehmigten Vorschlag „promote“. Er wird zu einem Plan, und der Link „Arbeitselement“ führt Sie dorthin.",
    "tour.s6.title": "Einen Plan per Governance steuern",
    "tour.s6.summary":
      "Ein Bereich enthält die Gates, Risiken, das Budget, die Nutzen, Meilensteine und Zuweisungen eines Plans.",
    "tour.s6.step.1": "Öffnen Sie einen Plan und wählen Sie „Governance“.",
    "tour.s6.step.2":
      "Wählen Sie unter „Gate-Verlauf“ eine Entscheidung (genehmigt, mit Auflagen genehmigt, zurückgestellt oder abgelehnt) und „Entscheidung erfassen“, um zum nächsten Gate zu wechseln.",
    "tour.s6.step.3":
      "Melden Sie ein neues Risiko und eskalieren Sie es, wenn es wächst. Fügen Sie unter „Budget“ Positionen mit Kategorie und geplantem Betrag hinzu, deklarieren Sie „Nutzen“ und realisieren Sie ihn, sobald er eintritt.",
    "tour.s6.step.4":
      "Fügen Sie „Meilensteine“ hinzu, schließen Sie sie ab und nutzen Sie „Zuweisen“, um Menschen Kapazität zu geben. Der Link „Zeitplan“ zeichnet Termine und Abhängigkeiten.",
  },
  "de-de": {
    // Merge page (/plans/merge)
    "nav.merge": "Zusammenführen",
    "merge.title": "Pläne zusammenführen",
    "merge.mainId": "ID des verbleibenden Plans",
    "merge.mainIdHint": "Der Plan, der erhalten bleibt.",
    "merge.dupId": "ID des doppelten Plans",
    "merge.dupIdHint": "Der Plan, der übernommen und logisch gelöscht wird.",
    "merge.reason": "Grund",
    "merge.reasonHint":
      "Optional; wird im Zusammenführungsverlauf festgehalten.",
    "merge.reasonPlaceholder": "Bestätigtes Duplikat",
    "merge.loadPreview": "Vorschau laden",
    "merge.merging": "Wird zusammengeführt…",
    "merge.merge": "Zusammenführen",
    "merge.bothIdsRequired": "Beide Plan-IDs sind erforderlich.",
    "merge.mustDiffer":
      "Verbleibender Plan und Duplikat müssen unterschiedlich sein.",
    "merge.preview": "Vorschau",
    "merge.main": "Verbleibender Plan",
    "merge.duplicate": "Doppelter Plan",
    "merge.completed": "Zusammenführung abgeschlossen",
    "merge.viewMain": "Verbleibenden Plan ansehen",
    "merge.recent": "Letzte Zusammenführungen",
    "merge.recentEmpty": "Noch keine Zusammenführungen erfasst.",
    "merge.mergedAt": "Zusammengeführt am",
    "merge.actor": "Akteur",
    "merge.tooLong":
      "Die beiden Pläne enthalten zusammen mehr, als ein Plan enthalten darf, zum Beispiel zu viele Schlagwörter oder alternative Namen. Kürzen Sie einen der Pläne und führen Sie sie dann erneut zusammen.",
    "merge.linked":
      "Die Pläne wurden nicht zusammengeführt: Andere Pläne sind mit dem doppelten Plan oder seinen Aufgaben verknüpft. Entfernen Sie zuerst diese Verknüpfungen und führen Sie die Pläne dann erneut zusammen.",
    "merge.confirm":
      "{dup} in {main} zusammenführen? Das Duplikat wird logisch gelöscht.",
    "ppm.nav.engineering": "Engineering",
    "ppm.nav.calendar": "Kalender",
    "ppm.common.board": "Board",
    "ppm.nav.board": "Vorstand",
    "ppm.nav.auditor": "Prüfer",
    "ppm.nav.compliance": "Compliance",
    "ppm.nav.risk": "Risiko",
    "ppm.nav.security": "Sicherheit",
    "ppm.nav.regulator": "Regulierer",
    "ppm.nav.executive": "Führung",
    "ppm.nav.financials": "Finanzen",
    "ppm.nav.technology": "Technologie",
    "ppm.nav.gantt": "Gantt",
    "brand.name": "Main X · Pläne",
    "nav.toggle": "Navigation umschalten",
    "nav.cases": "Pläne",
    "nav.newCase": "Neuer Plan",
    "chrome.language": "Sprache",
    "nav.share": "Teilen",
    "nav.text_size": "Textgröße",
    "share.copy_link": "Link kopieren",
    "share.copied": "Link kopiert",
    "share.copy_failed":
      "Kopieren fehlgeschlagen — bitte aus der Adressleiste kopieren",
    "chrome.theme": "Thema",
    "chrome.theme_system": "Diesem Gerät folgen",
    "session.title": "Sitzung",
    "session.tokenAttached": "Token angehängt.",
    "session.clearToken": "Token löschen",
    "session.noToken": "Kein Token.",
    "session.signIn": "Anmelden",
    "session.pasteToken": "Token einfügen",
    "session.accessToken": "Zugriffstoken",
    "session.pastePlaceholder": "Zugriffstoken einfügen",
    "session.useToken": "Token verwenden",
    "session.hint": "Vom authentication-service (Magic-Link-Anmeldung).",
    "list.title": "Pläne",
    "list.new": "Neu",
    "list.loading": "Wird geladen…",
    "list.empty": "Noch keine Pläne.",
    "list.createOne": "Einen erstellen",
    "list.loadFailed": "Pläne konnten nicht geladen werden",
    "detail.loading": "Wird geladen…",
    "detail.notFound": "Nicht gefunden",
    "detail.caseType": "Art:",
    "detail.status": "Status:",
    "detail.priority": "Priorität:",
    "detail.agency": "Eigentümerorganisation:",
    "detail.caseNumber": "Code:",
    "detail.opened": "Übergeordneter Plan:",
    "detail.subjects": "Schlagwörter:",
    "detail.identifiers": "Bezeichner:",
    "detail.keywords": "Schlüsselwörter:",
    "detail.id": "ID:",
    "detail.edit": "Bearbeiten",
    "detail.checkDuplicates": "Duplikate prüfen",
    "detail.checking": "Wird geprüft…",
    "detail.checkFailed": "Prüfung fehlgeschlagen",
    "detail.delete": "Löschen",
    "detail.potentialDuplicates": "Mögliche Duplikate",
    "detail.noneAboveThreshold": "Keine über dem Abgleichschwellenwert.",
    "new.title": "Neuer Plan",
    "new.create": "Erstellen",
    "edit.title": "Plan bearbeiten",
    "edit.loading": "Wird geladen…",
    "edit.notFound": "Nicht gefunden",
    "edit.saveChanges": "Änderungen speichern",
    "form.title": "Name",
    "form.caseType": "Art",
    "form.status": "Status",
    "form.priority": "Priorität",
    "form.caseNumber": "Code",
    "form.openedDate": "Übergeordneter Plan (pid)",
    "form.agencyId": "ID der Eigentümerorganisation",
    "form.agencyName": "Name der Eigentümerorganisation",
    "form.alternateTitles": "Alternative Titel",
    "form.subjects": "Schlagwörter",
    "form.keywords": "Schlüsselwörter",
    "form.sameAs": "Identisch-mit-URLs",
    "form.languages": "Sprache",
    "form.commaSeparated": "(durch Komma getrennt)",
    "form.commaSeparatedIso": "(ein Sprachkürzel, etwa en oder de)",
    "form.identifiers": "Bezeichner",
    "form.valuePlaceholder": "Wert",
    "form.remove": "Entfernen",
    "form.addIdentifier": "+ Bezeichner hinzufügen",
    "form.empty": "—",
    "form.save": "Speichern",
    "form.saving": "Wird gespeichert…",
    "form.titleRequired": "Name ist erforderlich.",
    "form.saveFailed": "Speichern fehlgeschlagen",
    "form.sessionEnded":
      "Ihre Sitzung ist abgelaufen. Ihre Eingaben sind noch da: Melden Sie sich in einem neuen Tab erneut an und speichern Sie dann.",
    "form.signInNewTab": "Erneut anmelden (öffnet einen neuen Tab)",
    "form.leaveUnsaved":
      "Sie haben ungespeicherte Änderungen. Diese Seite trotzdem verlassen?",
    // PPM catalogue views (added 2026-07-18)
    "ppm.nav.dashboard": "Dashboard",
    "ppm.nav.proposals": "Vorschläge",
    "ppm.nav.ideas": "Ideen",
    "ppm.nav.scenarios": "Szenarien",
    "ppm.nav.objectives": "Ziele",
    "ppm.nav.capacity": "Kapazität",
    "ppm.nav.reports": "Berichte",
    "ppm.common.loadFailed": "Laden fehlgeschlagen",
    "ppm.common.actionFailed": "Aktion fehlgeschlagen",
    "ppm.common.loading": "Wird geladen…",
    "ppm.common.asOf": "Stand",
    "ppm.common.governance": "Governance",
    "ppm.common.schedule": "Zeitplan",
    "ppm.dashboard.title": "Portfolio-Dashboard",
    "ppm.dashboard.workItems": "Arbeitselemente",
    "ppm.dashboard.openProposals": "offene Vorschläge",
    "ppm.dashboard.materializedRisks": "eingetretene Risiken",
    "ppm.dashboard.exposure": "offene Risikoexposition",
    "ppm.dashboard.violations": "Zeitplanverstöße",
    "ppm.dashboard.overAllocated": "überlastete Personen",
    "ppm.dashboard.collection": "Sammlung",
    "ppm.dashboard.total": "Gesamt",
    "ppm.dashboard.red": "Rot",
    "ppm.dashboard.amber": "Gelb",
    "ppm.dashboard.green": "Grün",
    "ppm.dashboard.stages": "Phasen",
    "ppm.proposals.title": "Arbeitsaufnahme",
    "ppm.proposals.formTitle": "Titel des Vorschlags",
    "ppm.proposals.formSummary": "Zusammenfassung",
    "ppm.proposals.requested": "Beantragt (Haupteinheiten)",
    "ppm.proposals.open": "Vorschlag eröffnen",
    "ppm.proposals.filter": "Filter:",
    "ppm.proposals.allOpen": "alle offenen",
    "ppm.proposals.duplicates": "Duplikate?",
    "ppm.proposals.noDuplicates": "Keine doppelte Nachfrage gefunden.",
    "ppm.proposals.workItem": "Arbeitselement",
    "ppm.ideas.title": "Ideen",
    "ppm.ideas.formTitle": "Titel der Idee",
    "ppm.ideas.formPitch": "Kurzbeschreibung",
    "ppm.ideas.capture": "Erfassen",
    "ppm.ideas.convertTarget": "Umwandlungsziel:",
    "ppm.ideas.toProposal": "Zum Vorschlag",
    "ppm.ideas.dismiss": "Verwerfen",
    "ppm.ideas.empty": "Keine offenen Ideen — oben eine erfassen.",
    "ppm.scenarios.title": "Szenarioplanung",
    "ppm.scenarios.name": "Name des Szenarios",
    "ppm.scenarios.cap": "Budgetobergrenze (Haupt)",
    "ppm.scenarios.create": "Erstellen",
    "ppm.scenarios.evaluate": "Bewerten",
    "ppm.scenarios.commit": "Festschreiben",
    "ppm.scenarios.feasible": "machbar",
    "ppm.scenarios.exposure": "Exposition",
    "ppm.scenarios.alignment": "Ausrichtung",
    "ppm.objectives.title": "Ziele (OKRs)",
    "ppm.objectives.formTitle": "Titel des Ziels",
    "ppm.objectives.register": "Registrieren",
    "ppm.objectives.alignment": "Ausrichtung",
    "ppm.objectives.totalWeight": "Gesamtgewicht",
    "ppm.objectives.mapHint":
      "Elemente über das Governance-Panel des jeweiligen Elements mit Zielen verknüpfen.",
    "ppm.capacity.title": "Ressourcenkapazität",
    "ppm.capacity.person": "Person",
    "ppm.capacity.allocated": "Zugewiesen",
    "ppm.capacity.load": "Auslastung",
    "ppm.capacity.apply": "Anwenden",
    "ppm.capacity.empty":
      "Noch keine Zuweisungen — über das Governance-Panel eines Elements hinzufügen.",
    "ppm.reports.title": "Berichte",
    "ppm.reports.name": "Berichtsname",
    "ppm.reports.save": "Speichern",
    "ppm.reports.run": "Ausführen",
    "ppm.reports.rows": "Zeilen",
    "ppm.gov.title": "Governance",
    "ppm.gov.backToItem": "← zurück zum Arbeitselement",
    "ppm.gov.gates": "Gate-Verlauf",
    "ppm.gov.recordDecision": "Entscheidung erfassen",
    "ppm.gov.journeyComplete": "Gate-Verlauf abgeschlossen.",
    "ppm.gov.risks": "Risiken",
    "ppm.gov.raise": "Melden",
    "ppm.gov.escalate": "eskalieren",
    "ppm.gov.budget": "Budget",
    "ppm.gov.addLine": "Position hinzufügen",
    "ppm.gov.benefits": "Nutzen",
    "ppm.gov.declare": "Deklarieren",
    "ppm.gov.realize": "realisieren",
    "ppm.gov.objectives": "Ziele",
    "ppm.gov.map": "Verknüpfen",
    "ppm.gov.noMappings": "Noch keine Zielverknüpfungen.",
    "ppm.gov.milestones": "Meilensteine",
    "ppm.gov.add": "Hinzufügen",
    "ppm.gov.complete": "abschließen",
    "ppm.gov.overdue": "überfällig",
    "ppm.gov.done": "erledigt",
    "ppm.gov.allocations": "Zuweisungen",
    "ppm.gov.allocate": "Zuweisen",
    "ppm.schedule.title": "Portfolio-Zeitplan",
    "ppm.schedule.dependencies": "Abhängigkeiten",
    "ppm.schedule.undated": "ohne Datum",
    "ppm.schedule.critical": "kritisch",
    "ppm.schedule.portfoliosOnly":
      "Zeitpläne werden je Portfolio-Dach gezeichnet.",
    "auth.signin": "Anmelden",
    "auth.signout": "Abmelden",
    "share.email": "Link per E-Mail senden",
    "share.linkedin": "Auf LinkedIn teilen",
    "share.reddit": "Auf Reddit teilen",
    "share.bluesky": "Auf Bluesky teilen",
    "share.mastodon": "Auf Mastodon teilen",
    "splash.hero.secondary": "Was Sie erwartet",
    "splash.benefits.title": "Warum Teams sich dafür entscheiden",
    "splash.features.title": "Was Sie tun können",
    "splash.trust.title": "Für Vertrauen gebaut",
    "splash.trust.1.title": "Anmeldung ohne Passwort",
    "splash.trust.1.body":
      "Ein Magic-Link per E-Mail: kein Passwort, das verloren gehen oder mehrfach verwendet werden könnte.",
    "splash.trust.2.title": "Attributbasierte Berechtigungen",
    "splash.trust.2.body":
      "Fein abgestufte Regeln legen fest, wer lesen, schreiben, zusammenführen oder löschen darf.",
    "splash.trust.3.title": "Manipulationssicheres Audit-Protokoll",
    "splash.trust.3.body":
      "Ein nur ergänzbarer Verlauf hält jede Änderung fest und wer sie vorgenommen hat.",
    "splash.trust.4.title": "Datenschutzkontrollen",
    "splash.trust.4.body":
      "Sensible Angaben sind maskiert, sofern Sie sie nicht einsehen dürfen.",
    "splash.trust.5.title": "Offene Standards",
    "splash.trust.5.body":
      "REST mit OpenAPI und HL7 FHIR, wo Gesundheitssysteme es benötigen.",
    "splash.trust.6.title": "Spricht Ihre Sprache",
    "splash.trust.6.body":
      "Arabisch, Chinesisch, Deutsch, Englisch, Französisch, Hindi, Spanisch und Walisisch.",
    "splash.cta.title": "Bereit für den Einstieg?",
    "splash.cta.body":
      "Melden Sie sich mit einem Magic-Link an, der an Ihre E-Mail-Adresse gesendet wird. Kein Passwort nötig.",
    "splash.benefits.1.title": "Ein Planbaum",
    "nav.tour": "Rundgang",
    "splash.hero.tour": "Rundgang starten",
    "tour.head": "Machen Sie den Rundgang",
    "tour.toc": "Auf dieser Seite",
    "tour.open": "Diese Ansicht öffnen",
    "tour.top": "Nach oben",
    "tour.start.title": "Bevor Sie beginnen",
    "tour.start.summary":
      "Für die Arbeit mit echten Daten benötigen Sie ein Konto. Die Anmeldung dauert weniger als eine Minute und kommt ohne Passwort aus.",
    "tour.start.step.1":
      "Wählen Sie oben rechts Anmelden und geben Sie Ihre E-Mail-Adresse ein.",
    "tour.start.step.2":
      "Öffnen Sie den Magic-Link, den wir Ihnen per E-Mail senden. Er funktioniert nur einmal und läuft schnell ab.",
    "tour.start.step.3":
      "Sie kehren angemeldet in die Anwendung zurück, ohne etwas merken oder zurücksetzen zu müssen.",
    "tour.start.step.4":
      "Mit den Schaltflächen neben Anmelden ändern Sie Thema, Sprache und Textgröße oder teilen die Seite.",
    "signin.sso": "Mit SSO anmelden",
    "signin.oidc": "Mit {provider} anmelden",
    "signin.oidcError":
      "Die Anmeldung wurde nicht abgeschlossen. Bitte versuchen Sie es erneut.",
    "signin.oidcDenied":
      "Die Anmeldung wurde abgebrochen oder von Ihrer Organisation nicht erlaubt.",
    "signin.oidcUnavailable":
      "Der Anmeldedienst ist nicht erreichbar. Bitte versuchen Sie es später erneut.",
    "splash.hero.title": "Jeder Plan, eine verbundene Sicht",
    "splash.hero.subtitle":
      "Verwalten Sie Portfolios, Projekte und Produkte in einem rekursiven Planbaum, von der ersten Idee bis zur Lieferung, mit integrierter Steuerung, Terminplänen und Audit-Protokoll.",
    "splash.benefits.1.body":
      "Jeder Plan kann jeden anderen enthalten, vom ganzen Portfolio bis zur einzelnen Aufgabe.",
    "splash.benefits.2.title": "Gesundheit auf einen Blick",
    "splash.benefits.2.body":
      "Dashboards fassen Phase, Risiko und Budgetstatus über alle Pläne zusammen.",
    "splash.benefits.3.title": "Weniger doppelte Pläne",
    "splash.benefits.3.body":
      "Der Abgleich meldet einen wahrscheinlich doppelten Plan beim Anlegen, und das Zusammenführen behält einen.",
    "splash.benefits.4.title": "Entscheidungen mit Belegen",
    "splash.benefits.4.body":
      "Ansichten für Geschäftsführung, Finanzen und Technik zeigen, was jetzt Aufmerksamkeit braucht.",
    "splash.benefits.5.title": "Arbeit, die fließt",
    "splash.benefits.5.body":
      "Kanban-Boards und Burndown-Diagramme zeigen echten Fortschritt statt Wunschstatus.",
    "splash.benefits.6.title": "Von der Idee zur Lieferung",
    "splash.benefits.6.body":
      "Ideen werden zu Vorschlägen und dann zu Plänen, in einer Pipeline, die alle sehen können.",
    "splash.features.1.title": "Rekursive Pläne",
    "splash.features.1.body":
      "Eine optionale Art-Bezeichnung und ein Elternverweis, mit Aggregation über jede Ebene.",
    "splash.features.2.title": "Aufgabenboards",
    "splash.features.2.body":
      "Ein Kanban-Board, Sprints und ein ehrliches Burndown für jeden Plan.",
    "splash.features.3.title": "Governance",
    "splash.features.3.body":
      "Gates, Risiken, Budgetpositionen, Nutzen und Meilensteine in einem Bereich.",
    "splash.features.4.title": "Zeitplan und Gantt",
    "splash.features.4.body":
      "Terminierte Teilpläne, Abhängigkeiten und der kritische Pfad in einem Gantt-Diagramm.",
    "splash.features.5.title": "Aufnahme und Szenarien",
    "splash.features.5.body":
      "Erfassen Sie Ideen, stimmen Sie über Vorschläge ab und vergleichen Sie Was-wäre-wenn-Portfolios.",
    "splash.features.6.title": "Ziele und Kapazität",
    "splash.features.6.body":
      "Richten Sie Pläne an OKRs aus und sehen Sie die Auslastung pro Person, mit markierter Überbelegung.",
    "tour.intro":
      "Ein geführter Rundgang durch das Planregister: wie Sie einen Plan anlegen, sein Lieferboard betreiben, seinen Fluss lesen, eine Idee bis zum Plan führen und ihn durch die Governance steuern.",
    "tour.s1.title": "Einen Plan anlegen",
    "tour.s1.summary":
      "Erfassen Sie einen Plan mit Namen, optionaler Art-Bezeichnung und Elternplan, sodass er im einen Planbaum steht.",
    "tour.s1.step.1":
      "Öffnen Sie „Pläne“ und wählen Sie „Neu“ (oder gehen Sie direkt zum Formular für einen neuen Plan).",
    "tour.s1.step.2":
      "Füllen Sie den Namen aus (erforderlich), wählen Sie dann optional Art, Status und Priorität und ergänzen Sie Code, Eigentümerorganisation, Tags und Schlüsselwörter.",
    "tour.s1.step.3":
      "Legen Sie „Übergeordnetes Portfolio (pid)“ fest, um den Plan in einem anderen Plan zu platzieren, und ergänzen Sie vorhandene Kennungen.",
    "tour.s1.step.4":
      "Wählen Sie „Erstellen“. Der Plan wird gespeichert, und Sie gelangen auf seine Detailseite.",
    "tour.s2.title": "Einen Plan finden und mit Duplikaten umgehen",
    "tour.s2.summary":
      "Filtern Sie die Planliste, öffnen Sie einen Datensatz und prüfen Sie, ob er einen anderen Plan wiederholt, bevor Sie ihn zusammenführen.",
    "tour.s2.step.1":
      "Grenzen Sie unter „Pläne“ die Liste mit dem Tabellenfilter nach Namen ein und öffnen Sie dann einen Plan, um Art, Status, Code, Eigentümerorganisation, Tags und Kennungen zu sehen.",
    "tour.s2.step.2":
      "Wählen Sie auf der Detailseite „Duplikate prüfen“. Wahrscheinliche Treffer erscheinen unter „Mögliche Duplikate“ mit ihren Bewertungen.",
    "tour.s2.step.3":
      "Öffnen Sie den passenden Plan, um beide zu vergleichen, und korrigieren Sie mit „Bearbeiten“ einen der Datensätze.",
    "tour.s2.step.4":
      "Geben Sie unter „Zusammenführen“ die „ID des verbleibenden Plans“ und die „ID des doppelten Plans“ ein, wählen Sie „Vorschau laden“ und dann „Zusammenführen“. Das Duplikat wird weich gelöscht und unter „Letzte Zusammenführungen“ aufgelistet.",
    "tour.s3.title": "Das Lieferboard betreiben",
    "tour.s3.summary":
      "Jeder Plan hat ein Kanban-Board mit Sprints und einem Burndown, um seine Aufgaben zu verfolgen.",
    "tour.s3.step.1": "Öffnen Sie einen Plan und wählen Sie „Board“.",
    "tour.s3.step.2":
      "Geben Sie einen Aufgabentitel (Feld „New task title“), optionale Story Points und einen Sprint ein und wählen Sie „Add task“ (diese Seite ist nur auf Englisch).",
    "tour.s3.step.3":
      "Ziehen Sie eine Karte zwischen „Todo“, „In progress“, „In review“, „Done“ und „Blocked“ (offen, in Arbeit, in Prüfung, erledigt, blockiert). Jedes Ziehen wird als Statusänderung gespeichert.",
    "tour.s3.step.4":
      "Geben Sie unter „Sprints“ einen Sprintnamen mit Start- und Enddatum ein und wählen Sie „Add sprint“. Wählen Sie ihn, um das Burndown zu sehen, und nutzen Sie die Bereiche für Standup, Retro-Notizen und Velocity.",
    "tour.s4.title": "Den Fluss eines Plans lesen",
    "tour.s4.summary":
      "Die zeitbasierte Analyse zeigt, wohin die Kalenderzeit eines Plans geht, nicht nur, wie ausgelastet die Menschen sind.",
    "tour.s4.step.1": "Öffnen Sie einen Plan und wählen Sie „Flow“.",
    "tour.s4.step.2":
      "Lesen Sie zuerst die Kennzahlenkacheln: „Service level expectation“, „Flow efficiency“, „First pass yield“ und „Work in progress“ (diese Seite ist nur auf Englisch).",
    "tour.s4.step.3":
      "Prüfen Sie „Aging work in progress“ auf Einträge, die länger als erwartet gewartet haben, und sehen Sie sich dann „Blocked“ und „Rework“ an.",
    "tour.s4.step.4":
      "Nutzen Sie das Fenster „Cumulative flow“, das Ranking „Constraints“ und die „Distributions“, um zu sehen, was die Lieferung bremst. Nichts davon bewertet einzelne Personen.",
    "tour.s5.title": "Von der Idee zum Plan",
    "tour.s5.summary":
      "Erfassen Sie eine Idee, lassen Sie abstimmen und führen Sie sie über einen Vorschlag in einen echten Plan.",
    "tour.s5.step.1":
      "Öffnen Sie „Ideen“ und nutzen Sie „Erfassen“ mit einem Titel der Idee und einer Kurzbeschreibung. Mit dem Pfeil nach oben wird abgestimmt, und die meistbewerteten Ideen stehen zuerst.",
    "tour.s5.step.2":
      "Wählen Sie ein Umwandlungsziel und dann „Zum Vorschlag“. Eine Idee, die niemand verfolgt, lässt sich stattdessen verwerfen.",
    "tour.s5.step.3":
      "Öffnen Sie „Vorschläge“ (Arbeitsaufnahme). Ein Entwurf wird eingereicht, dann geprüft und schließlich genehmigt oder abgelehnt. Mit „Duplikate?“ prüfen Sie auf wiederholte Nachfrage.",
    "tour.s5.step.4":
      "Wählen Sie bei einem genehmigten Vorschlag „promote“. Er wird zu einem Plan, und der Link „Arbeitselement“ führt Sie dorthin.",
    "tour.s6.title": "Einen Plan per Governance steuern",
    "tour.s6.summary":
      "Ein Bereich enthält die Gates, Risiken, das Budget, die Nutzen, Meilensteine und Zuweisungen eines Plans.",
    "tour.s6.step.1": "Öffnen Sie einen Plan und wählen Sie „Governance“.",
    "tour.s6.step.2":
      "Wählen Sie unter „Gate-Verlauf“ eine Entscheidung (genehmigt, mit Auflagen genehmigt, zurückgestellt oder abgelehnt) und „Entscheidung erfassen“, um zum nächsten Gate zu wechseln.",
    "tour.s6.step.3":
      "Melden Sie ein neues Risiko und eskalieren Sie es, wenn es wächst. Fügen Sie unter „Budget“ Positionen mit Kategorie und geplantem Betrag hinzu, deklarieren Sie „Nutzen“ und realisieren Sie ihn, sobald er eintritt.",
    "tour.s6.step.4":
      "Fügen Sie „Meilensteine“ hinzu, schließen Sie sie ab und nutzen Sie „Zuweisen“, um Menschen Kapazität zu geben. Der Link „Zeitplan“ zeichnet Termine und Abhängigkeiten.",
  },
  "en-001": {
    ...PAGES_EN,
    // Merge page (/plans/merge)
    "nav.merge": "Merge",
    "merge.title": "Merge plans",
    "merge.mainId": "Surviving plan id",
    "merge.mainIdHint": "The plan that is kept.",
    "merge.dupId": "Duplicate plan id",
    "merge.dupIdHint": "The plan folded in and soft-deleted.",
    "merge.reason": "Reason",
    "merge.reasonHint": "Optional; recorded in the merge history.",
    "merge.reasonPlaceholder": "Confirmed duplicate",
    "merge.loadPreview": "Load preview",
    "merge.merging": "Merging…",
    "merge.merge": "Merge",
    "merge.bothIdsRequired": "Both plan ids are required.",
    "merge.mustDiffer": "The surviving and duplicate plans must differ.",
    "merge.preview": "Preview",
    "merge.main": "Surviving plan",
    "merge.duplicate": "Duplicate plan",
    "merge.completed": "Merge completed",
    "merge.viewMain": "View surviving plan",
    "merge.recent": "Recent merges",
    "merge.recentEmpty": "No merges recorded yet.",
    "merge.mergedAt": "Merged at",
    "merge.actor": "Actor",
    "merge.tooLong":
      "Together these two plans hold more than one plan may, such as too many keywords or alternate names. Shorten one of them, then merge again.",
    "merge.linked":
      "The plans were not merged: other plans are linked to the duplicate or to its tasks. Remove those links first, then merge again.",
    "merge.confirm": "Merge {dup} into {main}? The duplicate is soft-deleted.",
    "ppm.nav.engineering": "Engineering",
    "ppm.nav.calendar": "Calendar",
    "ppm.common.board": "Board",
    "ppm.nav.board": "Board",
    "ppm.nav.auditor": "Auditor",
    "ppm.nav.compliance": "Compliance",
    "ppm.nav.risk": "Risk",
    "ppm.nav.security": "Security",
    "ppm.nav.regulator": "Regulator",
    "ppm.nav.executive": "Executive",
    "ppm.nav.financials": "Financials",
    "ppm.nav.technology": "Technology",
    "ppm.nav.gantt": "Gantt",
    // Layout / chrome
    "brand.name": "Main X · Plans",
    "nav.toggle": "Toggle navigation",
    "nav.cases": "Plans",
    "nav.newCase": "New plan",
    "chrome.language": "Language",
    "nav.share": "Share",
    "nav.text_size": "Text size",
    "share.copy_link": "Copy Link",
    "share.copied": "Link copied",
    "share.copy_failed": "Could not copy — copy it from the address bar",
    "chrome.theme": "Theme",
    "chrome.theme_system": "Follow this device",
    // Session
    "session.title": "Session",
    "session.tokenAttached": "Token attached.",
    "session.clearToken": "Clear token",
    "session.noToken": "No token.",
    "session.signIn": "Sign in",
    "session.pasteToken": "Paste a token",
    "session.accessToken": "Access token",
    "session.pastePlaceholder": "Paste access token",
    "session.useToken": "Use token",
    "session.hint": "From the authentication-service (magic-link sign-in).",
    // Plans list
    "list.title": "Plans",
    "list.new": "New",
    "list.loading": "Loading…",
    "list.empty": "No plans yet.",
    "list.createOne": "Create one",
    "list.loadFailed": "Failed to load the plans",
    // Plan detail
    "detail.loading": "Loading…",
    "detail.notFound": "Not found",
    "detail.caseType": "Kind:",
    "detail.status": "Status:",
    "detail.priority": "Priority:",
    "detail.agency": "Owner org:",
    "detail.caseNumber": "Code:",
    "detail.opened": "Parent plan:",
    "detail.subjects": "Tags:",
    "detail.identifiers": "Identifiers:",
    "detail.keywords": "Keywords:",
    "detail.id": "ID:",
    "detail.edit": "Edit",
    "detail.checkDuplicates": "Check duplicates",
    "detail.checking": "Checking…",
    "detail.checkFailed": "Check failed",
    "detail.delete": "Delete",
    "detail.potentialDuplicates": "Potential duplicates",
    "detail.noneAboveThreshold": "None above the match threshold.",
    // New plan
    "new.title": "New plan",
    "new.create": "Create",
    // Edit plan
    "edit.title": "Edit plan",
    "edit.loading": "Loading…",
    "edit.notFound": "Not found",
    "edit.saveChanges": "Save changes",
    // Plan form
    "form.title": "Name",
    "form.caseType": "Kind",
    "form.status": "Status",
    "form.priority": "Priority",
    "form.caseNumber": "Code",
    "form.openedDate": "Parent plan (pid)",
    "form.agencyId": "Owner org id",
    "form.agencyName": "Owner org name",
    "form.alternateTitles": "Alternate titles",
    "form.subjects": "Tags",
    "form.keywords": "Keywords",
    "form.sameAs": "Same-as URLs",
    "form.languages": "Language",
    "form.commaSeparated": "(comma-separated)",
    "form.commaSeparatedIso": "(one language tag, such as en or cy)",
    "form.identifiers": "Identifiers",
    "form.valuePlaceholder": "value",
    "form.remove": "Remove",
    "form.addIdentifier": "+ Add identifier",
    "form.empty": "—",
    "form.save": "Save",
    "form.saving": "Saving…",
    "form.titleRequired": "Name is required.",
    "form.saveFailed": "Save failed",
    "form.sessionEnded":
      "Your session has ended. What you typed is still here: sign in again in a new tab, then save.",
    "form.signInNewTab": "Sign in again (opens a new tab)",
    "form.leaveUnsaved":
      "You have changes that are not saved. Leave this page anyway?",
    // PPM catalogue views (added 2026-07-18)
    "ppm.nav.dashboard": "Dashboard",
    "ppm.nav.proposals": "Proposals",
    "ppm.nav.ideas": "Ideas",
    "ppm.nav.scenarios": "Scenarios",
    "ppm.nav.objectives": "Objectives",
    "ppm.nav.capacity": "Capacity",
    "ppm.nav.reports": "Reports",
    "ppm.common.loadFailed": "load failed",
    "ppm.common.actionFailed": "action failed",
    "ppm.common.loading": "Loading…",
    "ppm.common.asOf": "as of",
    "ppm.common.governance": "Governance",
    "ppm.common.schedule": "Schedule",
    "ppm.dashboard.title": "Portfolio dashboard",
    "ppm.dashboard.workItems": "work items",
    "ppm.dashboard.openProposals": "open proposals",
    "ppm.dashboard.materializedRisks": "materialized risks",
    "ppm.dashboard.exposure": "open risk exposure",
    "ppm.dashboard.violations": "schedule violations",
    "ppm.dashboard.overAllocated": "over-allocated people",
    "ppm.dashboard.collection": "Collection",
    "ppm.dashboard.total": "Total",
    "ppm.dashboard.red": "Red",
    "ppm.dashboard.amber": "Amber",
    "ppm.dashboard.green": "Green",
    "ppm.dashboard.stages": "Stages",
    "ppm.proposals.title": "Work intake",
    "ppm.proposals.formTitle": "Proposal title",
    "ppm.proposals.formSummary": "Summary",
    "ppm.proposals.requested": "Requested (major units)",
    "ppm.proposals.open": "Open proposal",
    "ppm.proposals.filter": "Filter:",
    "ppm.proposals.allOpen": "all open",
    "ppm.proposals.duplicates": "duplicates?",
    "ppm.proposals.noDuplicates": "No duplicate demand found.",
    "ppm.proposals.workItem": "work item",
    "ppm.ideas.title": "Ideas",
    "ppm.ideas.formTitle": "Idea title",
    "ppm.ideas.formPitch": "Pitch",
    "ppm.ideas.capture": "Capture",
    "ppm.ideas.convertTarget": "Convert target:",
    "ppm.ideas.toProposal": "To proposal",
    "ppm.ideas.dismiss": "Dismiss",
    "ppm.ideas.empty": "No open ideas — capture one above.",
    "ppm.scenarios.title": "Scenario planning",
    "ppm.scenarios.name": "Scenario name",
    "ppm.scenarios.cap": "Budget cap (major)",
    "ppm.scenarios.create": "Create",
    "ppm.scenarios.evaluate": "Evaluate",
    "ppm.scenarios.commit": "Commit",
    "ppm.scenarios.feasible": "feasible",
    "ppm.scenarios.exposure": "exposure",
    "ppm.scenarios.alignment": "alignment",
    "ppm.objectives.title": "Objectives (OKRs)",
    "ppm.objectives.formTitle": "Objective title",
    "ppm.objectives.register": "Register",
    "ppm.objectives.alignment": "Alignment",
    "ppm.objectives.totalWeight": "total weight",
    "ppm.objectives.mapHint":
      "Map items to objectives from each item's governance panel.",
    "ppm.capacity.title": "Resource capacity",
    "ppm.capacity.person": "Person",
    "ppm.capacity.allocated": "Allocated",
    "ppm.capacity.load": "Load",
    "ppm.capacity.apply": "Apply",
    "ppm.capacity.empty":
      "No allocations yet — add them on an item's governance panel.",
    "ppm.reports.title": "Reports",
    "ppm.reports.name": "Report name",
    "ppm.reports.save": "Save",
    "ppm.reports.run": "Run",
    "ppm.reports.rows": "rows",
    "ppm.gov.title": "Governance",
    "ppm.gov.backToItem": "← back to the work item",
    "ppm.gov.gates": "Gate journey",
    "ppm.gov.recordDecision": "Record decision",
    "ppm.gov.journeyComplete": "Gate journey complete.",
    "ppm.gov.risks": "Risks",
    "ppm.gov.raise": "Raise",
    "ppm.gov.escalate": "escalate",
    "ppm.gov.budget": "Budget",
    "ppm.gov.addLine": "Add line",
    "ppm.gov.benefits": "Benefits",
    "ppm.gov.declare": "Declare",
    "ppm.gov.realize": "realize",
    "ppm.gov.objectives": "Objectives",
    "ppm.gov.map": "Map",
    "ppm.gov.noMappings": "No objective mappings yet.",
    "ppm.gov.milestones": "Milestones",
    "ppm.gov.add": "Add",
    "ppm.gov.complete": "complete",
    "ppm.gov.overdue": "overdue",
    "ppm.gov.done": "done",
    "ppm.gov.allocations": "Allocations",
    "ppm.gov.allocate": "Allocate",
    "ppm.schedule.title": "Portfolio schedule",
    "ppm.schedule.dependencies": "Dependencies",
    "ppm.schedule.undated": "undated",
    "ppm.schedule.critical": "critical",
    "ppm.schedule.portfoliosOnly":
      "Schedules are drawn per portfolio umbrella.",
    "auth.signin": "Sign in",
    "auth.signout": "Sign out",
    "share.email": "Email Link",
    "share.linkedin": "Share on LinkedIn",
    "share.reddit": "Share on Reddit",
    "share.bluesky": "Share on Bluesky",
    "share.mastodon": "Share on Mastodon",
    "splash.hero.secondary": "See what's inside",
    "splash.benefits.title": "Why teams choose it",
    "splash.features.title": "What you can do",
    "splash.trust.title": "Built for trust",
    "splash.trust.1.title": "Passwordless sign-in",
    "splash.trust.1.body":
      "A magic link sent to your email: no password to leak or reuse.",
    "splash.trust.2.title": "Attribute-based permissions",
    "splash.trust.2.body":
      "Fine-grained rules decide who may read, write, merge or delete.",
    "splash.trust.3.title": "Tamper-evident audit trail",
    "splash.trust.3.body":
      "An append-only history records every change and who made it.",
    "splash.trust.4.title": "Privacy controls",
    "splash.trust.4.body":
      "Sensitive details are masked unless you are entitled to see them.",
    "splash.trust.5.title": "Open standards",
    "splash.trust.5.body":
      "REST with OpenAPI, and HL7 FHIR where health systems need it.",
    "splash.trust.6.title": "Speaks your language",
    "splash.trust.6.body":
      "Arabic, Chinese, English, French, German, Hindi, Spanish and Welsh.",
    "splash.cta.title": "Ready to get started?",
    "splash.cta.body":
      "Sign in with a magic link sent to your email. No password needed.",
    "splash.hero.title": "Every plan, one connected view",
    "splash.hero.subtitle":
      "Manage portfolios, projects, and products in one recursive plan tree, from first idea to delivery, with governance, schedules, and an audit trail built in.",
    "splash.benefits.1.title": "One plan tree",
    "splash.benefits.1.body":
      "Every plan can contain any other, from a whole portfolio down to a single task.",
    "splash.benefits.2.title": "Health at a glance",
    "splash.benefits.2.body":
      "Dashboards roll up stage, risk, and budget status across every plan.",
    "splash.benefits.3.title": "Fewer duplicate plans",
    "splash.benefits.3.body":
      "Matching flags a likely duplicate plan as it is created, and merging keeps one.",
    "splash.benefits.4.title": "Decisions with evidence",
    "splash.benefits.4.body":
      "Executive, finance, and technology views show what needs attention now.",
    "splash.benefits.5.title": "Work that flows",
    "splash.benefits.5.body":
      "Kanban boards and burndown charts show real progress, not wishful status.",
    "splash.benefits.6.title": "Ideas to delivery",
    "splash.benefits.6.body":
      "Ideas become proposals, then plans, through a pipeline everyone can see.",
    "splash.features.1.title": "Recursive plans",
    "splash.features.1.body":
      "An optional kind label and a parent link, with roll-ups through every level.",
    "splash.features.2.title": "Task boards",
    "splash.features.2.body":
      "A Kanban board, sprints, and an honest burndown for each plan.",
    "splash.features.3.title": "Governance",
    "splash.features.3.body":
      "Stage gates, risks, budget lines, benefits, and milestones in one panel.",
    "splash.features.4.title": "Schedule and Gantt",
    "splash.features.4.body":
      "Dated child plans, dependencies, and the critical path on a Gantt chart.",
    "splash.features.5.title": "Intake and scenarios",
    "splash.features.5.body":
      "Capture ideas, vote on proposals, and compare what-if portfolios.",
    "splash.features.6.title": "Objectives and capacity",
    "splash.features.6.body":
      "Align plans to OKRs and see per-person load, with over-allocation flagged.",
    "nav.tour": "Tour",
    "splash.hero.tour": "Take the tour",
    "tour.head": "Take the tour",
    "tour.toc": "On this page",
    "tour.open": "Open this screen",
    "tour.top": "Back to top",
    "tour.start.title": "Before you begin",
    "tour.start.summary":
      "You need an account to work with real data. Signing in takes under a minute and needs no password.",
    "tour.start.step.1":
      "Choose Sign in at the top right and enter your email address.",
    "tour.start.step.2":
      "Open the magic link we email you. It works once and expires quickly.",
    "tour.start.step.3":
      "You return to the app signed in, with nothing to remember or reset.",
    "tour.start.step.4":
      "Use the buttons beside Sign in to change the theme, language and text size, or to share the page.",
    "tour.intro":
      "A guided walkthrough of the plan registry: how to create a plan, run its delivery board, read its flow, take an idea all the way to a plan, and steer it through governance.",
    "tour.s1.title": "Create a plan",
    "tour.s1.summary":
      "Register a plan with a name, an optional kind label and a parent, so it sits in the one plan tree.",
    "tour.s1.step.1":
      "Open Plans and choose New (or go straight to the new-plan form).",
    "tour.s1.step.2":
      "Fill in Name, which is required, then pick an optional Kind, Status and Priority, and add a Code, Owner org, tags and keywords.",
    "tour.s1.step.3":
      "Set Parent portfolio (pid) to place the plan inside another plan, and add any identifiers you already hold.",
    "tour.s1.step.4":
      "Choose Create. The plan is saved and you land on its detail page.",
    "tour.s2.title": "Find a plan and deal with duplicates",
    "tour.s2.summary":
      "Filter the plan list, open a record, and check whether it repeats another plan before you merge it.",
    "tour.s2.step.1":
      "On Plans, use the grid filter to narrow the list by Name, then open a plan to see its Kind, Status, Code, Owner org, tags and identifiers.",
    "tour.s2.step.2":
      "On the detail page choose Check duplicates. Likely matches appear under Potential duplicates with their scores.",
    "tour.s2.step.3":
      "Open the matching plan to compare the two, then use Edit to correct either record.",
    "tour.s2.step.4":
      "On Merge, enter the Surviving plan id and Duplicate plan id, choose Load preview, then Merge. The duplicate is soft-deleted and listed under Recent merges.",
    "tour.s3.title": "Run the delivery board",
    "tour.s3.summary":
      "Each plan has a Kanban board, with sprints and a burndown, to track its tasks.",
    "tour.s3.step.1": "Open a plan and choose Board.",
    "tour.s3.step.2":
      "Enter a New task title, optional story points and a sprint, then choose Add task.",
    "tour.s3.step.3":
      "Drag a card between Todo, In progress, In review, Done and Blocked. Each drag is saved as a status change.",
    "tour.s3.step.4":
      "Under Sprints, enter a Sprint name with a start and end date and choose Add sprint. Select it to see the burndown, and use the standup, retro notes and velocity sections.",
    "tour.s4.title": "Read a plan's flow",
    "tour.s4.summary":
      "Time-based analysis shows where a plan's calendar time goes, not just how busy people are.",
    "tour.s4.step.1": "Open a plan and choose Flow.",
    "tour.s4.step.2":
      "Read the headline tiles first: Service level expectation, Flow efficiency, First pass yield and Work in progress.",
    "tour.s4.step.3":
      "Check Aging work in progress for items that have waited longer than expected, then look at Blocked and Rework.",
    "tour.s4.step.4":
      "Use the Cumulative flow window, the Constraints ranking and the Distributions to see what is slowing delivery. Nothing here ranks individual people.",
    "tour.s5.title": "From idea to plan",
    "tour.s5.summary":
      "Capture an idea, let people vote, then move it through a proposal into a real plan.",
    "tour.s5.step.1":
      "Open Ideas and use Capture with an Idea title and a Pitch. People vote with the up arrow, and the most-voted ideas come first.",
    "tour.s5.step.2":
      "Pick a Convert target and choose To proposal. An idea nobody will act on can be dismissed instead.",
    "tour.s5.step.3":
      "Open Proposals (work intake). A draft is submitted, then reviewed, then approved or rejected. Use duplicates? to check for repeated demand.",
    "tour.s5.step.4":
      "Choose promote on an approved proposal. It becomes a plan, and the work item link takes you to it.",
    "tour.s6.title": "Steer a plan with governance",
    "tour.s6.summary":
      "One panel holds a plan's gates, risks, budget, benefits, milestones and allocations.",
    "tour.s6.step.1": "Open a plan and choose Governance.",
    "tour.s6.step.2":
      "Under Gate journey, choose a decision (approved, approved with conditions, hold or rejected) and Record decision to move to the next gate.",
    "tour.s6.step.3":
      "Raise a New risk and escalate it if it grows. Add Budget lines with a category and planned amount, and declare Benefits, then realize them as they arrive.",
    "tour.s6.step.4":
      "Add Milestones, mark them complete, and use Allocate to give people capacity. The Schedule link draws the dates and dependencies.",
    "signin.sso": "Sign in with SSO",
    "signin.oidc": "Sign in with {provider}",
    "signin.oidcError": "Sign-in did not complete. Please try again.",
    "signin.oidcDenied":
      "Sign-in was cancelled or is not permitted by your organization.",
    "signin.oidcUnavailable":
      "The sign-in service cannot be reached. Please try again later.",
  },
  "es-001": {
    // Merge page (/plans/merge)
    "nav.merge": "Combinar",
    "merge.title": "Combinar planes",
    "merge.mainId": "Id del plan superviviente",
    "merge.mainIdHint": "El plan que se conserva.",
    "merge.dupId": "Id del plan duplicado",
    "merge.dupIdHint": "El plan que se integra y se elimina de forma lógica.",
    "merge.reason": "Motivo",
    "merge.reasonHint":
      "Opcional; se registra en el historial de combinaciones.",
    "merge.reasonPlaceholder": "Duplicado confirmado",
    "merge.loadPreview": "Cargar vista previa",
    "merge.merging": "Combinando…",
    "merge.merge": "Combinar",
    "merge.bothIdsRequired": "Se requieren ambos id de plan.",
    "merge.mustDiffer":
      "El plan superviviente y el duplicado deben ser distintos.",
    "merge.preview": "Vista previa",
    "merge.main": "Plan superviviente",
    "merge.duplicate": "Plan duplicado",
    "merge.completed": "Combinación completada",
    "merge.viewMain": "Ver el plan superviviente",
    "merge.recent": "Combinaciones recientes",
    "merge.recentEmpty": "Todavía no hay combinaciones registradas.",
    "merge.mergedAt": "Combinado el",
    "merge.actor": "Actor",
    "merge.tooLong":
      "Los dos planes juntos contienen más de lo que puede contener un plan, por ejemplo demasiadas palabras clave o nombres alternativos. Acorte uno de ellos y vuelva a fusionar.",
    "merge.linked":
      "Los planes no se fusionaron: hay otros planes vinculados al plan duplicado o a sus tareas. Quite primero esos vínculos y después vuelva a fusionar.",
    "merge.confirm":
      "¿Combinar {dup} en {main}? El duplicado se eliminará de forma lógica.",
    "ppm.nav.engineering": "Ingeniería",
    "ppm.nav.calendar": "Calendario",
    "ppm.common.board": "Tablero",
    "ppm.nav.board": "Consejo",
    "ppm.nav.auditor": "Auditor",
    "ppm.nav.compliance": "Cumplimiento",
    "ppm.nav.risk": "Riesgo",
    "ppm.nav.security": "Seguridad",
    "ppm.nav.regulator": "Regulador",
    "ppm.nav.executive": "Ejecutivo",
    "ppm.nav.financials": "Finanzas",
    "ppm.nav.technology": "Tecnología",
    "ppm.nav.gantt": "Gantt",
    "brand.name": "Main X · Planes",
    "nav.toggle": "Alternar navegación",
    "nav.cases": "Planes",
    "nav.newCase": "Nuevo plan",
    "chrome.language": "Idioma",
    "nav.share": "Compartir",
    "nav.text_size": "Tamaño del texto",
    "share.copy_link": "Copiar enlace",
    "share.copied": "Enlace copiado",
    "share.copy_failed":
      "No se pudo copiar — cópielo desde la barra de direcciones",
    "chrome.theme": "Tema",
    "chrome.theme_system": "Seguir este dispositivo",
    "session.title": "Sesión",
    "session.tokenAttached": "Token adjunto.",
    "session.clearToken": "Borrar token",
    "session.noToken": "Sin token.",
    "session.signIn": "Iniciar sesión",
    "session.pasteToken": "Pegar un token",
    "session.accessToken": "Token de acceso",
    "session.pastePlaceholder": "Pegar token de acceso",
    "session.useToken": "Usar token",
    "session.hint": "Del authentication-service (inicio con enlace mágico).",
    "list.title": "Planes",
    "list.new": "Nuevo plan",
    "list.loading": "Cargando…",
    "list.empty": "Aún no hay planes.",
    "list.createOne": "Crear uno",
    "list.loadFailed": "No se pudieron cargar los planes",
    "detail.loading": "Cargando…",
    "detail.notFound": "No encontrado",
    "detail.caseType": "Tipo:",
    "detail.status": "Estado:",
    "detail.priority": "Prioridad:",
    "detail.agency": "Organización propietaria:",
    "detail.caseNumber": "Código:",
    "detail.opened": "Plan padre:",
    "detail.subjects": "Etiquetas:",
    "detail.identifiers": "Identificadores:",
    "detail.keywords": "Palabras clave:",
    "detail.id": "ID:",
    "detail.edit": "Editar",
    "detail.checkDuplicates": "Comprobar duplicados",
    "detail.checking": "Comprobando…",
    "detail.checkFailed": "La comprobación falló",
    "detail.delete": "Eliminar",
    "detail.potentialDuplicates": "Posibles duplicados",
    "detail.noneAboveThreshold":
      "Ninguno por encima del umbral de coincidencia.",
    "new.title": "Nuevo plan",
    "new.create": "Crear",
    "edit.title": "Editar plan",
    "edit.loading": "Cargando…",
    "edit.notFound": "No encontrado",
    "edit.saveChanges": "Guardar cambios",
    "form.title": "Nombre",
    "form.caseType": "Tipo",
    "form.status": "Estado",
    "form.priority": "Prioridad",
    "form.caseNumber": "Código",
    "form.openedDate": "Plan padre (pid)",
    "form.agencyId": "ID de la organización propietaria",
    "form.agencyName": "Nombre de la organización propietaria",
    "form.alternateTitles": "Títulos alternativos",
    "form.subjects": "Etiquetas",
    "form.keywords": "Palabras clave",
    "form.sameAs": "URL de igual que",
    "form.languages": "Idioma",
    "form.commaSeparated": "(separados por comas)",
    "form.commaSeparatedIso": "(una etiqueta de idioma, como en o es)",
    "form.identifiers": "Identificadores",
    "form.valuePlaceholder": "valor",
    "form.remove": "Eliminar",
    "form.addIdentifier": "+ Añadir identificador",
    "form.empty": "—",
    "form.save": "Guardar",
    "form.saving": "Guardando…",
    "form.titleRequired": "El nombre es obligatorio.",
    "form.saveFailed": "Error al guardar",
    "form.sessionEnded":
      "Su sesión ha caducado. Lo que escribió sigue aquí: inicie sesión de nuevo en una pestaña nueva y luego guarde.",
    "form.signInNewTab": "Iniciar sesión de nuevo (abre una pestaña nueva)",
    "form.leaveUnsaved":
      "Tiene cambios sin guardar. ¿Salir de esta página de todos modos?",
    // PPM catalogue views (added 2026-07-18)
    "ppm.nav.dashboard": "Panel",
    "ppm.nav.proposals": "Propuestas",
    "ppm.nav.ideas": "Ideas",
    "ppm.nav.scenarios": "Escenarios",
    "ppm.nav.objectives": "Objetivos",
    "ppm.nav.capacity": "Capacidad",
    "ppm.nav.reports": "Informes",
    "ppm.common.loadFailed": "error al cargar",
    "ppm.common.actionFailed": "error en la acción",
    "ppm.common.loading": "Cargando…",
    "ppm.common.asOf": "a fecha de",
    "ppm.common.governance": "Gobernanza",
    "ppm.common.schedule": "Cronograma",
    "ppm.dashboard.title": "Panel de cartera",
    "ppm.dashboard.workItems": "elementos de trabajo",
    "ppm.dashboard.openProposals": "propuestas abiertas",
    "ppm.dashboard.materializedRisks": "riesgos materializados",
    "ppm.dashboard.exposure": "exposición a riesgos abiertos",
    "ppm.dashboard.violations": "violaciones de cronograma",
    "ppm.dashboard.overAllocated": "personas sobreasignadas",
    "ppm.dashboard.collection": "Colección",
    "ppm.dashboard.total": "Total",
    "ppm.dashboard.red": "Rojo",
    "ppm.dashboard.amber": "Ámbar",
    "ppm.dashboard.green": "Verde",
    "ppm.dashboard.stages": "Etapas",
    "ppm.proposals.title": "Entrada de trabajo",
    "ppm.proposals.formTitle": "Título de la propuesta",
    "ppm.proposals.formSummary": "Resumen",
    "ppm.proposals.requested": "Solicitado (unidades mayores)",
    "ppm.proposals.open": "Abrir propuesta",
    "ppm.proposals.filter": "Filtro:",
    "ppm.proposals.allOpen": "todas abiertas",
    "ppm.proposals.duplicates": "¿duplicados?",
    "ppm.proposals.noDuplicates": "No se encontró demanda duplicada.",
    "ppm.proposals.workItem": "elemento de trabajo",
    "ppm.ideas.title": "Ideas",
    "ppm.ideas.formTitle": "Título de la idea",
    "ppm.ideas.formPitch": "Propuesta breve",
    "ppm.ideas.capture": "Capturar",
    "ppm.ideas.convertTarget": "Destino de conversión:",
    "ppm.ideas.toProposal": "A propuesta",
    "ppm.ideas.dismiss": "Descartar",
    "ppm.ideas.empty": "No hay ideas abiertas — capture una arriba.",
    "ppm.scenarios.title": "Planificación de escenarios",
    "ppm.scenarios.name": "Nombre del escenario",
    "ppm.scenarios.cap": "Tope presupuestario (mayor)",
    "ppm.scenarios.create": "Crear",
    "ppm.scenarios.evaluate": "Evaluar",
    "ppm.scenarios.commit": "Confirmar",
    "ppm.scenarios.feasible": "viable",
    "ppm.scenarios.exposure": "exposición",
    "ppm.scenarios.alignment": "alineación",
    "ppm.objectives.title": "Objetivos (OKRs)",
    "ppm.objectives.formTitle": "Título del objetivo",
    "ppm.objectives.register": "Registrar",
    "ppm.objectives.alignment": "Alineación",
    "ppm.objectives.totalWeight": "peso total",
    "ppm.objectives.mapHint":
      "Vincule elementos a objetivos desde el panel de gobernanza de cada elemento.",
    "ppm.capacity.title": "Capacidad de recursos",
    "ppm.capacity.person": "Persona",
    "ppm.capacity.allocated": "Asignado",
    "ppm.capacity.load": "Carga",
    "ppm.capacity.apply": "Aplicar",
    "ppm.capacity.empty":
      "Aún no hay asignaciones — añádalas en el panel de gobernanza de un elemento.",
    "ppm.reports.title": "Informes",
    "ppm.reports.name": "Nombre del informe",
    "ppm.reports.save": "Guardar",
    "ppm.reports.run": "Ejecutar",
    "ppm.reports.rows": "filas",
    "ppm.gov.title": "Gobernanza",
    "ppm.gov.backToItem": "← volver al elemento de trabajo",
    "ppm.gov.gates": "Recorrido de fases",
    "ppm.gov.recordDecision": "Registrar decisión",
    "ppm.gov.journeyComplete": "Recorrido de fases completado.",
    "ppm.gov.risks": "Riesgos",
    "ppm.gov.raise": "Registrar",
    "ppm.gov.escalate": "escalar",
    "ppm.gov.budget": "Presupuesto",
    "ppm.gov.addLine": "Añadir línea",
    "ppm.gov.benefits": "Beneficios",
    "ppm.gov.declare": "Declarar",
    "ppm.gov.realize": "materializar",
    "ppm.gov.objectives": "Objetivos",
    "ppm.gov.map": "Vincular",
    "ppm.gov.noMappings": "Aún no hay vínculos con objetivos.",
    "ppm.gov.milestones": "Hitos",
    "ppm.gov.add": "Añadir",
    "ppm.gov.complete": "completar",
    "ppm.gov.overdue": "vencido",
    "ppm.gov.done": "hecho",
    "ppm.gov.allocations": "Asignaciones",
    "ppm.gov.allocate": "Asignar",
    "ppm.schedule.title": "Cronograma de la cartera",
    "ppm.schedule.dependencies": "Dependencias",
    "ppm.schedule.undated": "sin fechas",
    "ppm.schedule.critical": "crítico",
    "ppm.schedule.portfoliosOnly":
      "Los cronogramas se trazan por cartera paraguas.",
    "auth.signin": "Iniciar sesión",
    "auth.signout": "Cerrar sesión",
    "share.email": "Enviar enlace por correo",
    "share.linkedin": "Compartir en LinkedIn",
    "share.reddit": "Compartir en Reddit",
    "share.bluesky": "Compartir en Bluesky",
    "share.mastodon": "Compartir en Mastodon",
    "splash.hero.secondary": "Descubre qué incluye",
    "splash.benefits.title": "Por qué la eligen los equipos",
    "splash.features.title": "Qué puedes hacer",
    "splash.trust.title": "Diseñado para la confianza",
    "splash.trust.1.title": "Acceso sin contraseña",
    "splash.trust.1.body":
      "Un enlace mágico enviado a tu correo: sin contraseñas que filtrar ni reutilizar.",
    "splash.trust.2.title": "Permisos basados en atributos",
    "splash.trust.2.body":
      "Reglas detalladas deciden quién puede leer, escribir, fusionar o eliminar.",
    "splash.trust.3.title": "Auditoría a prueba de manipulación",
    "splash.trust.3.body":
      "Un historial de solo anexado registra cada cambio y quién lo hizo.",
    "splash.trust.4.title": "Controles de privacidad",
    "splash.trust.4.body":
      "Los datos sensibles se ocultan salvo que tengas derecho a verlos.",
    "splash.trust.5.title": "Estándares abiertos",
    "splash.trust.5.body":
      "REST con OpenAPI y HL7 FHIR donde lo necesitan los sistemas de salud.",
    "splash.trust.6.title": "Habla tu idioma",
    "splash.trust.6.body":
      "Alemán, árabe, chino, español, francés, galés, hindi e inglés.",
    "splash.cta.title": "¿Listo para empezar?",
    "splash.cta.body":
      "Inicia sesión con un enlace mágico enviado a tu correo. No necesitas contraseña.",
    "splash.hero.title": "Todos los planes, una vista conectada",
    "splash.hero.subtitle":
      "Gestiona carteras, proyectos y productos en un único árbol recursivo de planes, desde la primera idea hasta la entrega, con gobernanza, cronogramas y auditoría integrados.",
    "splash.benefits.1.title": "Un solo árbol de planes",
    "splash.benefits.1.body":
      "Cualquier plan puede contener a otro, desde una cartera entera hasta una sola tarea.",
    "splash.benefits.2.title": "Salud de un vistazo",
    "splash.benefits.2.body":
      "Los paneles resumen la etapa, el riesgo y el presupuesto de todos los planes.",
    "splash.benefits.3.title": "Menos planes duplicados",
    "splash.benefits.3.body":
      "La coincidencia señala un posible plan duplicado al crearlo, y la fusión conserva uno.",
    "splash.benefits.4.title": "Decisiones con evidencia",
    "splash.benefits.4.body":
      "Las vistas ejecutiva, financiera y tecnológica muestran lo que requiere atención ahora.",
    "splash.benefits.5.title": "Trabajo que fluye",
    "splash.benefits.5.body":
      "Los tableros Kanban y los gráficos de avance muestran el progreso real, no un estado ilusorio.",
    "splash.benefits.6.title": "De la idea a la entrega",
    "splash.benefits.6.body":
      "Las ideas se convierten en propuestas y luego en planes, mediante un flujo visible para todos.",
    "splash.features.1.title": "Planes recursivos",
    "splash.features.1.body":
      "Una etiqueta de tipo opcional y un vínculo al plan padre, con resúmenes en cada nivel.",
    "splash.features.2.title": "Tableros de tareas",
    "splash.features.2.body":
      "Un tablero Kanban, sprints y un gráfico de avance honesto para cada plan.",
    "splash.features.3.title": "Gobernanza",
    "splash.features.3.body":
      "Puertas de etapa, riesgos, partidas de presupuesto, beneficios e hitos en un solo panel.",
    "splash.features.4.title": "Cronograma y Gantt",
    "splash.features.4.body":
      "Planes hijos con fechas, dependencias y la ruta crítica en un diagrama de Gantt.",
    "splash.features.5.title": "Entrada y escenarios",
    "splash.features.5.body":
      "Recoge ideas, vota propuestas y compara carteras hipotéticas.",
    "splash.features.6.title": "Objetivos y capacidad",
    "splash.features.6.body":
      "Alinea los planes con los OKR y consulta la carga por persona, con la sobreasignación señalada.",
    "nav.tour": "Recorrido",
    "splash.hero.tour": "Haz el recorrido",
    "tour.head": "Haz el recorrido",
    "tour.toc": "En esta página",
    "tour.open": "Abrir esta pantalla",
    "tour.top": "Volver arriba",
    "tour.start.title": "Antes de empezar",
    "tour.start.summary":
      "Necesitas una cuenta para trabajar con datos reales. Iniciar sesión lleva menos de un minuto y no requiere contraseña.",
    "tour.start.step.1":
      "Elige Iniciar sesión arriba a la derecha e introduce tu correo electrónico.",
    "tour.start.step.2":
      "Abre el enlace mágico que te enviamos por correo. Funciona una sola vez y caduca pronto.",
    "tour.start.step.3":
      "Vuelves a la aplicación con la sesión iniciada, sin nada que recordar ni restablecer.",
    "tour.start.step.4":
      "Usa los botones junto a Iniciar sesión para cambiar el tema, el idioma y el tamaño del texto, o para compartir la página.",
    "tour.intro":
      "Un recorrido guiado por el registro de planes: cómo crear un plan, llevar su tablero de entrega, leer su flujo, convertir una idea en un plan y dirigirlo mediante la gobernanza.",
    "tour.s1.title": "Crear un plan",
    "tour.s1.summary":
      "Registra un plan con un nombre, una etiqueta de tipo opcional y un plan padre, para que quede dentro del árbol único de planes.",
    "tour.s1.step.1":
      "Abre Planes y elige Nuevo (o ve directamente al formulario de nuevo plan).",
    "tour.s1.step.2":
      "Rellena Nombre, que es obligatorio, elige opcionalmente Tipo, Estado y Prioridad, y añade un Código, la organización propietaria, etiquetas y palabras clave.",
    "tour.s1.step.3":
      "Indica el Plan padre (pid) para situar el plan dentro de otro plan y añade los identificadores que ya tengas.",
    "tour.s1.step.4":
      "Elige Crear. El plan se guarda y llegas a su página de detalle.",
    "tour.s2.title": "Encontrar un plan y gestionar duplicados",
    "tour.s2.summary":
      "Filtra la lista de planes, abre un registro y comprueba si repite otro plan antes de combinarlo.",
    "tour.s2.step.1":
      "En Planes, usa el filtro de la cuadrícula para acotar por Nombre y abre un plan para ver su Tipo, Estado, Código, organización propietaria, etiquetas e identificadores.",
    "tour.s2.step.2":
      "En la página de detalle elige Comprobar duplicados. Las posibles coincidencias aparecen en Posibles duplicados con su puntuación.",
    "tour.s2.step.3":
      "Abre el plan coincidente para comparar ambos y usa Editar para corregir cualquiera de los registros.",
    "tour.s2.step.4":
      "En Combinar, escribe el Id del plan superviviente y el Id del plan duplicado, elige Cargar vista previa y luego Combinar. El duplicado se elimina de forma lógica y aparece en Combinaciones recientes.",
    "tour.s3.title": "Llevar el tablero de entrega",
    "tour.s3.summary":
      "Cada plan tiene un tablero Kanban, con sprints y un burndown, para seguir sus tareas.",
    "tour.s3.step.1": "Abre un plan y elige Tablero.",
    "tour.s3.step.2":
      "Escribe el título de una nueva tarea, puntos de historia opcionales y un sprint, y elige Add task.",
    "tour.s3.step.3":
      "Arrastra una tarjeta entre Todo, In progress, In review, Done y Blocked. Cada arrastre se guarda como un cambio de estado.",
    "tour.s3.step.4":
      "En Sprints, escribe un nombre de sprint con fecha de inicio y fin y elige Add sprint. Selecciónalo para ver el burndown y usa las secciones de standup, notas de retrospectiva y velocidad.",
    "tour.s4.title": "Leer el flujo de un plan",
    "tour.s4.summary":
      "El análisis basado en el tiempo muestra en qué se va el tiempo de calendario de un plan, no solo lo ocupada que está la gente.",
    "tour.s4.step.1": "Abre un plan y elige Flow.",
    "tour.s4.step.2":
      "Lee primero los indicadores principales: Service level expectation, Flow efficiency, First pass yield y Work in progress.",
    "tour.s4.step.3":
      "Revisa Aging work in progress para ver los elementos que han esperado más de lo previsto, y después Blocked y Rework.",
    "tour.s4.step.4":
      "Usa la ventana de Cumulative flow, la clasificación de Constraints y las Distributions para ver qué frena la entrega. Nada aquí clasifica a personas concretas.",
    "tour.s5.title": "De la idea al plan",
    "tour.s5.summary":
      "Recoge una idea, deja que la gente vote y llévala, a través de una propuesta, hasta un plan real.",
    "tour.s5.step.1":
      "Abre Ideas y usa Capturar con un título de idea y una presentación. La gente vota con la flecha hacia arriba y las ideas más votadas van primero.",
    "tour.s5.step.2":
      "Elige un destino de conversión y pulsa A propuesta. Una idea que nadie va a atender puede descartarse.",
    "tour.s5.step.3":
      "Abre Propuestas (entrada de trabajo). Un borrador se envía, se revisa y se aprueba o se rechaza. Usa duplicates? para detectar demanda repetida.",
    "tour.s5.step.4":
      "Pulsa promote en una propuesta aprobada. Se convierte en un plan y el enlace del elemento de trabajo te lleva a él.",
    "tour.s6.title": "Dirigir un plan con la gobernanza",
    "tour.s6.summary":
      "Un solo panel reúne las fases, riesgos, presupuesto, beneficios, hitos y asignaciones de un plan.",
    "tour.s6.step.1": "Abre un plan y elige Gobernanza.",
    "tour.s6.step.2":
      "En Recorrido de fases, elige una decisión (approved, approved_with_conditions, hold o rejected) y Registrar decisión para pasar a la siguiente fase.",
    "tour.s6.step.3":
      "Plantea un nuevo riesgo y escálalo si crece. Añade líneas de presupuesto con categoría e importe previsto, declara beneficios y márcalos como realizados a medida que llegan.",
    "tour.s6.step.4":
      "Añade hitos, márcalos como completos y usa Allocate para dar capacidad a las personas. El enlace Cronograma dibuja las fechas y dependencias.",
    "signin.sso": "Iniciar sesión con SSO",
    "signin.oidc": "Iniciar sesión con {provider}",
    "signin.oidcError":
      "No se completó el inicio de sesión. Inténtelo de nuevo.",
    "signin.oidcDenied":
      "El inicio de sesión se canceló o su organización no lo permite.",
    "signin.oidcUnavailable":
      "No se puede acceder al servicio de inicio de sesión. Inténtelo más tarde.",
  },
  "fr-001": {
    // Merge page (/plans/merge)
    "nav.merge": "Fusionner",
    "merge.title": "Fusionner des plans",
    "merge.mainId": "Id du plan conservé",
    "merge.mainIdHint": "Le plan qui est conservé.",
    "merge.dupId": "Id du plan en double",
    "merge.dupIdHint": "Le plan intégré puis supprimé logiquement.",
    "merge.reason": "Motif",
    "merge.reasonHint": "Facultatif ; consigné dans l'historique des fusions.",
    "merge.reasonPlaceholder": "Doublon confirmé",
    "merge.loadPreview": "Charger l'aperçu",
    "merge.merging": "Fusion en cours…",
    "merge.merge": "Fusionner",
    "merge.bothIdsRequired": "Les deux id de plan sont requis.",
    "merge.mustDiffer":
      "Le plan conservé et le doublon doivent être différents.",
    "merge.preview": "Aperçu",
    "merge.main": "Plan conservé",
    "merge.duplicate": "Plan en double",
    "merge.completed": "Fusion terminée",
    "merge.viewMain": "Voir le plan conservé",
    "merge.recent": "Fusions récentes",
    "merge.recentEmpty": "Aucune fusion enregistrée pour l'instant.",
    "merge.mergedAt": "Fusionné le",
    "merge.actor": "Auteur",
    "merge.tooLong":
      "Ensemble, les deux plans contiennent plus que ce qu’un plan peut contenir, par exemple trop de mots-clés ou de noms alternatifs. Raccourcissez l’un d’eux, puis fusionnez à nouveau.",
    "merge.linked":
      "Les plans n’ont pas été fusionnés : d’autres plans sont liés au plan en double ou à ses tâches. Retirez d’abord ces liens, puis fusionnez à nouveau.",
    "merge.confirm":
      "Fusionner {dup} dans {main} ? Le doublon sera supprimé logiquement.",
    "ppm.nav.engineering": "Ingénierie",
    "ppm.nav.calendar": "Calendrier",
    "ppm.common.board": "Tableau",
    "ppm.nav.board": "Conseil",
    "ppm.nav.auditor": "Auditeur",
    "ppm.nav.compliance": "Conformité",
    "ppm.nav.risk": "Risque",
    "ppm.nav.security": "Sécurité",
    "ppm.nav.regulator": "Régulateur",
    "ppm.nav.executive": "Direction",
    "ppm.nav.financials": "Finances",
    "ppm.nav.technology": "Technologie",
    "ppm.nav.gantt": "Gantt",
    "brand.name": "Main X · Plans",
    "nav.toggle": "Basculer la navigation",
    "nav.cases": "Plans",
    "nav.newCase": "Nouveau plan",
    "chrome.language": "Langue",
    "nav.share": "Partager",
    "nav.text_size": "Taille du texte",
    "share.copy_link": "Copier le lien",
    "share.copied": "Lien copié",
    "share.copy_failed":
      "Impossible de copier — copiez-le depuis la barre d'adresse",
    "chrome.theme": "Thème",
    "chrome.theme_system": "Suivre cet appareil",
    "session.title": "Session",
    "session.tokenAttached": "Jeton attaché.",
    "session.clearToken": "Effacer le jeton",
    "session.noToken": "Aucun jeton.",
    "session.signIn": "Se connecter",
    "session.pasteToken": "Coller un jeton",
    "session.accessToken": "Jeton d'accès",
    "session.pastePlaceholder": "Coller le jeton d'accès",
    "session.useToken": "Utiliser le jeton",
    "session.hint":
      "Depuis l'authentication-service (connexion par lien magique).",
    "list.title": "Plans",
    "list.new": "Nouveau plan",
    "list.loading": "Chargement…",
    "list.empty": "Aucun plan pour le moment.",
    "list.createOne": "En créer un",
    "list.loadFailed": "Échec du chargement des plans",
    "detail.loading": "Chargement…",
    "detail.notFound": "Introuvable",
    "detail.caseType": "Type :",
    "detail.status": "Statut :",
    "detail.priority": "Priorité :",
    "detail.agency": "Organisation propriétaire :",
    "detail.caseNumber": "Code du plan :",
    "detail.opened": "Plan parent :",
    "detail.subjects": "Étiquettes :",
    "detail.identifiers": "Identifiants :",
    "detail.keywords": "Mots-clés :",
    "detail.id": "ID :",
    "detail.edit": "Modifier",
    "detail.checkDuplicates": "Vérifier les doublons",
    "detail.checking": "Vérification…",
    "detail.checkFailed": "Échec de la vérification",
    "detail.delete": "Supprimer",
    "detail.potentialDuplicates": "Doublons potentiels",
    "detail.noneAboveThreshold": "Aucun au-dessus du seuil de correspondance.",
    "new.title": "Nouveau plan",
    "new.create": "Créer",
    "edit.title": "Modifier le plan",
    "edit.loading": "Chargement…",
    "edit.notFound": "Introuvable",
    "edit.saveChanges": "Enregistrer les modifications",
    "form.title": "Nom",
    "form.caseType": "Type",
    "form.status": "Statut",
    "form.priority": "Priorité",
    "form.caseNumber": "Code du plan",
    "form.openedDate": "Plan parent (pid)",
    "form.agencyId": "ID de l'organisation propriétaire",
    "form.agencyName": "Nom de l'organisation propriétaire",
    "form.alternateTitles": "Titres alternatifs",
    "form.subjects": "Étiquettes",
    "form.keywords": "Mots-clés",
    "form.sameAs": "URL identiques à",
    "form.languages": "Langue",
    "form.commaSeparated": "(séparés par des virgules)",
    "form.commaSeparatedIso": "(une seule étiquette de langue, comme en ou fr)",
    "form.identifiers": "Identifiants",
    "form.valuePlaceholder": "valeur",
    "form.remove": "Supprimer",
    "form.addIdentifier": "+ Ajouter un identifiant",
    "form.empty": "—",
    "form.save": "Enregistrer",
    "form.saving": "Enregistrement…",
    "form.titleRequired": "Le nom est obligatoire.",
    "form.saveFailed": "Échec de l'enregistrement",
    "form.sessionEnded":
      "Votre session a expiré. Ce que vous avez saisi est toujours là : reconnectez-vous dans un nouvel onglet, puis enregistrez.",
    "form.signInNewTab": "Se reconnecter (ouvre un nouvel onglet)",
    "form.leaveUnsaved":
      "Vous avez des modifications non enregistrées. Quitter cette page quand même ?",
    // PPM catalogue views (added 2026-07-18)
    "ppm.nav.dashboard": "Tableau de bord",
    "ppm.nav.proposals": "Propositions",
    "ppm.nav.ideas": "Idées",
    "ppm.nav.scenarios": "Scénarios",
    "ppm.nav.objectives": "Objectifs",
    "ppm.nav.capacity": "Capacité",
    "ppm.nav.reports": "Rapports",
    "ppm.common.loadFailed": "échec du chargement",
    "ppm.common.actionFailed": "échec de l'action",
    "ppm.common.loading": "Chargement…",
    "ppm.common.asOf": "au",
    "ppm.common.governance": "Gouvernance",
    "ppm.common.schedule": "Calendrier",
    "ppm.dashboard.title": "Tableau de bord du portefeuille",
    "ppm.dashboard.workItems": "éléments de travail",
    "ppm.dashboard.openProposals": "propositions ouvertes",
    "ppm.dashboard.materializedRisks": "risques matérialisés",
    "ppm.dashboard.exposure": "exposition aux risques ouverts",
    "ppm.dashboard.violations": "violations de calendrier",
    "ppm.dashboard.overAllocated": "personnes surallouées",
    "ppm.dashboard.collection": "Collection",
    "ppm.dashboard.total": "Total",
    "ppm.dashboard.red": "Rouge",
    "ppm.dashboard.amber": "Ambre",
    "ppm.dashboard.green": "Vert",
    "ppm.dashboard.stages": "Étapes",
    "ppm.proposals.title": "Entrée de travaux",
    "ppm.proposals.formTitle": "Titre de la proposition",
    "ppm.proposals.formSummary": "Résumé",
    "ppm.proposals.requested": "Demandé (unités majeures)",
    "ppm.proposals.open": "Ouvrir la proposition",
    "ppm.proposals.filter": "Filtre :",
    "ppm.proposals.allOpen": "toutes ouvertes",
    "ppm.proposals.duplicates": "doublons ?",
    "ppm.proposals.noDuplicates": "Aucune demande en double trouvée.",
    "ppm.proposals.workItem": "élément de travail",
    "ppm.ideas.title": "Idées",
    "ppm.ideas.formTitle": "Titre de l'idée",
    "ppm.ideas.formPitch": "Argumentaire",
    "ppm.ideas.capture": "Consigner",
    "ppm.ideas.convertTarget": "Cible de conversion :",
    "ppm.ideas.toProposal": "En proposition",
    "ppm.ideas.dismiss": "Rejeter",
    "ppm.ideas.empty": "Aucune idée ouverte — consignez-en une ci-dessus.",
    "ppm.scenarios.title": "Planification de scénarios",
    "ppm.scenarios.name": "Nom du scénario",
    "ppm.scenarios.cap": "Plafond budgétaire (majeur)",
    "ppm.scenarios.create": "Créer",
    "ppm.scenarios.evaluate": "Évaluer",
    "ppm.scenarios.commit": "Engager",
    "ppm.scenarios.feasible": "réalisable",
    "ppm.scenarios.exposure": "exposition",
    "ppm.scenarios.alignment": "alignement",
    "ppm.objectives.title": "Objectifs (OKR)",
    "ppm.objectives.formTitle": "Titre de l'objectif",
    "ppm.objectives.register": "Enregistrer",
    "ppm.objectives.alignment": "Alignement",
    "ppm.objectives.totalWeight": "poids total",
    "ppm.objectives.mapHint":
      "Reliez les éléments aux objectifs depuis le panneau de gouvernance de chaque élément.",
    "ppm.capacity.title": "Capacité des ressources",
    "ppm.capacity.person": "Personne",
    "ppm.capacity.allocated": "Alloué",
    "ppm.capacity.load": "Charge",
    "ppm.capacity.apply": "Appliquer",
    "ppm.capacity.empty":
      "Aucune allocation — ajoutez-les dans le panneau de gouvernance d'un élément.",
    "ppm.reports.title": "Rapports",
    "ppm.reports.name": "Nom du rapport",
    "ppm.reports.save": "Enregistrer",
    "ppm.reports.run": "Exécuter",
    "ppm.reports.rows": "lignes",
    "ppm.gov.title": "Gouvernance",
    "ppm.gov.backToItem": "← retour à l'élément de travail",
    "ppm.gov.gates": "Parcours des jalons",
    "ppm.gov.recordDecision": "Enregistrer la décision",
    "ppm.gov.journeyComplete": "Parcours des jalons terminé.",
    "ppm.gov.risks": "Risques",
    "ppm.gov.raise": "Signaler",
    "ppm.gov.escalate": "escalader",
    "ppm.gov.budget": "Budget",
    "ppm.gov.addLine": "Ajouter une ligne",
    "ppm.gov.benefits": "Bénéfices",
    "ppm.gov.declare": "Déclarer",
    "ppm.gov.realize": "réaliser",
    "ppm.gov.objectives": "Objectifs",
    "ppm.gov.map": "Relier",
    "ppm.gov.noMappings": "Aucun lien d'objectif.",
    "ppm.gov.milestones": "Jalons",
    "ppm.gov.add": "Ajouter",
    "ppm.gov.complete": "terminer",
    "ppm.gov.overdue": "en retard",
    "ppm.gov.done": "fait",
    "ppm.gov.allocations": "Allocations",
    "ppm.gov.allocate": "Allouer",
    "ppm.schedule.title": "Calendrier du portefeuille",
    "ppm.schedule.dependencies": "Dépendances",
    "ppm.schedule.undated": "sans dates",
    "ppm.schedule.critical": "critique",
    "ppm.schedule.portfoliosOnly":
      "Les calendriers sont tracés par portefeuille parapluie.",
    "auth.signin": "Se connecter",
    "auth.signout": "Se déconnecter",
    "share.email": "Envoyer le lien par e-mail",
    "share.linkedin": "Partager sur LinkedIn",
    "share.reddit": "Partager sur Reddit",
    "share.bluesky": "Partager sur Bluesky",
    "share.mastodon": "Partager sur Mastodon",
    "splash.hero.secondary": "Découvrir le contenu",
    "splash.benefits.title": "Pourquoi les équipes la choisissent",
    "splash.features.title": "Ce que vous pouvez faire",
    "splash.trust.title": "Conçu pour la confiance",
    "splash.trust.1.title": "Connexion sans mot de passe",
    "splash.trust.1.body":
      "Un lien magique envoyé par e-mail : aucun mot de passe à divulguer ni à réutiliser.",
    "splash.trust.2.title": "Autorisations par attributs",
    "splash.trust.2.body":
      "Des règles fines déterminent qui peut lire, écrire, fusionner ou supprimer.",
    "splash.trust.3.title": "Piste d'audit inviolable",
    "splash.trust.3.body":
      "Un historique en ajout seul consigne chaque modification et son auteur.",
    "splash.trust.4.title": "Contrôles de confidentialité",
    "splash.trust.4.body":
      "Les données sensibles sont masquées, sauf droit d'accès.",
    "splash.trust.5.title": "Standards ouverts",
    "splash.trust.5.body":
      "REST avec OpenAPI, et HL7 FHIR là où les systèmes de santé en ont besoin.",
    "splash.trust.6.title": "Parle votre langue",
    "splash.trust.6.body":
      "Allemand, anglais, arabe, chinois, espagnol, français, gallois et hindi.",
    "splash.cta.title": "Prêt à commencer ?",
    "splash.cta.body":
      "Connectez-vous avec un lien magique envoyé par e-mail. Aucun mot de passe requis.",
    "splash.hero.title": "Tous les plans, une vue d'ensemble",
    "splash.hero.subtitle":
      "Gérez portefeuilles, projets et produits dans un seul arbre de plans récursif, de la première idée à la livraison, avec gouvernance, calendriers et piste d'audit intégrés.",
    "splash.benefits.1.title": "Un seul arbre de plans",
    "splash.benefits.1.body":
      "Tout plan peut en contenir un autre, d'un portefeuille entier jusqu'à une simple tâche.",
    "splash.benefits.2.title": "L'état de santé en un coup d'œil",
    "splash.benefits.2.body":
      "Les tableaux de bord consolident l'étape, le risque et le budget de tous les plans.",
    "splash.benefits.3.title": "Moins de plans en double",
    "splash.benefits.3.body":
      "Le rapprochement signale un plan probablement en double dès sa création, et la fusion n'en garde qu'un.",
    "splash.benefits.4.title": "Des décisions fondées sur des faits",
    "splash.benefits.4.body":
      "Les vues direction, finance et technologie montrent ce qui demande de l'attention maintenant.",
    "splash.benefits.5.title": "Un travail qui avance",
    "splash.benefits.5.body":
      "Les tableaux Kanban et les graphiques d'avancement montrent la progression réelle, pas un statut optimiste.",
    "splash.benefits.6.title": "De l'idée à la livraison",
    "splash.benefits.6.body":
      "Les idées deviennent des propositions, puis des plans, dans un circuit visible de tous.",
    "splash.features.1.title": "Plans récursifs",
    "splash.features.1.body":
      "Une étiquette de type facultative et un lien vers le plan parent, avec consolidation à chaque niveau.",
    "splash.features.2.title": "Tableaux de tâches",
    "splash.features.2.body":
      "Un tableau Kanban, des sprints et un graphique d'avancement fidèle pour chaque plan.",
    "splash.features.3.title": "Gouvernance",
    "splash.features.3.body":
      "Jalons de décision, risques, lignes budgétaires, bénéfices et étapes clés dans un même panneau.",
    "splash.features.4.title": "Calendrier et Gantt",
    "splash.features.4.body":
      "Plans enfants datés, dépendances et chemin critique sur un diagramme de Gantt.",
    "splash.features.5.title": "Demandes et scénarios",
    "splash.features.5.body":
      "Recueillez des idées, votez sur les propositions et comparez des portefeuilles hypothétiques.",
    "splash.features.6.title": "Objectifs et capacité",
    "splash.features.6.body":
      "Alignez les plans sur les OKR et voyez la charge par personne, avec les surallocations signalées.",
    "nav.tour": "Visite guidée",
    "splash.hero.tour": "Faire la visite guidée",
    "tour.head": "Faire la visite guidée",
    "tour.toc": "Sur cette page",
    "tour.open": "Ouvrir cet écran",
    "tour.top": "Retour en haut",
    "tour.start.title": "Avant de commencer",
    "tour.start.summary":
      "Un compte est nécessaire pour travailler avec des données réelles. La connexion prend moins d'une minute et n'exige aucun mot de passe.",
    "tour.start.step.1":
      "Choisissez Se connecter en haut à droite et saisissez votre adresse e-mail.",
    "tour.start.step.2":
      "Ouvrez le lien magique reçu par e-mail. Il ne fonctionne qu'une fois et expire vite.",
    "tour.start.step.3":
      "Vous revenez dans l'application connecté, sans rien à retenir ni à réinitialiser.",
    "tour.start.step.4":
      "Utilisez les boutons à côté de Se connecter pour changer le thème, la langue et la taille du texte, ou pour partager la page.",
    "tour.intro":
      "Une visite guidée du registre des plans : créer un plan, tenir son tableau de livraison, lire son flux, faire d'une idée un plan et le piloter par la gouvernance.",
    "tour.s1.title": "Créer un plan",
    "tour.s1.summary":
      "Enregistrez un plan avec un nom, une étiquette de type facultative et un parent, pour qu'il s'insère dans l'arbre unique des plans.",
    "tour.s1.step.1":
      "Ouvrez Plans et choisissez Nouveau (ou allez directement au formulaire de nouveau plan).",
    "tour.s1.step.2":
      "Renseignez Nom, obligatoire, puis choisissez éventuellement Type, Statut et Priorité, et ajoutez un Code, l'organisation propriétaire, des étiquettes et des mots-clés.",
    "tour.s1.step.3":
      "Indiquez le Plan parent (pid) pour placer le plan dans un autre plan, et ajoutez les identifiants que vous possédez déjà.",
    "tour.s1.step.4":
      "Choisissez Créer. Le plan est enregistré et vous arrivez sur sa page de détail.",
    "tour.s2.title": "Trouver un plan et traiter les doublons",
    "tour.s2.summary":
      "Filtrez la liste des plans, ouvrez une fiche et vérifiez si elle répète un autre plan avant de fusionner.",
    "tour.s2.step.1":
      "Dans Plans, utilisez le filtre de la grille pour restreindre par Nom, puis ouvrez un plan pour voir son Type, Statut, Code, organisation propriétaire, étiquettes et identifiants.",
    "tour.s2.step.2":
      "Sur la page de détail, choisissez Vérifier les doublons. Les correspondances probables apparaissent sous Doublons potentiels avec leur score.",
    "tour.s2.step.3":
      "Ouvrez le plan correspondant pour comparer les deux, puis utilisez Modifier pour corriger l'une ou l'autre fiche.",
    "tour.s2.step.4":
      "Dans Fusionner, saisissez l'Id du plan survivant et l'Id du plan doublon, choisissez Charger l'aperçu puis Fusionner. Le doublon est supprimé logiquement et figure sous Fusions récentes.",
    "tour.s3.title": "Tenir le tableau de livraison",
    "tour.s3.summary":
      "Chaque plan a un tableau Kanban, avec des sprints et un burndown, pour suivre ses tâches.",
    "tour.s3.step.1": "Ouvrez un plan et choisissez Tableau.",
    "tour.s3.step.2":
      "Saisissez le titre d'une nouvelle tâche, des points d'histoire facultatifs et un sprint, puis choisissez Add task.",
    "tour.s3.step.3":
      "Faites glisser une carte entre Todo, In progress, In review, Done et Blocked. Chaque déplacement est enregistré comme un changement de statut.",
    "tour.s3.step.4":
      "Sous Sprints, saisissez un nom de sprint avec ses dates de début et de fin et choisissez Add sprint. Sélectionnez-le pour voir le burndown, et utilisez les sections standup, notes de rétrospective et vélocité.",
    "tour.s4.title": "Lire le flux d'un plan",
    "tour.s4.summary":
      "L'analyse fondée sur le temps montre où passe le temps calendaire d'un plan, et pas seulement l'activité des équipes.",
    "tour.s4.step.1": "Ouvrez un plan et choisissez Flow.",
    "tour.s4.step.2":
      "Lisez d'abord les indicateurs clés : Service level expectation, Flow efficiency, First pass yield et Work in progress.",
    "tour.s4.step.3":
      "Consultez Aging work in progress pour les éléments qui attendent plus longtemps que prévu, puis Blocked et Rework.",
    "tour.s4.step.4":
      "Utilisez la fenêtre Cumulative flow, le classement Constraints et les Distributions pour voir ce qui ralentit la livraison. Rien ici ne classe des personnes.",
    "tour.s5.title": "De l'idée au plan",
    "tour.s5.summary":
      "Recueillez une idée, laissez chacun voter, puis faites-la passer par une proposition jusqu'à un vrai plan.",
    "tour.s5.step.1":
      "Ouvrez Idées et utilisez Consigner avec un titre d'idée et un argumentaire. On vote avec la flèche vers le haut, et les idées les plus votées passent en tête.",
    "tour.s5.step.2":
      "Choisissez une cible de conversion puis En proposition. Une idée que personne ne traitera peut être écartée.",
    "tour.s5.step.3":
      "Ouvrez Propositions (entrée de travaux). Un brouillon est soumis, examiné, puis approuvé ou rejeté. Utilisez duplicates? pour repérer une demande répétée.",
    "tour.s5.step.4":
      "Choisissez promote sur une proposition approuvée. Elle devient un plan, et le lien de l'élément de travail y mène.",
    "tour.s6.title": "Piloter un plan par la gouvernance",
    "tour.s6.summary":
      "Un seul panneau réunit les jalons de décision, risques, budget, bénéfices, étapes et affectations d'un plan.",
    "tour.s6.step.1": "Ouvrez un plan et choisissez Gouvernance.",
    "tour.s6.step.2":
      "Sous Parcours des jalons, choisissez une décision (approved, approved_with_conditions, hold ou rejected) puis Enregistrer la décision pour passer au jalon suivant.",
    "tour.s6.step.3":
      "Signalez un nouveau risque et escaladez-le s'il s'aggrave. Ajoutez des lignes de budget avec catégorie et montant prévu, déclarez des bénéfices, puis marquez-les réalisés à mesure.",
    "tour.s6.step.4":
      "Ajoutez des étapes, marquez-les terminées et utilisez Allocate pour donner de la capacité aux personnes. Le lien Calendrier dessine les dates et dépendances.",
    "signin.sso": "Se connecter avec SSO",
    "signin.oidc": "Se connecter avec {provider}",
    "signin.oidcError": "La connexion n’a pas abouti. Veuillez réessayer.",
    "signin.oidcDenied":
      "La connexion a été annulée ou n’est pas autorisée par votre organisation.",
    "signin.oidcUnavailable":
      "Le service de connexion est injoignable. Veuillez réessayer plus tard.",
  },
  "hi-001": {
    // Merge page (/plans/merge)
    "nav.merge": "विलय",
    "merge.title": "योजनाओं का विलय",
    "merge.mainId": "बची रहने वाली योजना की आईडी",
    "merge.mainIdHint": "वह योजना जो बनी रहेगी।",
    "merge.dupId": "डुप्लिकेट योजना की आईडी",
    "merge.dupIdHint": "वह योजना जो मिला दी जाएगी और सॉफ़्ट-डिलीट हो जाएगी।",
    "merge.reason": "कारण",
    "merge.reasonHint": "वैकल्पिक; विलय इतिहास में दर्ज होता है।",
    "merge.reasonPlaceholder": "पुष्ट डुप्लिकेट",
    "merge.loadPreview": "पूर्वावलोकन लोड करें",
    "merge.merging": "विलय हो रहा है…",
    "merge.merge": "विलय करें",
    "merge.bothIdsRequired": "दोनों योजना आईडी आवश्यक हैं।",
    "merge.mustDiffer": "बची रहने वाली योजना और डुप्लिकेट अलग-अलग होने चाहिए।",
    "merge.preview": "पूर्वावलोकन",
    "merge.main": "बची रहने वाली योजना",
    "merge.duplicate": "डुप्लिकेट योजना",
    "merge.completed": "विलय पूरा हुआ",
    "merge.viewMain": "बची रहने वाली योजना देखें",
    "merge.recent": "हाल के विलय",
    "merge.recentEmpty": "अभी तक कोई विलय दर्ज नहीं।",
    "merge.mergedAt": "विलय का समय",
    "merge.actor": "कर्ता",
    "merge.tooLong":
      "दोनों योजनाओं में मिलाकर एक योजना की अनुमत सीमा से अधिक सामग्री है, जैसे बहुत अधिक कीवर्ड या वैकल्पिक नाम। किसी एक को छोटा करें, फिर दोबारा मर्ज करें।",
    "merge.linked":
      "योजनाएँ मर्ज नहीं की गईं: अन्य योजनाएँ डुप्लिकेट योजना से या उसके कार्यों से जुड़ी हैं। पहले वे लिंक हटाएँ, फिर दोबारा मर्ज करें।",
    "merge.confirm":
      "क्या {dup} को {main} में मिलाना है? डुप्लिकेट सॉफ़्ट-डिलीट हो जाएगा।",
    "ppm.nav.engineering": "इंजीनियरिंग",
    "ppm.nav.calendar": "कैलेंडर",
    "ppm.common.board": "बोर्ड",
    "ppm.nav.board": "बोर्ड",
    "ppm.nav.auditor": "लेखा परीक्षक",
    "ppm.nav.compliance": "अनुपालन",
    "ppm.nav.risk": "जोखिम",
    "ppm.nav.security": "सुरक्षा",
    "ppm.nav.regulator": "नियामक",
    "ppm.nav.executive": "कार्यकारी",
    "ppm.nav.financials": "वित्त",
    "ppm.nav.technology": "प्रौद्योगिकी",
    "ppm.nav.gantt": "गैंट",
    "brand.name": "Main X · योजनाएँ",
    "nav.toggle": "नेविगेशन टॉगल करें",
    "nav.cases": "योजनाएँ",
    "nav.newCase": "नई योजना",
    "chrome.language": "भाषा",
    "nav.share": "साझा करें",
    "nav.text_size": "टेक्स्ट का आकार",
    "share.copy_link": "लिंक कॉपी करें",
    "share.copied": "लिंक कॉपी हो गया",
    "share.copy_failed": "कॉपी नहीं हो सका — इसे एड्रेस बार से कॉपी करें",
    "chrome.theme": "थीम",
    "chrome.theme_system": "इस डिवाइस का अनुसरण करें",
    "session.title": "सत्र",
    "session.tokenAttached": "टोकन संलग्न।",
    "session.clearToken": "टोकन साफ़ करें",
    "session.noToken": "कोई टोकन नहीं।",
    "session.signIn": "साइन इन करें",
    "session.pasteToken": "टोकन चिपकाएँ",
    "session.accessToken": "एक्सेस टोकन",
    "session.pastePlaceholder": "एक्सेस टोकन चिपकाएँ",
    "session.useToken": "टोकन उपयोग करें",
    "session.hint": "authentication-service से (मैजिक-लिंक साइन-इन)।",
    "list.title": "योजनाएँ",
    "list.new": "नई योजना",
    "list.loading": "लोड हो रहा है…",
    "list.empty": "अभी कोई योजना नहीं है।",
    "list.createOne": "एक बनाएँ",
    "list.loadFailed": "योजनाएँ लोड नहीं हो सकीं",
    "detail.loading": "लोड हो रहा है…",
    "detail.notFound": "नहीं मिला",
    "detail.caseType": "प्रकार:",
    "detail.status": "स्थिति:",
    "detail.priority": "प्राथमिकता:",
    "detail.agency": "स्वामी संगठन:",
    "detail.caseNumber": "कोड:",
    "detail.opened": "मूल योजना:",
    "detail.subjects": "टैग:",
    "detail.identifiers": "पहचानकर्ता:",
    "detail.keywords": "मुख्य शब्द:",
    "detail.id": "ID:",
    "detail.edit": "संपादित करें",
    "detail.checkDuplicates": "डुप्लिकेट जाँचें",
    "detail.checking": "जाँच हो रही है…",
    "detail.checkFailed": "जाँच विफल",
    "detail.delete": "हटाएँ",
    "detail.potentialDuplicates": "संभावित डुप्लिकेट",
    "detail.noneAboveThreshold": "मिलान सीमा से ऊपर कोई नहीं।",
    "new.title": "नई योजना",
    "new.create": "बनाएँ",
    "edit.title": "योजना संपादित करें",
    "edit.loading": "लोड हो रहा है…",
    "edit.notFound": "नहीं मिला",
    "edit.saveChanges": "परिवर्तन सहेजें",
    "form.title": "नाम",
    "form.caseType": "प्रकार",
    "form.status": "स्थिति",
    "form.priority": "प्राथमिकता",
    "form.caseNumber": "कोड",
    "form.openedDate": "मूल योजना (pid)",
    "form.agencyId": "स्वामी संगठन की ID",
    "form.agencyName": "स्वामी संगठन का नाम",
    "form.alternateTitles": "वैकल्पिक शीर्षक",
    "form.subjects": "टैग",
    "form.keywords": "मुख्य शब्द",
    "form.sameAs": "समान-रूप URLs",
    "form.languages": "भाषा",
    "form.commaSeparated": "(अल्पविराम से अलग)",
    "form.commaSeparatedIso": "(एक भाषा टैग, जैसे en या hi)",
    "form.identifiers": "पहचानकर्ता",
    "form.valuePlaceholder": "मान",
    "form.remove": "हटाएँ",
    "form.addIdentifier": "+ पहचानकर्ता जोड़ें",
    "form.empty": "—",
    "form.save": "सहेजें",
    "form.saving": "सहेजा जा रहा है…",
    "form.titleRequired": "नाम आवश्यक है।",
    "form.saveFailed": "सहेजना विफल",
    "form.sessionEnded":
      "आपका सत्र समाप्त हो गया है। आपने जो लिखा वह अभी भी यहाँ है: नए टैब में फिर से साइन इन करें, फिर सहेजें।",
    "form.signInNewTab": "फिर से साइन इन करें (नया टैब खुलता है)",
    "form.leaveUnsaved": "आपके कुछ बदलाव सहेजे नहीं गए हैं। फिर भी यह पेज छोड़ें?",
    // PPM catalogue views (added 2026-07-18)
    "ppm.nav.dashboard": "डैशबोर्ड",
    "ppm.nav.proposals": "प्रस्ताव",
    "ppm.nav.ideas": "विचार",
    "ppm.nav.scenarios": "परिदृश्य",
    "ppm.nav.objectives": "उद्देश्य",
    "ppm.nav.capacity": "क्षमता",
    "ppm.nav.reports": "रिपोर्टें",
    "ppm.common.loadFailed": "लोड विफल",
    "ppm.common.actionFailed": "कार्रवाई विफल",
    "ppm.common.loading": "लोड हो रहा है…",
    "ppm.common.asOf": "तक की स्थिति",
    "ppm.common.governance": "शासन",
    "ppm.common.schedule": "समय-सारणी",
    "ppm.dashboard.title": "पोर्टफोलियो डैशबोर्ड",
    "ppm.dashboard.workItems": "कार्य मद",
    "ppm.dashboard.openProposals": "खुले प्रस्ताव",
    "ppm.dashboard.materializedRisks": "साकार जोखिम",
    "ppm.dashboard.exposure": "खुला जोखिम एक्सपोज़र",
    "ppm.dashboard.violations": "समय-सारणी उल्लंघन",
    "ppm.dashboard.overAllocated": "अधिक आवंटित लोग",
    "ppm.dashboard.collection": "संग्रह",
    "ppm.dashboard.total": "कुल",
    "ppm.dashboard.red": "लाल",
    "ppm.dashboard.amber": "पीला",
    "ppm.dashboard.green": "हरा",
    "ppm.dashboard.stages": "चरण",
    "ppm.proposals.title": "कार्य प्रवेश",
    "ppm.proposals.formTitle": "प्रस्ताव शीर्षक",
    "ppm.proposals.formSummary": "सारांश",
    "ppm.proposals.requested": "अनुरोधित (मुख्य इकाइयाँ)",
    "ppm.proposals.open": "प्रस्ताव खोलें",
    "ppm.proposals.filter": "फ़िल्टर:",
    "ppm.proposals.allOpen": "सभी खुले",
    "ppm.proposals.duplicates": "डुप्लिकेट?",
    "ppm.proposals.noDuplicates": "कोई डुप्लिकेट माँग नहीं मिली।",
    "ppm.proposals.workItem": "कार्य मद",
    "ppm.ideas.title": "विचार",
    "ppm.ideas.formTitle": "विचार शीर्षक",
    "ppm.ideas.formPitch": "संक्षिप्त प्रस्ताव",
    "ppm.ideas.capture": "दर्ज करें",
    "ppm.ideas.convertTarget": "रूपांतरण लक्ष्य:",
    "ppm.ideas.toProposal": "प्रस्ताव में",
    "ppm.ideas.dismiss": "खारिज करें",
    "ppm.ideas.empty": "कोई खुला विचार नहीं — ऊपर दर्ज करें।",
    "ppm.scenarios.title": "परिदृश्य नियोजन",
    "ppm.scenarios.name": "परिदृश्य नाम",
    "ppm.scenarios.cap": "बजट सीमा (मुख्य)",
    "ppm.scenarios.create": "बनाएँ",
    "ppm.scenarios.evaluate": "मूल्यांकन",
    "ppm.scenarios.commit": "प्रतिबद्ध",
    "ppm.scenarios.feasible": "व्यवहार्य",
    "ppm.scenarios.exposure": "जोखिम",
    "ppm.scenarios.alignment": "संरेखण",
    "ppm.objectives.title": "उद्देश्य (OKR)",
    "ppm.objectives.formTitle": "उद्देश्य शीर्षक",
    "ppm.objectives.register": "पंजीकृत करें",
    "ppm.objectives.alignment": "संरेखण",
    "ppm.objectives.totalWeight": "कुल भार",
    "ppm.objectives.mapHint": "प्रत्येक मद के शासन पैनल से मदों को उद्देश्यों से जोड़ें।",
    "ppm.capacity.title": "संसाधन क्षमता",
    "ppm.capacity.person": "व्यक्ति",
    "ppm.capacity.allocated": "आवंटित",
    "ppm.capacity.load": "भार",
    "ppm.capacity.apply": "लागू करें",
    "ppm.capacity.empty": "अभी कोई आवंटन नहीं — किसी मद के शासन पैनल से जोड़ें।",
    "ppm.reports.title": "रिपोर्टें",
    "ppm.reports.name": "रिपोर्ट नाम",
    "ppm.reports.save": "सहेजें",
    "ppm.reports.run": "चलाएँ",
    "ppm.reports.rows": "पंक्तियाँ",
    "ppm.gov.title": "शासन",
    "ppm.gov.backToItem": "← कार्य मद पर वापस",
    "ppm.gov.gates": "गेट यात्रा",
    "ppm.gov.recordDecision": "निर्णय दर्ज करें",
    "ppm.gov.journeyComplete": "गेट यात्रा पूर्ण।",
    "ppm.gov.risks": "जोखिम",
    "ppm.gov.raise": "दर्ज करें",
    "ppm.gov.escalate": "आगे बढ़ाएँ",
    "ppm.gov.budget": "बजट",
    "ppm.gov.addLine": "पंक्ति जोड़ें",
    "ppm.gov.benefits": "लाभ",
    "ppm.gov.declare": "घोषित करें",
    "ppm.gov.realize": "साकार करें",
    "ppm.gov.objectives": "उद्देश्य",
    "ppm.gov.map": "जोड़ें",
    "ppm.gov.noMappings": "अभी कोई उद्देश्य लिंक नहीं।",
    "ppm.gov.milestones": "मील के पत्थर",
    "ppm.gov.add": "जोड़ें",
    "ppm.gov.complete": "पूर्ण करें",
    "ppm.gov.overdue": "विलंबित",
    "ppm.gov.done": "पूर्ण",
    "ppm.gov.allocations": "आवंटन",
    "ppm.gov.allocate": "आवंटित करें",
    "ppm.schedule.title": "पोर्टफोलियो समय-सारणी",
    "ppm.schedule.dependencies": "निर्भरताएँ",
    "ppm.schedule.undated": "तिथि रहित",
    "ppm.schedule.critical": "क्रांतिक",
    "ppm.schedule.portfoliosOnly": "समय-सारणियाँ प्रति छत्र पोर्टफोलियो बनती हैं।",
    "auth.signin": "साइन इन करें",
    "auth.signout": "साइन आउट करें",
    "share.email": "लिंक ईमेल करें",
    "share.linkedin": "LinkedIn पर साझा करें",
    "share.reddit": "Reddit पर साझा करें",
    "share.bluesky": "Bluesky पर साझा करें",
    "share.mastodon": "Mastodon पर साझा करें",
    "splash.hero.secondary": "अंदर क्या है, देखें",
    "splash.benefits.title": "टीमें इसे क्यों चुनती हैं",
    "splash.features.title": "आप क्या कर सकते हैं",
    "splash.trust.title": "भरोसे के लिए बनाया गया",
    "splash.trust.1.title": "बिना पासवर्ड साइन-इन",
    "splash.trust.1.body":
      "आपके ईमेल पर भेजा गया मैजिक लिंक: न लीक होने वाला, न दोबारा इस्तेमाल होने वाला पासवर्ड।",
    "splash.trust.2.title": "विशेषता-आधारित अनुमतियाँ",
    "splash.trust.2.body":
      "सूक्ष्म नियम तय करते हैं कि कौन पढ़, लिख, मर्ज या हटा सकता है।",
    "splash.trust.3.title": "छेड़छाड़-प्रमाण ऑडिट ट्रेल",
    "splash.trust.3.body":
      "केवल-जोड़ने वाला इतिहास हर बदलाव और उसे करने वाले को दर्ज करता है।",
    "splash.trust.4.title": "गोपनीयता नियंत्रण",
    "splash.trust.4.body":
      "संवेदनशील विवरण तब तक छिपे रहते हैं जब तक आपको उन्हें देखने का अधिकार न हो।",
    "splash.trust.5.title": "खुले मानक",
    "splash.trust.5.body":
      "OpenAPI के साथ REST, और जहाँ स्वास्थ्य प्रणालियों को ज़रूरत हो वहाँ HL7 FHIR।",
    "splash.trust.6.title": "आपकी भाषा में",
    "splash.trust.6.body": "अरबी, चीनी, जर्मन, अंग्रेज़ी, फ़्रेंच, हिन्दी, स्पेनिश और वेल्श।",
    "splash.cta.title": "शुरू करने के लिए तैयार हैं?",
    "splash.cta.body":
      "अपने ईमेल पर भेजे गए मैजिक लिंक से साइन इन करें। पासवर्ड की ज़रूरत नहीं।",
    "splash.hero.title": "हर योजना, एक जुड़ा हुआ दृश्य",
    "splash.hero.subtitle":
      "पोर्टफ़ोलियो, प्रोजेक्ट और उत्पादों को एक ही पुनरावर्ती योजना-वृक्ष में प्रबंधित करें, पहले विचार से लेकर डिलीवरी तक, शासन, समय-सारणी और ऑडिट ट्रेल के साथ।",
    "splash.benefits.1.title": "एक ही योजना-वृक्ष",
    "splash.benefits.1.body":
      "हर योजना किसी भी दूसरी योजना को समेट सकती है, पूरे पोर्टफ़ोलियो से लेकर एक अकेले कार्य तक।",
    "splash.benefits.2.title": "एक नज़र में स्थिति",
    "splash.benefits.2.body":
      "डैशबोर्ड सभी योजनाओं के चरण, जोखिम और बजट की स्थिति को एक साथ दिखाते हैं।",
    "splash.benefits.3.title": "कम डुप्लिकेट योजनाएँ",
    "splash.benefits.3.body":
      "बनते समय मैचिंग संभावित डुप्लिकेट योजना को चिह्नित करती है, और मर्ज एक ही रखता है।",
    "splash.benefits.4.title": "प्रमाण के साथ निर्णय",
    "splash.benefits.4.body":
      "कार्यकारी, वित्त और प्रौद्योगिकी दृश्य दिखाते हैं कि अभी किस पर ध्यान चाहिए।",
    "splash.benefits.5.title": "सुचारु कार्य-प्रवाह",
    "splash.benefits.5.body":
      "कानबन बोर्ड और बर्नडाउन चार्ट असली प्रगति दिखाते हैं, आशा भरी स्थिति नहीं।",
    "splash.benefits.6.title": "विचार से डिलीवरी तक",
    "splash.benefits.6.body":
      "विचार प्रस्ताव बनते हैं, फिर योजनाएँ, एक ऐसी प्रक्रिया से जिसे सब देख सकते हैं।",
    "splash.features.1.title": "पुनरावर्ती योजनाएँ",
    "splash.features.1.body":
      "वैकल्पिक प्रकार-लेबल और मूल योजना से लिंक, हर स्तर पर सारांश के साथ।",
    "splash.features.2.title": "कार्य बोर्ड",
    "splash.features.2.body":
      "हर योजना के लिए कानबन बोर्ड, स्प्रिंट और ईमानदार बर्नडाउन चार्ट।",
    "splash.features.3.title": "शासन",
    "splash.features.3.body":
      "चरण-द्वार, जोखिम, बजट मदें, लाभ और मील के पत्थर, सब एक ही पैनल में।",
    "splash.features.4.title": "समय-सारणी और गैन्ट",
    "splash.features.4.body":
      "गैन्ट चार्ट पर तिथियुक्त उप-योजनाएँ, निर्भरताएँ और क्रिटिकल पाथ।",
    "splash.features.5.title": "अनुरोध और परिदृश्य",
    "splash.features.5.body":
      'विचार जुटाएँ, प्रस्तावों पर वोट दें और "क्या हो अगर" पोर्टफ़ोलियो की तुलना करें।',
    "splash.features.6.title": "उद्देश्य और क्षमता",
    "splash.features.6.body":
      "योजनाओं को OKR से जोड़ें और हर व्यक्ति का कार्यभार देखें, अधिक आवंटन चिह्नित रहता है।",
    "nav.tour": "टूर",
    "splash.hero.tour": "टूर देखें",
    "tour.head": "टूर देखें",
    "tour.toc": "इस पृष्ठ पर",
    "tour.open": "यह स्क्रीन खोलें",
    "tour.top": "ऊपर लौटें",
    "tour.start.title": "शुरू करने से पहले",
    "tour.start.summary":
      "वास्तविक डेटा के साथ काम करने के लिए खाता चाहिए। साइन इन में एक मिनट से कम लगता है और पासवर्ड की ज़रूरत नहीं।",
    "tour.start.step.1": "ऊपर दाईं ओर साइन इन चुनें और अपना ईमेल पता दर्ज करें।",
    "tour.start.step.2":
      "हमारे भेजे मैजिक लिंक को खोलें। यह एक ही बार काम करता है और जल्दी समाप्त हो जाता है।",
    "tour.start.step.3":
      "आप साइन इन होकर ऐप में लौटते हैं, न कुछ याद रखना, न रीसेट करना।",
    "tour.start.step.4":
      "थीम, भाषा और टेक्स्ट का आकार बदलने या पृष्ठ साझा करने के लिए साइन इन के पास के बटन इस्तेमाल करें।",
    "tour.intro":
      "योजना रजिस्ट्री का निर्देशित परिचय: योजना कैसे बनाएँ, उसका डिलीवरी बोर्ड कैसे चलाएँ, उसका प्रवाह कैसे पढ़ें, किसी विचार को योजना तक कैसे पहुँचाएँ और शासन के ज़रिए उसे कैसे संचालित करें।",
    "tour.s1.title": "योजना बनाना",
    "tour.s1.summary":
      "नाम, वैकल्पिक प्रकार लेबल और पैरेंट के साथ योजना दर्ज करें, ताकि वह एकल योजना वृक्ष में बैठ जाए।",
    "tour.s1.step.1": "योजनाएँ खोलें और नया चुनें (या सीधे नई योजना के फ़ॉर्म पर जाएँ)।",
    "tour.s1.step.2":
      "नाम भरें, जो अनिवार्य है, फिर वैकल्पिक रूप से प्रकार, स्थिति और प्राथमिकता चुनें, और कोड, स्वामी संगठन, टैग और कीवर्ड जोड़ें।",
    "tour.s1.step.3":
      "योजना को किसी दूसरी योजना के भीतर रखने के लिए पैरेंट पोर्टफ़ोलियो (pid) सेट करें, और आपके पास जो पहचानकर्ता हैं उन्हें जोड़ें।",
    "tour.s1.step.4":
      "बनाएँ चुनें। योजना सहेज ली जाती है और आप उसके विवरण पृष्ठ पर पहुँचते हैं।",
    "tour.s2.title": "योजना खोजना और डुप्लिकेट सँभालना",
    "tour.s2.summary":
      "योजना सूची फ़िल्टर करें, रिकॉर्ड खोलें, और मर्ज करने से पहले जाँचें कि वह किसी अन्य योजना को दोहराता तो नहीं।",
    "tour.s2.step.1":
      "योजनाएँ में ग्रिड फ़िल्टर से नाम के आधार पर सूची छाँटें, फिर किसी योजना को खोलकर उसका प्रकार, स्थिति, कोड, स्वामी संगठन, टैग और पहचानकर्ता देखें।",
    "tour.s2.step.2":
      "विवरण पृष्ठ पर डुप्लिकेट जाँचें चुनें। संभावित मिलान स्कोर के साथ संभावित डुप्लिकेट के अंतर्गत दिखते हैं।",
    "tour.s2.step.3":
      "दोनों की तुलना के लिए मिलती-जुलती योजना खोलें, फिर किसी भी रिकॉर्ड को सुधारने के लिए संपादित करें का उपयोग करें।",
    "tour.s2.step.4":
      "विलय में शेष रहने वाली योजना की id और डुप्लिकेट योजना की id दर्ज करें, पूर्वावलोकन लोड करें चुनें, फिर विलय। डुप्लिकेट सॉफ़्ट-डिलीट हो जाता है और हाल के विलय में सूचीबद्ध होता है।",
    "tour.s3.title": "डिलीवरी बोर्ड चलाना",
    "tour.s3.summary":
      "हर योजना में उसके कार्यों को ट्रैक करने के लिए स्प्रिंट और बर्नडाउन के साथ एक कानबन बोर्ड होता है।",
    "tour.s3.step.1": "कोई योजना खोलें और बोर्ड चुनें।",
    "tour.s3.step.2":
      "नए कार्य का शीर्षक, वैकल्पिक स्टोरी पॉइंट और स्प्रिंट दर्ज करें, फिर Add task चुनें।",
    "tour.s3.step.3":
      "कार्ड को Todo, In progress, In review, Done और Blocked के बीच खींचें। हर खिंचाव स्थिति-परिवर्तन के रूप में सहेजा जाता है।",
    "tour.s3.step.4":
      "Sprints के अंतर्गत आरंभ और समाप्ति तिथि के साथ स्प्रिंट का नाम दर्ज करें और Add sprint चुनें। बर्नडाउन देखने के लिए उसे चुनें, और स्टैंडअप, रेट्रो नोट्स और वेलॉसिटी अनुभाग इस्तेमाल करें।",
    "tour.s4.title": "योजना का प्रवाह पढ़ना",
    "tour.s4.summary":
      "समय-आधारित विश्लेषण दिखाता है कि योजना का कैलेंडर समय कहाँ जाता है, सिर्फ़ यह नहीं कि लोग कितने व्यस्त हैं।",
    "tour.s4.step.1": "कोई योजना खोलें और Flow चुनें।",
    "tour.s4.step.2":
      "पहले मुख्य टाइलें पढ़ें: Service level expectation, Flow efficiency, First pass yield और Work in progress।",
    "tour.s4.step.3":
      "Aging work in progress में उन मदों को देखें जो अपेक्षा से अधिक प्रतीक्षा में रहीं, फिर Blocked और Rework देखें।",
    "tour.s4.step.4":
      "डिलीवरी को क्या धीमा कर रहा है यह देखने के लिए Cumulative flow विंडो, Constraints रैंकिंग और Distributions का उपयोग करें। यहाँ कुछ भी व्यक्तियों को रैंक नहीं करता।",
    "tour.s5.title": "विचार से योजना तक",
    "tour.s5.summary":
      "कोई विचार दर्ज करें, लोगों को वोट देने दें, फिर उसे प्रस्ताव से होते हुए असली योजना तक ले जाएँ।",
    "tour.s5.step.1":
      "विचार खोलें और विचार का शीर्षक तथा पिच के साथ दर्ज करें का उपयोग करें। लोग ऊपर के तीर से वोट देते हैं, और सबसे अधिक वोट वाले विचार पहले आते हैं।",
    "tour.s5.step.2":
      "रूपांतरण लक्ष्य चुनें और प्रस्ताव में चुनें। जिस विचार पर कोई काम नहीं करेगा उसे ख़ारिज किया जा सकता है।",
    "tour.s5.step.3":
      "प्रस्ताव (कार्य प्रवेश) खोलें। मसौदा जमा होता है, फिर समीक्षा होती है, फिर स्वीकृत या अस्वीकृत। दोहराई गई माँग जाँचने के लिए duplicates? इस्तेमाल करें।",
    "tour.s5.step.4":
      "स्वीकृत प्रस्ताव पर promote चुनें। वह योजना बन जाता है, और कार्य-मद का लिंक आपको उस तक ले जाता है।",
    "tour.s6.title": "शासन से योजना का संचालन",
    "tour.s6.summary":
      "एक ही पैनल में योजना के गेट, जोखिम, बजट, लाभ, मील के पत्थर और आवंटन होते हैं।",
    "tour.s6.step.1": "कोई योजना खोलें और शासन चुनें।",
    "tour.s6.step.2":
      "गेट यात्रा में निर्णय चुनें (approved, approved_with_conditions, hold या rejected) और अगले गेट पर जाने के लिए निर्णय दर्ज करें चुनें।",
    "tour.s6.step.3":
      "नया जोखिम उठाएँ और बढ़ने पर उसे एस्केलेट करें। श्रेणी और नियोजित राशि के साथ बजट लाइनें जोड़ें, लाभ घोषित करें, फिर मिलते ही उन्हें साकार करें।",
    "tour.s6.step.4":
      "मील के पत्थर जोड़ें, उन्हें पूर्ण चिह्नित करें, और लोगों को क्षमता देने के लिए Allocate का उपयोग करें। समय-सारणी लिंक तिथियाँ और निर्भरताएँ दिखाता है।",
    "signin.sso": "SSO से साइन इन करें",
    "signin.oidc": "{provider} से साइन इन करें",
    "signin.oidcError": "साइन-इन पूरा नहीं हुआ। कृपया फिर से प्रयास करें।",
    "signin.oidcDenied":
      "साइन-इन रद्द कर दिया गया या आपके संगठन द्वारा अनुमत नहीं है।",
    "signin.oidcUnavailable":
      "साइन-इन सेवा उपलब्ध नहीं है। कृपया बाद में पुनः प्रयास करें।",
  },
  "id-001": {
    "nav.merge": "Gabungkan",
    "merge.title": "Gabungkan rencana",
    "merge.mainId": "ID rencana yang dipertahankan",
    "merge.mainIdHint": "Rencana yang dipertahankan.",
    "merge.dupId": "ID rencana duplikat",
    "merge.dupIdHint": "Rencana yang dilebur dan dihapus sementara.",
    "merge.reason": "Alasan",
    "merge.reasonHint": "Opsional; dicatat dalam riwayat penggabungan.",
    "merge.reasonPlaceholder": "Duplikat terkonfirmasi",
    "merge.loadPreview": "Muat pratinjau",
    "merge.merging": "Menggabungkan…",
    "merge.merge": "Gabungkan",
    "merge.bothIdsRequired": "Kedua ID rencana wajib diisi.",
    "merge.mustDiffer":
      "Rencana yang dipertahankan dan rencana duplikat harus berbeda.",
    "merge.preview": "Pratinjau",
    "merge.main": "Rencana yang dipertahankan",
    "merge.duplicate": "Rencana duplikat",
    "merge.completed": "Penggabungan selesai",
    "merge.viewMain": "Lihat rencana yang dipertahankan",
    "merge.recent": "Penggabungan terbaru",
    "merge.recentEmpty": "Belum ada penggabungan yang tercatat.",
    "merge.mergedAt": "Digabungkan pada",
    "merge.actor": "Pelaku",
    "merge.tooLong":
      "Kedua rencana ini bersama-sama memuat lebih banyak daripada yang boleh dimuat satu rencana, misalnya terlalu banyak kata kunci atau nama alternatif. Persingkat salah satunya, lalu gabungkan lagi.",
    "merge.linked":
      "Rencana tidak digabungkan: rencana lain tertaut ke rencana duplikat atau ke tugasnya. Hapus dulu tautan tersebut, lalu gabungkan lagi.",
    "merge.confirm":
      "Gabungkan {dup} ke {main}? Duplikat akan dihapus sementara.",
    "ppm.nav.engineering": "Rekayasa",
    "ppm.nav.calendar": "Kalender",
    "ppm.common.board": "Papan",
    "ppm.nav.board": "Papan",
    "ppm.nav.auditor": "Auditor",
    "ppm.nav.compliance": "Kepatuhan",
    "ppm.nav.risk": "Risiko",
    "ppm.nav.security": "Keamanan",
    "ppm.nav.regulator": "Regulator",
    "ppm.nav.executive": "Eksekutif",
    "ppm.nav.financials": "Keuangan",
    "ppm.nav.technology": "Teknologi",
    "ppm.nav.gantt": "Gantt",
    "brand.name": "Main X · Rencana",
    "nav.toggle": "Buka/tutup navigasi",
    "nav.cases": "Rencana",
    "nav.newCase": "Rencana baru",
    "chrome.language": "Bahasa",
    "nav.share": "Bagikan",
    "nav.text_size": "Ukuran teks",
    "share.copy_link": "Salin tautan",
    "share.copied": "Tautan disalin",
    "share.copy_failed": "Tidak dapat menyalin — salin dari bilah alamat",
    "chrome.theme": "Tema",
    "chrome.theme_system": "Ikuti perangkat ini",
    "session.title": "Sesi",
    "session.tokenAttached": "Token terlampir.",
    "session.clearToken": "Hapus token",
    "session.noToken": "Tidak ada token.",
    "session.signIn": "Masuk",
    "session.pasteToken": "Tempel token",
    "session.accessToken": "Token akses",
    "session.pastePlaceholder": "Tempel token akses",
    "session.useToken": "Gunakan token",
    "session.hint": "Dari layanan autentikasi (masuk dengan tautan ajaib).",
    "list.title": "Rencana",
    "list.new": "Baru",
    "list.loading": "Memuat…",
    "list.empty": "Belum ada rencana.",
    "list.createOne": "Buat satu",
    "list.loadFailed": "Gagal memuat rencana",
    "detail.loading": "Memuat…",
    "detail.notFound": "Tidak ditemukan",
    "detail.caseType": "Jenis:",
    "detail.status": "Status:",
    "detail.priority": "Prioritas:",
    "detail.agency": "Organisasi pemilik:",
    "detail.caseNumber": "Kode:",
    "detail.opened": "Rencana induk:",
    "detail.subjects": "Tag:",
    "detail.identifiers": "Pengenal:",
    "detail.keywords": "Kata kunci:",
    "detail.id": "ID:",
    "detail.edit": "Ubah",
    "detail.checkDuplicates": "Periksa duplikat",
    "detail.checking": "Memeriksa…",
    "detail.checkFailed": "Pemeriksaan gagal",
    "detail.delete": "Hapus",
    "detail.potentialDuplicates": "Kemungkinan duplikat",
    "detail.noneAboveThreshold": "Tidak ada yang melampaui ambang kecocokan.",
    "new.title": "Rencana baru",
    "new.create": "Buat",
    "edit.title": "Ubah rencana",
    "edit.loading": "Memuat…",
    "edit.notFound": "Tidak ditemukan",
    "edit.saveChanges": "Simpan perubahan",
    "form.title": "Nama",
    "form.caseType": "Jenis",
    "form.status": "Status",
    "form.priority": "Prioritas",
    "form.caseNumber": "Kode",
    "form.openedDate": "Rencana induk (pid)",
    "form.agencyId": "ID organisasi pemilik",
    "form.agencyName": "Nama organisasi pemilik",
    "form.alternateTitles": "Judul alternatif",
    "form.subjects": "Tag",
    "form.keywords": "Kata kunci",
    "form.sameAs": "URL sameAs",
    "form.languages": "Bahasa",
    "form.commaSeparated": "(dipisahkan koma)",
    "form.commaSeparatedIso": "(satu tag bahasa, misalnya en atau id)",
    "form.identifiers": "Pengenal",
    "form.valuePlaceholder": "nilai",
    "form.remove": "Hapus",
    "form.addIdentifier": "+ Tambah pengenal",
    "form.empty": "—",
    "form.save": "Simpan",
    "form.saving": "Menyimpan…",
    "form.titleRequired": "Nama wajib diisi.",
    "form.saveFailed": "Gagal menyimpan",
    "form.sessionEnded":
      "Sesi Anda telah berakhir. Yang Anda ketik masih ada di sini: masuk lagi di tab baru, lalu simpan.",
    "form.signInNewTab": "Masuk lagi (membuka tab baru)",
    "form.leaveUnsaved":
      "Ada perubahan yang belum disimpan. Tetap tinggalkan halaman ini?",
    "ppm.nav.dashboard": "Dasbor",
    "ppm.nav.proposals": "Usulan",
    "ppm.nav.ideas": "Ide",
    "ppm.nav.scenarios": "Skenario",
    "ppm.nav.objectives": "Sasaran",
    "ppm.nav.capacity": "Kapasitas",
    "ppm.nav.reports": "Laporan",
    "ppm.common.loadFailed": "gagal memuat",
    "ppm.common.actionFailed": "tindakan gagal",
    "ppm.common.loading": "Memuat…",
    "ppm.common.asOf": "per",
    "ppm.common.governance": "Tata kelola",
    "ppm.common.schedule": "Jadwal",
    "ppm.dashboard.title": "Dasbor portofolio",
    "ppm.dashboard.workItems": "item pekerjaan",
    "ppm.dashboard.openProposals": "usulan terbuka",
    "ppm.dashboard.materializedRisks": "risiko yang terjadi",
    "ppm.dashboard.exposure": "eksposur risiko terbuka",
    "ppm.dashboard.violations": "pelanggaran jadwal",
    "ppm.dashboard.overAllocated": "orang yang dialokasikan berlebih",
    "ppm.dashboard.collection": "Koleksi",
    "ppm.dashboard.total": "Total",
    "ppm.dashboard.red": "Merah",
    "ppm.dashboard.amber": "Kuning",
    "ppm.dashboard.green": "Hijau",
    "ppm.dashboard.stages": "Tahap",
    "ppm.proposals.title": "Penerimaan pekerjaan",
    "ppm.proposals.formTitle": "Judul usulan",
    "ppm.proposals.formSummary": "Ringkasan",
    "ppm.proposals.requested": "Diminta (satuan utama)",
    "ppm.proposals.open": "Buka usulan",
    "ppm.proposals.filter": "Filter:",
    "ppm.proposals.allOpen": "semua yang terbuka",
    "ppm.proposals.duplicates": "duplikat?",
    "ppm.proposals.noDuplicates": "Tidak ditemukan permintaan duplikat.",
    "ppm.proposals.workItem": "item pekerjaan",
    "ppm.ideas.title": "Ide",
    "ppm.ideas.formTitle": "Judul ide",
    "ppm.ideas.formPitch": "Pemaparan",
    "ppm.ideas.capture": "Tangkap",
    "ppm.ideas.convertTarget": "Target konversi:",
    "ppm.ideas.toProposal": "Jadikan usulan",
    "ppm.ideas.dismiss": "Singkirkan",
    "ppm.ideas.empty": "Tidak ada ide terbuka — tangkap satu di atas.",
    "ppm.scenarios.title": "Perencanaan skenario",
    "ppm.scenarios.name": "Nama skenario",
    "ppm.scenarios.cap": "Batas anggaran (utama)",
    "ppm.scenarios.create": "Buat",
    "ppm.scenarios.evaluate": "Evaluasi",
    "ppm.scenarios.commit": "Tetapkan",
    "ppm.scenarios.feasible": "layak",
    "ppm.scenarios.exposure": "eksposur",
    "ppm.scenarios.alignment": "keselarasan",
    "ppm.objectives.title": "Sasaran (OKR)",
    "ppm.objectives.formTitle": "Judul sasaran",
    "ppm.objectives.register": "Daftarkan",
    "ppm.objectives.alignment": "Keselarasan",
    "ppm.objectives.totalWeight": "total bobot",
    "ppm.objectives.mapHint":
      "Petakan item ke sasaran dari panel tata kelola tiap item.",
    "ppm.capacity.title": "Kapasitas sumber daya",
    "ppm.capacity.person": "Orang",
    "ppm.capacity.allocated": "Dialokasikan",
    "ppm.capacity.load": "Beban",
    "ppm.capacity.apply": "Terapkan",
    "ppm.capacity.empty":
      "Belum ada alokasi — tambahkan di panel tata kelola sebuah item.",
    "ppm.reports.title": "Laporan",
    "ppm.reports.name": "Nama laporan",
    "ppm.reports.save": "Simpan",
    "ppm.reports.run": "Jalankan",
    "ppm.reports.rows": "baris",
    "ppm.gov.title": "Tata kelola",
    "ppm.gov.backToItem": "← kembali ke item pekerjaan",
    "ppm.gov.gates": "Perjalanan gerbang",
    "ppm.gov.recordDecision": "Catat keputusan",
    "ppm.gov.journeyComplete": "Perjalanan gerbang selesai.",
    "ppm.gov.risks": "Risiko",
    "ppm.gov.raise": "Ajukan",
    "ppm.gov.escalate": "eskalasi",
    "ppm.gov.budget": "Anggaran",
    "ppm.gov.addLine": "Tambah baris",
    "ppm.gov.benefits": "Manfaat",
    "ppm.gov.declare": "Nyatakan",
    "ppm.gov.realize": "realisasikan",
    "ppm.gov.objectives": "Sasaran",
    "ppm.gov.map": "Petakan",
    "ppm.gov.noMappings": "Belum ada pemetaan sasaran.",
    "ppm.gov.milestones": "Tonggak",
    "ppm.gov.add": "Tambah",
    "ppm.gov.complete": "selesai",
    "ppm.gov.overdue": "terlambat",
    "ppm.gov.done": "selesai",
    "ppm.gov.allocations": "Alokasi",
    "ppm.gov.allocate": "Alokasikan",
    "ppm.schedule.title": "Jadwal portofolio",
    "ppm.schedule.dependencies": "Ketergantungan",
    "ppm.schedule.undated": "tanpa tanggal",
    "ppm.schedule.critical": "kritis",
    "ppm.schedule.portfoliosOnly": "Jadwal digambar per payung portofolio.",
    "auth.signin": "Masuk",
    "auth.signout": "Keluar",
    "share.email": "Kirim tautan lewat email",
    "share.linkedin": "Bagikan di LinkedIn",
    "share.reddit": "Bagikan di Reddit",
    "share.bluesky": "Bagikan di Bluesky",
    "share.mastodon": "Bagikan di Mastodon",
    "splash.hero.secondary": "Lihat isinya",
    "splash.benefits.title": "Mengapa tim memilihnya",
    "splash.features.title": "Yang dapat Anda lakukan",
    "splash.trust.title": "Dibangun untuk kepercayaan",
    "splash.trust.1.title": "Masuk tanpa kata sandi",
    "splash.trust.1.body":
      "Tautan ajaib dikirim ke email Anda: tidak ada kata sandi yang bisa bocor atau dipakai ulang.",
    "splash.trust.2.title": "Izin berbasis atribut",
    "splash.trust.2.body":
      "Aturan terperinci menentukan siapa yang boleh membaca, menulis, menggabungkan, atau menghapus.",
    "splash.trust.3.title": "Jejak audit anti-rekayasa",
    "splash.trust.3.body":
      "Riwayat hanya-tambah mencatat setiap perubahan dan siapa yang membuatnya.",
    "splash.trust.4.title": "Kontrol privasi",
    "splash.trust.4.body":
      "Rincian sensitif disamarkan kecuali Anda berhak melihatnya.",
    "splash.trust.5.title": "Standar terbuka",
    "splash.trust.5.body":
      "REST dengan OpenAPI, dan HL7 FHIR bila sistem kesehatan memerlukannya.",
    "splash.trust.6.title": "Berbicara dalam bahasa Anda",
    "splash.trust.6.body":
      "Arab, Mandarin, Inggris, Prancis, Jerman, Hindi, Spanyol, dan Wales.",
    "splash.cta.title": "Siap memulai?",
    "splash.cta.body":
      "Masuk dengan tautan ajaib yang dikirim ke email Anda. Tanpa kata sandi.",
    "splash.hero.title": "Setiap rencana, satu tampilan terhubung",
    "splash.hero.subtitle":
      "Kelola portofolio, proyek, dan produk dalam satu pohon rencana rekursif, dari ide pertama hingga penyerahan, dengan tata kelola, jadwal, dan jejak audit bawaan.",
    "splash.benefits.1.title": "Satu pohon rencana",
    "splash.benefits.1.body":
      "Setiap rencana dapat memuat rencana lain, dari seluruh portofolio hingga satu tugas.",
    "splash.benefits.2.title": "Kesehatan sekilas pandang",
    "splash.benefits.2.body":
      "Dasbor merangkum status tahap, risiko, dan anggaran di setiap rencana.",
    "splash.benefits.3.title": "Lebih sedikit rencana duplikat",
    "splash.benefits.3.body":
      "Pencocokan menandai kemungkinan rencana duplikat saat dibuat, dan penggabungan menyisakan satu.",
    "splash.benefits.4.title": "Keputusan berdasarkan bukti",
    "splash.benefits.4.body":
      "Tampilan eksekutif, keuangan, dan teknologi menunjukkan apa yang perlu diperhatikan sekarang.",
    "splash.benefits.5.title": "Pekerjaan yang mengalir",
    "splash.benefits.5.body":
      "Papan Kanban dan grafik burndown menunjukkan kemajuan nyata, bukan status yang sekadar harapan.",
    "splash.benefits.6.title": "Dari ide hingga penyerahan",
    "splash.benefits.6.body":
      "Ide menjadi usulan, lalu rencana, melalui alur yang dapat dilihat semua orang.",
    "splash.features.1.title": "Rencana rekursif",
    "splash.features.1.body":
      "Label jenis opsional dan tautan induk, dengan rangkuman di setiap tingkat.",
    "splash.features.2.title": "Papan tugas",
    "splash.features.2.body":
      "Papan Kanban, sprint, dan burndown yang jujur untuk setiap rencana.",
    "splash.features.3.title": "Tata kelola",
    "splash.features.3.body":
      "Gerbang tahap, risiko, baris anggaran, manfaat, dan tonggak dalam satu panel.",
    "splash.features.4.title": "Jadwal dan Gantt",
    "splash.features.4.body":
      "Rencana anak bertanggal, ketergantungan, dan jalur kritis pada bagan Gantt.",
    "splash.features.5.title": "Penerimaan dan skenario",
    "splash.features.5.body":
      "Tangkap ide, beri suara pada usulan, dan bandingkan portofolio bagaimana-jika.",
    "splash.features.6.title": "Sasaran dan kapasitas",
    "splash.features.6.body":
      "Selaraskan rencana dengan OKR dan lihat beban per orang, dengan alokasi berlebih ditandai.",
    "nav.tour": "Tur",
    "splash.hero.tour": "Ikuti tur",
    "tour.head": "Ikuti tur",
    "tour.toc": "Di halaman ini",
    "tour.open": "Buka layar ini",
    "tour.top": "Kembali ke atas",
    "tour.start.title": "Sebelum Anda mulai",
    "tour.start.summary":
      "Anda memerlukan akun untuk bekerja dengan data nyata. Masuk memakan waktu kurang dari semenit dan tidak memerlukan kata sandi.",
    "tour.start.step.1":
      "Pilih Masuk di kanan atas lalu masukkan alamat email Anda.",
    "tour.start.step.2":
      "Buka tautan ajaib yang kami kirim lewat email. Tautan ini hanya berlaku sekali dan cepat kedaluwarsa.",
    "tour.start.step.3":
      "Anda kembali ke aplikasi dalam keadaan sudah masuk, tanpa perlu mengingat atau mengatur ulang apa pun.",
    "tour.start.step.4":
      "Gunakan tombol di samping Masuk untuk mengubah tema, bahasa, dan ukuran teks, atau untuk membagikan halaman.",
    "tour.intro":
      "Panduan langkah demi langkah registri rencana: cara membuat rencana, menjalankan papan pelaksanaannya, membaca alirannya, membawa ide hingga menjadi rencana, dan mengarahkannya melalui tata kelola.",
    "tour.s1.title": "Buat rencana",
    "tour.s1.summary":
      "Daftarkan rencana dengan nama, label jenis opsional, dan induk, sehingga berada di satu pohon rencana.",
    "tour.s1.step.1":
      "Buka Rencana lalu pilih Baru (atau langsung ke formulir rencana baru).",
    "tour.s1.step.2":
      "Isi Nama, yang wajib, lalu pilih Jenis, Status, dan Prioritas opsional, dan tambahkan Kode, Organisasi pemilik, tag, dan kata kunci.",
    "tour.s1.step.3":
      "Atur Portofolio induk (pid) untuk menempatkan rencana di dalam rencana lain, dan tambahkan pengenal apa pun yang sudah Anda miliki.",
    "tour.s1.step.4":
      "Pilih Buat. Rencana tersimpan dan Anda masuk ke halaman rinciannya.",
    "tour.s2.title": "Temukan rencana dan tangani duplikat",
    "tour.s2.summary":
      "Saring daftar rencana, buka sebuah catatan, dan periksa apakah mengulang rencana lain sebelum Anda menggabungkannya.",
    "tour.s2.step.1":
      "Di Rencana, gunakan filter kisi untuk mempersempit daftar menurut Nama, lalu buka rencana untuk melihat Jenis, Status, Kode, Organisasi pemilik, tag, dan pengenalnya.",
    "tour.s2.step.2":
      "Di halaman rincian, pilih Periksa duplikat. Kecocokan yang mungkin muncul di bawah Kemungkinan duplikat beserta skornya.",
    "tour.s2.step.3":
      "Buka rencana yang cocok untuk membandingkan keduanya, lalu gunakan Ubah untuk memperbaiki salah satu catatan.",
    "tour.s2.step.4":
      "Di Gabungkan, masukkan ID rencana yang dipertahankan dan ID rencana duplikat, pilih Muat pratinjau, lalu Gabungkan. Duplikat dihapus sementara dan tercantum di Penggabungan terbaru.",
    "tour.s3.title": "Jalankan papan pelaksanaan",
    "tour.s3.summary":
      "Setiap rencana punya papan Kanban, dengan sprint dan burndown, untuk melacak tugasnya.",
    "tour.s3.step.1": "Buka rencana lalu pilih Papan.",
    "tour.s3.step.2":
      "Masukkan judul Tugas baru, poin cerita opsional, dan sprint, lalu pilih Tambah tugas.",
    "tour.s3.step.3":
      "Seret kartu di antara Todo, In progress, In review, Done, dan Blocked. Setiap seretan disimpan sebagai perubahan status.",
    "tour.s3.step.4":
      "Di Sprint, masukkan Nama sprint dengan tanggal mulai dan selesai lalu pilih Tambah sprint. Pilih sprint itu untuk melihat burndown, dan gunakan bagian standup, catatan retro, dan velocity.",
    "tour.s4.title": "Baca aliran sebuah rencana",
    "tour.s4.summary":
      "Analisis berbasis waktu menunjukkan ke mana waktu kalender sebuah rencana terpakai, bukan sekadar seberapa sibuk orang.",
    "tour.s4.step.1": "Buka rencana lalu pilih Alur.",
    "tour.s4.step.2":
      "Baca dulu ubin utama: Harapan tingkat layanan, Efisiensi alur, Hasil lolos pertama, dan Pekerjaan dalam proses.",
    "tour.s4.step.3":
      "Periksa Pekerjaan dalam proses yang menua untuk item yang menunggu lebih lama dari perkiraan, lalu lihat Terhambat dan Pengerjaan ulang.",
    "tour.s4.step.4":
      "Gunakan jendela Alur kumulatif, peringkat Kendala, dan Distribusi untuk melihat apa yang memperlambat penyerahan. Tidak ada di sini yang meranking orang per orang.",
    "tour.s5.title": "Dari ide menjadi rencana",
    "tour.s5.summary":
      "Tangkap ide, biarkan orang memberi suara, lalu bawa melalui usulan menjadi rencana nyata.",
    "tour.s5.step.1":
      "Buka Ide dan gunakan Tangkap dengan Judul ide dan Pemaparan. Orang memberi suara dengan panah atas, dan ide dengan suara terbanyak tampil lebih dulu.",
    "tour.s5.step.2":
      "Pilih Target konversi lalu pilih Jadikan usulan. Ide yang tidak akan ditindaklanjuti siapa pun dapat disingkirkan.",
    "tour.s5.step.3":
      "Buka Usulan (penerimaan pekerjaan). Draf diajukan, lalu ditinjau, kemudian disetujui atau ditolak. Gunakan duplikat? untuk memeriksa permintaan yang berulang.",
    "tour.s5.step.4":
      "Pilih promosikan pada usulan yang disetujui. Usulan menjadi rencana, dan tautan item pekerjaan membawa Anda ke sana.",
    "tour.s6.title": "Arahkan rencana dengan tata kelola",
    "tour.s6.summary":
      "Satu panel memuat gerbang, risiko, anggaran, manfaat, tonggak, dan alokasi sebuah rencana.",
    "tour.s6.step.1": "Buka rencana lalu pilih Tata kelola.",
    "tour.s6.step.2":
      "Di Perjalanan gerbang, pilih keputusan (disetujui, disetujui dengan syarat, ditahan, atau ditolak) dan Catat keputusan untuk lanjut ke gerbang berikutnya.",
    "tour.s6.step.3":
      "Ajukan Risiko baru dan eskalasikan jika membesar. Tambahkan Baris anggaran dengan kategori dan jumlah terencana, nyatakan Manfaat, lalu realisasikan seiring manfaat itu tiba.",
    "tour.s6.step.4":
      "Tambahkan Tonggak, tandai selesai, dan gunakan Alokasikan untuk memberi orang kapasitas. Tautan Jadwal menggambar tanggal dan ketergantungannya.",
    "signin.sso": "Masuk dengan SSO",
    "signin.oidc": "Masuk dengan {provider}",
    "signin.oidcError": "Proses masuk tidak selesai. Silakan coba lagi.",
    "signin.oidcDenied":
      "Proses masuk dibatalkan atau tidak diizinkan oleh organisasi Anda.",
    "signin.oidcUnavailable":
      "Layanan masuk tidak dapat dijangkau. Silakan coba lagi nanti.",
  },
  "ja-001": {
    "nav.merge": "統合",
    "merge.title": "計画の統合",
    "merge.mainId": "残す計画のID",
    "merge.mainIdHint": "保持される計画です。",
    "merge.dupId": "重複する計画のID",
    "merge.dupIdHint": "統合され、論理削除される計画です。",
    "merge.reason": "理由",
    "merge.reasonHint": "任意です。統合履歴に記録されます。",
    "merge.reasonPlaceholder": "重複を確認済み",
    "merge.loadPreview": "プレビューを読み込む",
    "merge.merging": "統合しています…",
    "merge.merge": "統合",
    "merge.bothIdsRequired": "両方の計画IDが必要です。",
    "merge.mustDiffer": "残す計画と重複する計画は異なる必要があります。",
    "merge.preview": "プレビュー",
    "merge.main": "残す計画",
    "merge.duplicate": "重複する計画",
    "merge.completed": "統合が完了しました",
    "merge.viewMain": "残した計画を表示",
    "merge.recent": "最近の統合",
    "merge.recentEmpty": "記録された統合はまだありません。",
    "merge.mergedAt": "統合日時",
    "merge.actor": "実行者",
    "merge.tooLong":
      "2つの計画を合わせると、1つの計画に保持できる量を超えます（キーワードや別名が多すぎるなど）。どちらかを短くしてから、もう一度統合してください。",
    "merge.linked":
      "計画は統合されませんでした。他の計画が重複する計画またはそのタスクにリンクしています。先にそれらのリンクを削除してから、もう一度統合してください。",
    "merge.confirm":
      "{dup} を {main} に統合しますか？ 重複する計画は論理削除されます。",
    "ppm.nav.engineering": "エンジニアリング",
    "ppm.nav.calendar": "カレンダー",
    "ppm.common.board": "ボード",
    "ppm.nav.board": "ボード",
    "ppm.nav.auditor": "監査担当",
    "ppm.nav.compliance": "コンプライアンス",
    "ppm.nav.risk": "リスク",
    "ppm.nav.security": "セキュリティ",
    "ppm.nav.regulator": "規制当局",
    "ppm.nav.executive": "経営幹部",
    "ppm.nav.financials": "財務",
    "ppm.nav.technology": "テクノロジー",
    "ppm.nav.gantt": "ガントチャート",
    "brand.name": "Main X · 計画",
    "nav.toggle": "ナビゲーションの切り替え",
    "nav.cases": "計画",
    "nav.newCase": "新しい計画",
    "chrome.language": "言語",
    "nav.share": "共有",
    "nav.text_size": "文字サイズ",
    "share.copy_link": "リンクをコピー",
    "share.copied": "リンクをコピーしました",
    "share.copy_failed":
      "コピーできませんでした — アドレスバーからコピーしてください",
    "chrome.theme": "テーマ",
    "chrome.theme_system": "この端末に合わせる",
    "session.title": "セッション",
    "session.tokenAttached": "トークンが設定されています。",
    "session.clearToken": "トークンを消去",
    "session.noToken": "トークンがありません。",
    "session.signIn": "サインイン",
    "session.pasteToken": "トークンを貼り付ける",
    "session.accessToken": "アクセストークン",
    "session.pastePlaceholder": "アクセストークンを貼り付けてください",
    "session.useToken": "トークンを使用",
    "session.hint":
      "認証サービス（マジックリンクによるサインイン）から取得します。",
    "list.title": "計画",
    "list.new": "新規",
    "list.loading": "読み込み中…",
    "list.empty": "計画はまだありません。",
    "list.createOne": "作成する",
    "list.loadFailed": "計画を読み込めませんでした",
    "detail.loading": "読み込み中…",
    "detail.notFound": "見つかりません",
    "detail.caseType": "種別:",
    "detail.status": "ステータス:",
    "detail.priority": "優先度:",
    "detail.agency": "所有組織:",
    "detail.caseNumber": "コード:",
    "detail.opened": "親計画:",
    "detail.subjects": "タグ:",
    "detail.identifiers": "識別子:",
    "detail.keywords": "キーワード:",
    "detail.id": "ID:",
    "detail.edit": "編集",
    "detail.checkDuplicates": "重複を確認",
    "detail.checking": "確認中…",
    "detail.checkFailed": "確認に失敗しました",
    "detail.delete": "削除",
    "detail.potentialDuplicates": "重複の可能性",
    "detail.noneAboveThreshold": "一致のしきい値を超えるものはありません。",
    "new.title": "新しい計画",
    "new.create": "作成",
    "edit.title": "計画の編集",
    "edit.loading": "読み込み中…",
    "edit.notFound": "見つかりません",
    "edit.saveChanges": "変更を保存",
    "form.title": "名前",
    "form.caseType": "種別",
    "form.status": "ステータス",
    "form.priority": "優先度",
    "form.caseNumber": "コード",
    "form.openedDate": "親計画 (pid)",
    "form.agencyId": "所有組織ID",
    "form.agencyName": "所有組織名",
    "form.alternateTitles": "別名",
    "form.subjects": "タグ",
    "form.keywords": "キーワード",
    "form.sameAs": "同一リソースのURL",
    "form.languages": "言語",
    "form.commaSeparated": "（カンマ区切り）",
    "form.commaSeparatedIso": "（言語タグを1つ。例：en、ja）",
    "form.identifiers": "識別子",
    "form.valuePlaceholder": "値",
    "form.remove": "削除",
    "form.addIdentifier": "+ 識別子を追加",
    "form.empty": "—",
    "form.save": "保存",
    "form.saving": "保存中…",
    "form.titleRequired": "名前は必須です。",
    "form.saveFailed": "保存に失敗しました",
    "form.sessionEnded":
      "セッションが終了しました。入力した内容はそのまま残っています。新しいタブでもう一度サインインしてから保存してください。",
    "form.signInNewTab": "もう一度サインイン（新しいタブで開きます）",
    "form.leaveUnsaved":
      "保存されていない変更があります。このページを離れますか？",
    "ppm.nav.dashboard": "ダッシュボード",
    "ppm.nav.proposals": "提案",
    "ppm.nav.ideas": "アイデア",
    "ppm.nav.scenarios": "シナリオ",
    "ppm.nav.objectives": "目標",
    "ppm.nav.capacity": "キャパシティ",
    "ppm.nav.reports": "レポート",
    "ppm.common.loadFailed": "読み込みに失敗しました",
    "ppm.common.actionFailed": "操作に失敗しました",
    "ppm.common.loading": "読み込み中…",
    "ppm.common.asOf": "時点",
    "ppm.common.governance": "ガバナンス",
    "ppm.common.schedule": "スケジュール",
    "ppm.dashboard.title": "ポートフォリオダッシュボード",
    "ppm.dashboard.workItems": "作業項目",
    "ppm.dashboard.openProposals": "未処理の提案",
    "ppm.dashboard.materializedRisks": "顕在化したリスク",
    "ppm.dashboard.exposure": "未解決のリスクエクスポージャー",
    "ppm.dashboard.violations": "スケジュール違反",
    "ppm.dashboard.overAllocated": "過剰に割り当てられた人員",
    "ppm.dashboard.collection": "コレクション",
    "ppm.dashboard.total": "合計",
    "ppm.dashboard.red": "赤",
    "ppm.dashboard.amber": "黄",
    "ppm.dashboard.green": "緑",
    "ppm.dashboard.stages": "ステージ",
    "ppm.proposals.title": "作業の受付",
    "ppm.proposals.formTitle": "提案のタイトル",
    "ppm.proposals.formSummary": "概要",
    "ppm.proposals.requested": "要求額（主要単位）",
    "ppm.proposals.open": "提案を開く",
    "ppm.proposals.filter": "フィルター:",
    "ppm.proposals.allOpen": "未処理すべて",
    "ppm.proposals.duplicates": "重複？",
    "ppm.proposals.noDuplicates": "重複する要求は見つかりませんでした。",
    "ppm.proposals.workItem": "作業項目",
    "ppm.ideas.title": "アイデア",
    "ppm.ideas.formTitle": "アイデアのタイトル",
    "ppm.ideas.formPitch": "ピッチ",
    "ppm.ideas.capture": "登録",
    "ppm.ideas.convertTarget": "変換先:",
    "ppm.ideas.toProposal": "提案にする",
    "ppm.ideas.dismiss": "却下",
    "ppm.ideas.empty":
      "未処理のアイデアはありません — 上から登録してください。",
    "ppm.scenarios.title": "シナリオプランニング",
    "ppm.scenarios.name": "シナリオ名",
    "ppm.scenarios.cap": "予算上限（主要単位）",
    "ppm.scenarios.create": "作成",
    "ppm.scenarios.evaluate": "評価",
    "ppm.scenarios.commit": "確定",
    "ppm.scenarios.feasible": "実行可能",
    "ppm.scenarios.exposure": "エクスポージャー",
    "ppm.scenarios.alignment": "整合",
    "ppm.objectives.title": "目標（OKR）",
    "ppm.objectives.formTitle": "目標のタイトル",
    "ppm.objectives.register": "登録",
    "ppm.objectives.alignment": "整合",
    "ppm.objectives.totalWeight": "重みの合計",
    "ppm.objectives.mapHint":
      "各項目のガバナンスパネルから、項目を目標に対応付けます。",
    "ppm.capacity.title": "リソースキャパシティ",
    "ppm.capacity.person": "担当者",
    "ppm.capacity.allocated": "割り当て済み",
    "ppm.capacity.load": "負荷",
    "ppm.capacity.apply": "適用",
    "ppm.capacity.empty":
      "割り当てはまだありません — 項目のガバナンスパネルで追加してください。",
    "ppm.reports.title": "レポート",
    "ppm.reports.name": "レポート名",
    "ppm.reports.save": "保存",
    "ppm.reports.run": "実行",
    "ppm.reports.rows": "行",
    "ppm.gov.title": "ガバナンス",
    "ppm.gov.backToItem": "← 作業項目に戻る",
    "ppm.gov.gates": "ゲートの進行",
    "ppm.gov.recordDecision": "決定を記録",
    "ppm.gov.journeyComplete": "ゲートの進行が完了しました。",
    "ppm.gov.risks": "リスク",
    "ppm.gov.raise": "起票",
    "ppm.gov.escalate": "エスカレーション",
    "ppm.gov.budget": "予算",
    "ppm.gov.addLine": "明細を追加",
    "ppm.gov.benefits": "ベネフィット",
    "ppm.gov.declare": "宣言",
    "ppm.gov.realize": "実現",
    "ppm.gov.objectives": "目標",
    "ppm.gov.map": "対応付け",
    "ppm.gov.noMappings": "目標への対応付けはまだありません。",
    "ppm.gov.milestones": "マイルストーン",
    "ppm.gov.add": "追加",
    "ppm.gov.complete": "完了にする",
    "ppm.gov.overdue": "期限超過",
    "ppm.gov.done": "完了",
    "ppm.gov.allocations": "割り当て",
    "ppm.gov.allocate": "割り当てる",
    "ppm.schedule.title": "ポートフォリオのスケジュール",
    "ppm.schedule.dependencies": "依存関係",
    "ppm.schedule.undated": "日付なし",
    "ppm.schedule.critical": "クリティカル",
    "ppm.schedule.portfoliosOnly":
      "スケジュールはポートフォリオの傘ごとに描画されます。",
    "auth.signin": "サインイン",
    "auth.signout": "サインアウト",
    "share.email": "リンクをメールで送る",
    "share.linkedin": "LinkedInで共有",
    "share.reddit": "Redditで共有",
    "share.bluesky": "Blueskyで共有",
    "share.mastodon": "Mastodonで共有",
    "splash.hero.secondary": "内容を見る",
    "splash.benefits.title": "チームに選ばれる理由",
    "splash.features.title": "できること",
    "splash.trust.title": "信頼のための設計",
    "splash.trust.1.title": "パスワードレスのサインイン",
    "splash.trust.1.body":
      "メールで届くマジックリンクを使うため、漏えいや使い回しのおそれがあるパスワードがありません。",
    "splash.trust.2.title": "属性ベースの権限",
    "splash.trust.2.body":
      "きめ細かなルールで、誰が読み取り、書き込み、統合、削除できるかを決めます。",
    "splash.trust.3.title": "改ざん検知できる監査証跡",
    "splash.trust.3.body":
      "追記専用の履歴に、すべての変更と変更した人が記録されます。",
    "splash.trust.4.title": "プライバシー制御",
    "splash.trust.4.body": "機微な詳細は、閲覧権限がない限りマスクされます。",
    "splash.trust.5.title": "オープンな標準",
    "splash.trust.5.body":
      "OpenAPIによるRESTに加え、医療システムが必要とする場合はHL7 FHIRにも対応します。",
    "splash.trust.6.title": "あなたの言語に対応",
    "splash.trust.6.body":
      "アラビア語、中国語、英語、フランス語、ドイツ語、ヒンディー語、スペイン語、ウェールズ語に対応しています。",
    "splash.cta.title": "始める準備はできましたか？",
    "splash.cta.body":
      "メールで届くマジックリンクでサインインします。パスワードは不要です。",
    "splash.hero.title": "すべての計画を、ひとつにつながった視点で",
    "splash.hero.subtitle":
      "ポートフォリオ、プロジェクト、プロダクトを、最初のアイデアから納品まで、再帰的な一つの計画ツリーで管理します。ガバナンス、スケジュール、監査証跡を標準で備えています。",
    "splash.benefits.1.title": "一つの計画ツリー",
    "splash.benefits.1.body":
      "ポートフォリオ全体から一つのタスクまで、どの計画も他の計画を含められます。",
    "splash.benefits.2.title": "状況をひと目で把握",
    "splash.benefits.2.body":
      "ダッシュボードが、すべての計画のステージ、リスク、予算の状況を集計します。",
    "splash.benefits.3.title": "重複する計画を減らす",
    "splash.benefits.3.body":
      "照合により、重複の可能性がある計画は作成時に指摘され、統合すれば一つにまとまります。",
    "splash.benefits.4.title": "根拠に基づく意思決定",
    "splash.benefits.4.body":
      "経営、財務、テクノロジーの各ビューに、今対応が必要なものが表示されます。",
    "splash.benefits.5.title": "流れる作業",
    "splash.benefits.5.body":
      "かんばんボードとバーンダウンチャートが、希望的なステータスではなく実際の進捗を示します。",
    "splash.benefits.6.title": "アイデアから納品まで",
    "splash.benefits.6.body":
      "アイデアは、誰もが見られるパイプラインを通じて提案になり、さらに計画になります。",
    "splash.features.1.title": "再帰的な計画",
    "splash.features.1.body":
      "任意の種別ラベルと親へのリンクを持ち、すべての階層にわたって集計されます。",
    "splash.features.2.title": "タスクボード",
    "splash.features.2.body":
      "計画ごとに、かんばんボード、スプリント、実態に即したバーンダウンを備えます。",
    "splash.features.3.title": "ガバナンス",
    "splash.features.3.body":
      "ステージゲート、リスク、予算明細、ベネフィット、マイルストーンを一つのパネルにまとめています。",
    "splash.features.4.title": "スケジュールとガント",
    "splash.features.4.body":
      "日付付きの子計画、依存関係、クリティカルパスをガントチャートに表示します。",
    "splash.features.5.title": "受付とシナリオ",
    "splash.features.5.body":
      "アイデアを登録し、提案に投票し、もしもの場合のポートフォリオを比較できます。",
    "splash.features.6.title": "目標とキャパシティ",
    "splash.features.6.body":
      "計画をOKRに整合させ、担当者ごとの負荷を確認できます。過剰な割り当ては警告されます。",
    "nav.tour": "ツアー",
    "splash.hero.tour": "ツアーを見る",
    "tour.head": "ツアーを見る",
    "tour.toc": "このページの内容",
    "tour.open": "この画面を開く",
    "tour.top": "先頭に戻る",
    "tour.start.title": "始める前に",
    "tour.start.summary":
      "実際のデータを扱うにはアカウントが必要です。サインインは1分もかからず、パスワードも不要です。",
    "tour.start.step.1":
      "右上の「サインイン」を選び、メールアドレスを入力します。",
    "tour.start.step.2":
      "メールで届くマジックリンクを開きます。リンクは一度だけ使え、すぐに期限が切れます。",
    "tour.start.step.3":
      "サインインした状態でアプリに戻ります。覚えるものも、再設定するものもありません。",
    "tour.start.step.4":
      "「サインイン」の横にあるボタンで、テーマ、言語、文字サイズを変更したり、ページを共有したりできます。",
    "tour.intro":
      "計画レジストリの案内付きウォークスルーです。計画の作成、デリバリーボードの運用、フローの読み方、アイデアを計画にするまでの流れ、ガバナンスによる舵取りを説明します。",
    "tour.s1.title": "計画を作成する",
    "tour.s1.summary":
      "名前、任意の種別ラベル、親を指定して計画を登録し、一つの計画ツリーに配置します。",
    "tour.s1.step.1":
      "「計画」を開いて「新規」を選びます（または新規計画フォームに直接移動します）。",
    "tour.s1.step.2":
      "必須の「名前」を入力し、任意で「種別」「ステータス」「優先度」を選び、「コード」「所有組織」「タグ」「キーワード」を追加します。",
    "tour.s1.step.3":
      "「親ポートフォリオ (pid)」を設定して別の計画の中に計画を配置し、すでにお持ちの識別子があれば追加します。",
    "tour.s1.step.4":
      "「作成」を選びます。計画が保存され、その詳細ページが表示されます。",
    "tour.s2.title": "計画を探して重複に対処する",
    "tour.s2.summary":
      "計画の一覧を絞り込み、レコードを開き、統合の前に他の計画と重複していないかを確認します。",
    "tour.s2.step.1":
      "「計画」でグリッドのフィルターを使って「名前」で一覧を絞り込み、計画を開いて、その「種別」「ステータス」「コード」「所有組織」、タグ、識別子を確認します。",
    "tour.s2.step.2":
      "詳細ページで「重複を確認」を選びます。一致の可能性が高いものが、スコアとともに「重複の可能性」の下に表示されます。",
    "tour.s2.step.3":
      "一致した計画を開いて二つを比較し、必要に応じて「編集」でどちらかのレコードを修正します。",
    "tour.s2.step.4":
      "「統合」で「残す計画のID」と「重複する計画のID」を入力し、「プレビューを読み込む」、続けて「統合」を選びます。重複する計画は論理削除され、「最近の統合」に表示されます。",
    "tour.s3.title": "デリバリーボードを運用する",
    "tour.s3.summary":
      "各計画には、タスクを追跡するための、スプリントとバーンダウンを備えたかんばんボードがあります。",
    "tour.s3.step.1": "計画を開いて「ボード」を選びます。",
    "tour.s3.step.2":
      "「新しいタスクのタイトル」、任意のストーリーポイントとスプリントを入力し、「タスクを追加」を選びます。",
    "tour.s3.step.3":
      "カードを「未着手」「進行中」「レビュー中」「完了」「ブロック中」の間でドラッグします。ドラッグするたびに、ステータスの変更として保存されます。",
    "tour.s3.step.4":
      "「スプリント」の下で、開始日と終了日付きの「スプリント名」を入力し、「スプリントを追加」を選びます。スプリントを選択するとバーンダウンが表示され、スタンドアップ、レトロスペクティブのメモ、ベロシティの各セクションも使えます。",
    "tour.s4.title": "計画のフローを読む",
    "tour.s4.summary":
      "時間に基づく分析により、担当者がどれだけ忙しいかだけでなく、計画のカレンダー上の時間がどこに費やされているかがわかります。",
    "tour.s4.step.1": "計画を開いて「フロー」を選びます。",
    "tour.s4.step.2":
      "まず、主要なタイルを確認します。サービスレベル期待値、フロー効率、初回合格率、仕掛かり作業です。",
    "tour.s4.step.3":
      "「滞留中の仕掛かり作業」で、想定より長く待っている項目を確認し、続けて「ブロック中」と「手戻り」を見ます。",
    "tour.s4.step.4":
      "「累積フロー」のウィンドウ、「制約」のランキング、「分布」を使って、デリバリーを遅らせている要因を確認します。ここでは個人のランク付けは一切行いません。",
    "tour.s5.title": "アイデアから計画へ",
    "tour.s5.summary":
      "アイデアを登録し、投票を集め、提案を経て実際の計画にします。",
    "tour.s5.step.1":
      "「アイデア」を開き、「アイデアのタイトル」と「ピッチ」を入れて「登録」します。投票は上向き矢印で行い、票の多いアイデアが先頭に表示されます。",
    "tour.s5.step.2":
      "「変換先」を選び、「提案にする」を選びます。誰も取り組まないアイデアは、代わりに却下できます。",
    "tour.s5.step.3":
      "「提案」（作業の受付）を開きます。下書きは提出され、レビューを経て、承認または却下されます。「重複？」で、重複する要求がないか確認します。",
    "tour.s5.step.4":
      "承認された提案で「昇格」を選びます。提案は計画になり、「作業項目」のリンクからその計画に移動できます。",
    "tour.s6.title": "ガバナンスで計画を舵取りする",
    "tour.s6.summary":
      "一つのパネルに、計画のゲート、リスク、予算、ベネフィット、マイルストーン、割り当てがまとまっています。",
    "tour.s6.step.1": "計画を開いて「ガバナンス」を選びます。",
    "tour.s6.step.2":
      "「ゲートの進行」で、決定（承認、条件付き承認、保留、却下）を選び、「決定を記録」を選んで次のゲートに進みます。",
    "tour.s6.step.3":
      "新しいリスクを起票し、大きくなったらエスカレーションします。カテゴリと計画金額を付けて予算明細を追加し、ベネフィットを宣言して、実現したものから順に実現済みにします。",
    "tour.s6.step.4":
      "マイルストーンを追加して完了にし、「割り当てる」で担当者にキャパシティを割り当てます。「スケジュール」のリンクから、日付と依存関係が描画されます。",
    "signin.sso": "SSOでサインイン",
    "signin.oidc": "{provider}でサインイン",
    "signin.oidcError":
      "サインインが完了しませんでした。もう一度お試しください。",
    "signin.oidcDenied":
      "サインインがキャンセルされたか、組織によって許可されていません。",
    "signin.oidcUnavailable":
      "サインインサービスに接続できません。しばらくしてからもう一度お試しください。",
  },
  "ko-001": {
    "nav.merge": "병합",
    "merge.title": "계획 병합",
    "merge.mainId": "유지할 계획 ID",
    "merge.mainIdHint": "그대로 유지되는 계획입니다.",
    "merge.dupId": "중복 계획 ID",
    "merge.dupIdHint": "병합되어 소프트 삭제되는 계획입니다.",
    "merge.reason": "사유",
    "merge.reasonHint": "선택 사항이며 병합 이력에 기록됩니다.",
    "merge.reasonPlaceholder": "중복 확인됨",
    "merge.loadPreview": "미리 보기 불러오기",
    "merge.merging": "병합하는 중…",
    "merge.merge": "병합",
    "merge.bothIdsRequired": "두 계획 ID가 모두 필요합니다.",
    "merge.mustDiffer": "유지할 계획과 중복 계획은 서로 달라야 합니다.",
    "merge.preview": "미리 보기",
    "merge.main": "유지할 계획",
    "merge.duplicate": "중복 계획",
    "merge.completed": "병합 완료",
    "merge.viewMain": "유지된 계획 보기",
    "merge.recent": "최근 병합",
    "merge.recentEmpty": "기록된 병합이 아직 없습니다.",
    "merge.mergedAt": "병합 일시",
    "merge.actor": "실행자",
    "merge.tooLong":
      "두 계획을 합치면 한 계획이 담을 수 있는 한도를 넘습니다(예: 키워드나 대체 이름이 너무 많음). 둘 중 하나를 줄인 다음 다시 병합하세요.",
    "merge.linked":
      "계획이 병합되지 않았습니다. 다른 계획이 중복 계획 또는 그 작업에 연결되어 있습니다. 먼저 해당 연결을 제거한 다음 다시 병합하세요.",
    "merge.confirm":
      "{dup}을(를) {main}에 병합하시겠습니까? 중복 계획은 소프트 삭제됩니다.",
    "ppm.nav.engineering": "엔지니어링",
    "ppm.nav.calendar": "달력",
    "ppm.common.board": "보드",
    "ppm.nav.board": "이사회",
    "ppm.nav.auditor": "감사자",
    "ppm.nav.compliance": "컴플라이언스",
    "ppm.nav.risk": "위험",
    "ppm.nav.security": "보안",
    "ppm.nav.regulator": "규제 기관",
    "ppm.nav.executive": "경영진",
    "ppm.nav.financials": "재무",
    "ppm.nav.technology": "기술",
    "ppm.nav.gantt": "간트",
    "brand.name": "Main X · 계획",
    "nav.toggle": "탐색 메뉴 전환",
    "nav.cases": "계획",
    "nav.newCase": "새 계획",
    "chrome.language": "언어",
    "nav.share": "공유",
    "nav.text_size": "글자 크기",
    "share.copy_link": "링크 복사",
    "share.copied": "링크를 복사했습니다",
    "share.copy_failed": "복사할 수 없습니다 — 주소 표시줄에서 복사하세요",
    "chrome.theme": "테마",
    "chrome.theme_system": "이 기기 설정 따르기",
    "session.title": "세션",
    "session.tokenAttached": "토큰이 연결되었습니다.",
    "session.clearToken": "토큰 지우기",
    "session.noToken": "토큰이 없습니다.",
    "session.signIn": "로그인",
    "session.pasteToken": "토큰 붙여넣기",
    "session.accessToken": "액세스 토큰",
    "session.pastePlaceholder": "액세스 토큰을 붙여넣으세요",
    "session.useToken": "토큰 사용",
    "session.hint": "인증 서비스(매직 링크 로그인)에서 받은 것입니다.",
    "list.title": "계획",
    "list.new": "새로 만들기",
    "list.loading": "불러오는 중…",
    "list.empty": "아직 계획이 없습니다.",
    "list.createOne": "만들기",
    "list.loadFailed": "계획을 불러오지 못했습니다",
    "detail.loading": "불러오는 중…",
    "detail.notFound": "찾을 수 없습니다",
    "detail.caseType": "종류:",
    "detail.status": "상태:",
    "detail.priority": "우선순위:",
    "detail.agency": "소유 조직:",
    "detail.caseNumber": "코드:",
    "detail.opened": "상위 계획:",
    "detail.subjects": "태그:",
    "detail.identifiers": "식별자:",
    "detail.keywords": "키워드:",
    "detail.id": "ID:",
    "detail.edit": "편집",
    "detail.checkDuplicates": "중복 확인",
    "detail.checking": "확인하는 중…",
    "detail.checkFailed": "확인하지 못했습니다",
    "detail.delete": "삭제",
    "detail.potentialDuplicates": "중복 가능성이 있는 계획",
    "detail.noneAboveThreshold": "일치 기준값을 넘는 항목이 없습니다.",
    "new.title": "새 계획",
    "new.create": "만들기",
    "edit.title": "계획 편집",
    "edit.loading": "불러오는 중…",
    "edit.notFound": "찾을 수 없습니다",
    "edit.saveChanges": "변경 사항 저장",
    "form.title": "이름",
    "form.caseType": "종류",
    "form.status": "상태",
    "form.priority": "우선순위",
    "form.caseNumber": "코드",
    "form.openedDate": "상위 계획 (pid)",
    "form.agencyId": "소유 조직 ID",
    "form.agencyName": "소유 조직 이름",
    "form.alternateTitles": "대체 제목",
    "form.subjects": "태그",
    "form.keywords": "키워드",
    "form.sameAs": "동일 대상 URL",
    "form.languages": "언어",
    "form.commaSeparated": "(쉼표로 구분)",
    "form.commaSeparatedIso": "(언어 태그 하나, 예: en 또는 ko)",
    "form.identifiers": "식별자",
    "form.valuePlaceholder": "값",
    "form.remove": "제거",
    "form.addIdentifier": "+ 식별자 추가",
    "form.empty": "—",
    "form.save": "저장",
    "form.saving": "저장하는 중…",
    "form.titleRequired": "이름은 필수입니다.",
    "form.saveFailed": "저장하지 못했습니다",
    "form.sessionEnded":
      "세션이 종료되었습니다. 입력한 내용은 그대로 남아 있습니다. 새 탭에서 다시 로그인한 뒤 저장하세요.",
    "form.signInNewTab": "다시 로그인(새 탭에서 열림)",
    "form.leaveUnsaved":
      "저장하지 않은 변경 사항이 있습니다. 그래도 이 페이지를 나가시겠습니까?",
    "ppm.nav.dashboard": "대시보드",
    "ppm.nav.proposals": "제안",
    "ppm.nav.ideas": "아이디어",
    "ppm.nav.scenarios": "시나리오",
    "ppm.nav.objectives": "목표",
    "ppm.nav.capacity": "역량",
    "ppm.nav.reports": "보고서",
    "ppm.common.loadFailed": "불러오지 못했습니다",
    "ppm.common.actionFailed": "작업에 실패했습니다",
    "ppm.common.loading": "불러오는 중…",
    "ppm.common.asOf": "기준일",
    "ppm.common.governance": "거버넌스",
    "ppm.common.schedule": "일정",
    "ppm.dashboard.title": "포트폴리오 대시보드",
    "ppm.dashboard.workItems": "업무 항목",
    "ppm.dashboard.openProposals": "진행 중인 제안",
    "ppm.dashboard.materializedRisks": "현실화된 위험",
    "ppm.dashboard.exposure": "미해결 위험 노출도",
    "ppm.dashboard.violations": "일정 위반",
    "ppm.dashboard.overAllocated": "과다 배정된 인력",
    "ppm.dashboard.collection": "컬렉션",
    "ppm.dashboard.total": "합계",
    "ppm.dashboard.red": "적색",
    "ppm.dashboard.amber": "황색",
    "ppm.dashboard.green": "녹색",
    "ppm.dashboard.stages": "단계",
    "ppm.proposals.title": "업무 접수",
    "ppm.proposals.formTitle": "제안 제목",
    "ppm.proposals.formSummary": "요약",
    "ppm.proposals.requested": "요청 금액(주 단위)",
    "ppm.proposals.open": "제안 열기",
    "ppm.proposals.filter": "필터:",
    "ppm.proposals.allOpen": "진행 중 전체",
    "ppm.proposals.duplicates": "중복 여부?",
    "ppm.proposals.noDuplicates": "중복된 수요가 없습니다.",
    "ppm.proposals.workItem": "업무 항목",
    "ppm.ideas.title": "아이디어",
    "ppm.ideas.formTitle": "아이디어 제목",
    "ppm.ideas.formPitch": "제안 설명",
    "ppm.ideas.capture": "등록",
    "ppm.ideas.convertTarget": "전환 대상:",
    "ppm.ideas.toProposal": "제안으로 전환",
    "ppm.ideas.dismiss": "기각",
    "ppm.ideas.empty": "진행 중인 아이디어가 없습니다 — 위에서 등록하세요.",
    "ppm.scenarios.title": "시나리오 계획",
    "ppm.scenarios.name": "시나리오 이름",
    "ppm.scenarios.cap": "예산 상한(주 단위)",
    "ppm.scenarios.create": "만들기",
    "ppm.scenarios.evaluate": "평가",
    "ppm.scenarios.commit": "확정",
    "ppm.scenarios.feasible": "실행 가능",
    "ppm.scenarios.exposure": "노출도",
    "ppm.scenarios.alignment": "정합성",
    "ppm.objectives.title": "목표(OKR)",
    "ppm.objectives.formTitle": "목표 제목",
    "ppm.objectives.register": "등록",
    "ppm.objectives.alignment": "정합성",
    "ppm.objectives.totalWeight": "총 가중치",
    "ppm.objectives.mapHint":
      "각 항목의 거버넌스 패널에서 항목을 목표에 연결하세요.",
    "ppm.capacity.title": "자원 역량",
    "ppm.capacity.person": "인력",
    "ppm.capacity.allocated": "배정량",
    "ppm.capacity.load": "부하",
    "ppm.capacity.apply": "적용",
    "ppm.capacity.empty":
      "아직 배정이 없습니다 — 항목의 거버넌스 패널에서 추가하세요.",
    "ppm.reports.title": "보고서",
    "ppm.reports.name": "보고서 이름",
    "ppm.reports.save": "저장",
    "ppm.reports.run": "실행",
    "ppm.reports.rows": "행",
    "ppm.gov.title": "거버넌스",
    "ppm.gov.backToItem": "← 업무 항목으로 돌아가기",
    "ppm.gov.gates": "게이트 진행",
    "ppm.gov.recordDecision": "결정 기록",
    "ppm.gov.journeyComplete": "게이트 진행이 완료되었습니다.",
    "ppm.gov.risks": "위험",
    "ppm.gov.raise": "제기",
    "ppm.gov.escalate": "에스컬레이션",
    "ppm.gov.budget": "예산",
    "ppm.gov.addLine": "항목 추가",
    "ppm.gov.benefits": "효익",
    "ppm.gov.declare": "선언",
    "ppm.gov.realize": "실현",
    "ppm.gov.objectives": "목표",
    "ppm.gov.map": "연결",
    "ppm.gov.noMappings": "아직 목표 연결이 없습니다.",
    "ppm.gov.milestones": "마일스톤",
    "ppm.gov.add": "추가",
    "ppm.gov.complete": "완료 처리",
    "ppm.gov.overdue": "지연",
    "ppm.gov.done": "완료",
    "ppm.gov.allocations": "배정",
    "ppm.gov.allocate": "배정하기",
    "ppm.schedule.title": "포트폴리오 일정",
    "ppm.schedule.dependencies": "의존 관계",
    "ppm.schedule.undated": "날짜 없음",
    "ppm.schedule.critical": "주경로",
    "ppm.schedule.portfoliosOnly":
      "일정은 포트폴리오 상위 계획별로 그려집니다.",
    "auth.signin": "로그인",
    "auth.signout": "로그아웃",
    "share.email": "이메일로 링크 보내기",
    "share.linkedin": "LinkedIn에 공유",
    "share.reddit": "Reddit에 공유",
    "share.bluesky": "Bluesky에 공유",
    "share.mastodon": "Mastodon에 공유",
    "splash.hero.secondary": "내용 살펴보기",
    "splash.benefits.title": "팀이 선택하는 이유",
    "splash.features.title": "할 수 있는 일",
    "splash.trust.title": "신뢰를 위해 만들었습니다",
    "splash.trust.1.title": "비밀번호 없는 로그인",
    "splash.trust.1.body":
      "이메일로 보내는 매직 링크를 사용하므로 유출되거나 재사용될 비밀번호가 없습니다.",
    "splash.trust.2.title": "속성 기반 권한",
    "splash.trust.2.body":
      "세분화된 규칙이 읽기, 쓰기, 병합, 삭제를 할 수 있는 사람을 결정합니다.",
    "splash.trust.3.title": "변조 감지 감사 추적",
    "splash.trust.3.body":
      "추가만 가능한 이력이 모든 변경과 변경한 사람을 기록합니다.",
    "splash.trust.4.title": "개인정보 보호 통제",
    "splash.trust.4.body": "열람 권한이 없으면 민감한 정보는 가려집니다.",
    "splash.trust.5.title": "개방형 표준",
    "splash.trust.5.body":
      "OpenAPI를 갖춘 REST를 제공하며, 보건 시스템에 필요한 경우 HL7 FHIR도 지원합니다.",
    "splash.trust.6.title": "사용자의 언어로 제공",
    "splash.trust.6.body":
      "아랍어, 중국어, 영어, 프랑스어, 독일어, 힌디어, 스페인어, 웨일스어를 지원합니다.",
    "splash.cta.title": "시작할 준비가 되셨나요?",
    "splash.cta.body":
      "이메일로 받은 매직 링크로 로그인하세요. 비밀번호는 필요 없습니다.",
    "splash.hero.title": "모든 계획을 하나의 연결된 화면에서",
    "splash.hero.subtitle":
      "포트폴리오, 프로젝트, 제품을 하나의 재귀적 계획 트리에서 관리합니다. 첫 아이디어부터 인도까지, 거버넌스와 일정, 감사 추적이 기본으로 들어 있습니다.",
    "splash.benefits.1.title": "하나의 계획 트리",
    "splash.benefits.1.body":
      "모든 계획은 다른 계획을 포함할 수 있습니다. 포트폴리오 전체부터 하나의 작업까지 가능합니다.",
    "splash.benefits.2.title": "한눈에 보는 상태",
    "splash.benefits.2.body":
      "대시보드가 모든 계획의 단계, 위험, 예산 상태를 집계해 보여 줍니다.",
    "splash.benefits.3.title": "줄어드는 중복 계획",
    "splash.benefits.3.body":
      "일치 탐지가 계획을 만드는 시점에 중복 가능성을 표시하고, 병합하면 하나만 남습니다.",
    "splash.benefits.4.title": "근거에 기반한 결정",
    "splash.benefits.4.body":
      "경영진, 재무, 기술 화면이 지금 주의가 필요한 것을 보여 줍니다.",
    "splash.benefits.5.title": "흐르는 업무",
    "splash.benefits.5.body":
      "칸반 보드와 번다운 차트가 희망 섞인 상태가 아닌 실제 진척을 보여 줍니다.",
    "splash.benefits.6.title": "아이디어에서 인도까지",
    "splash.benefits.6.body":
      "아이디어가 제안이 되고 다시 계획이 되는 과정을 모두가 볼 수 있는 파이프라인으로 진행합니다.",
    "splash.features.1.title": "재귀적 계획",
    "splash.features.1.body":
      "선택 사항인 종류 레이블과 상위 링크가 있으며, 모든 수준을 거쳐 집계됩니다.",
    "splash.features.2.title": "작업 보드",
    "splash.features.2.body":
      "계획마다 칸반 보드, 스프린트, 정직한 번다운을 제공합니다.",
    "splash.features.3.title": "거버넌스",
    "splash.features.3.body":
      "단계 게이트, 위험, 예산 항목, 효익, 마일스톤을 하나의 패널에서 다룹니다.",
    "splash.features.4.title": "일정과 간트",
    "splash.features.4.body":
      "날짜가 있는 하위 계획, 의존 관계, 주경로를 간트 차트에 표시합니다.",
    "splash.features.5.title": "접수와 시나리오",
    "splash.features.5.body":
      "아이디어를 등록하고, 제안에 투표하고, 가정 포트폴리오를 비교합니다.",
    "splash.features.6.title": "목표와 역량",
    "splash.features.6.body":
      "계획을 OKR에 맞추고 인력별 부하를 확인하며, 과다 배정은 표시됩니다.",
    "nav.tour": "둘러보기",
    "splash.hero.tour": "둘러보기 시작",
    "tour.head": "둘러보기 시작",
    "tour.toc": "이 페이지의 내용",
    "tour.open": "이 화면 열기",
    "tour.top": "맨 위로",
    "tour.start.title": "시작하기 전에",
    "tour.start.summary":
      "실제 데이터로 작업하려면 계정이 필요합니다. 로그인은 1분 이내에 끝나며 비밀번호가 필요 없습니다.",
    "tour.start.step.1":
      "오른쪽 위의 로그인을 선택하고 이메일 주소를 입력합니다.",
    "tour.start.step.2":
      "이메일로 받은 매직 링크를 엽니다. 링크는 한 번만 쓸 수 있고 곧 만료됩니다.",
    "tour.start.step.3":
      "로그인된 상태로 앱에 돌아옵니다. 기억하거나 재설정할 것이 없습니다.",
    "tour.start.step.4":
      "로그인 옆의 버튼으로 테마, 언어, 글자 크기를 바꾸거나 페이지를 공유할 수 있습니다.",
    "tour.intro":
      "계획 등록부를 단계별로 안내합니다. 계획을 만드는 방법, 인도 보드 운영, 흐름 읽기, 아이디어를 계획으로 발전시키기, 거버넌스로 계획 이끌기를 다룹니다.",
    "tour.s1.title": "계획 만들기",
    "tour.s1.summary":
      "이름과 선택 사항인 종류 레이블, 상위 계획을 지정해 계획을 등록하면 하나의 계획 트리에 자리 잡습니다.",
    "tour.s1.step.1":
      "계획을 열고 새로 만들기를 선택합니다(또는 새 계획 양식으로 바로 이동합니다).",
    "tour.s1.step.2":
      "필수인 이름을 입력하고, 선택 사항인 종류, 상태, 우선순위를 고른 뒤 코드, 소유 조직, 태그, 키워드를 추가합니다.",
    "tour.s1.step.3":
      "상위 포트폴리오(pid)를 설정해 계획을 다른 계획 안에 두고, 이미 가진 식별자를 추가합니다.",
    "tour.s1.step.4":
      "만들기를 선택합니다. 계획이 저장되고 상세 페이지로 이동합니다.",
    "tour.s2.title": "계획 찾기와 중복 처리",
    "tour.s2.summary":
      "계획 목록을 필터링하고 기록을 열어, 병합하기 전에 다른 계획과 중복되는지 확인합니다.",
    "tour.s2.step.1":
      "계획에서 그리드 필터로 이름 기준으로 목록을 좁힌 뒤 계획을 열어 종류, 상태, 코드, 소유 조직, 태그, 식별자를 확인합니다.",
    "tour.s2.step.2":
      "상세 페이지에서 중복 확인을 선택합니다. 일치 가능성이 높은 계획이 점수와 함께 중복 가능성이 있는 계획 아래에 표시됩니다.",
    "tour.s2.step.3":
      "일치하는 계획을 열어 두 계획을 비교하고, 편집으로 어느 쪽이든 기록을 바로잡습니다.",
    "tour.s2.step.4":
      "병합에서 유지할 계획 ID와 중복 계획 ID를 입력하고 미리 보기 불러오기를 선택한 뒤 병합을 선택합니다. 중복 계획은 소프트 삭제되며 최근 병합에 표시됩니다.",
    "tour.s3.title": "인도 보드 운영",
    "tour.s3.summary":
      "계획마다 칸반 보드가 있어 스프린트와 번다운으로 작업을 추적합니다.",
    "tour.s3.step.1": "계획을 열고 보드를 선택합니다.",
    "tour.s3.step.2":
      "새 작업 제목과 선택 사항인 스토리 포인트, 스프린트를 입력한 뒤 작업 추가를 선택합니다.",
    "tour.s3.step.3":
      "카드를 할 일, 진행 중, 검토 중, 완료, 차단됨 사이로 끌어 놓습니다. 끌 때마다 상태 변경으로 저장됩니다.",
    "tour.s3.step.4":
      "스프린트에서 시작일과 종료일이 있는 스프린트 이름을 입력하고 스프린트 추가를 선택합니다. 스프린트를 선택하면 번다운이 보이며, 스탠드업, 회고 메모, 속도 섹션도 사용할 수 있습니다.",
    "tour.s4.title": "계획의 흐름 읽기",
    "tour.s4.summary":
      "시간 기반 분석은 인력이 얼마나 바쁜지가 아니라 계획의 달력 시간이 어디에 쓰이는지 보여 줍니다.",
    "tour.s4.step.1": "계획을 열고 흐름을 선택합니다.",
    "tour.s4.step.2":
      "먼저 주요 타일인 서비스 수준 기대치, 흐름 효율, 최초 통과율, 진행 중인 작업을 읽습니다.",
    "tour.s4.step.3":
      "예상보다 오래 기다린 항목은 진행 중인 작업의 경과 시간에서 확인하고, 이어서 차단됨과 재작업을 살펴봅니다.",
    "tour.s4.step.4":
      "누적 흐름 기간, 제약 순위, 분포로 무엇이 인도를 늦추는지 확인합니다. 여기에는 개인 순위를 매기는 항목이 없습니다.",
    "tour.s5.title": "아이디어에서 계획으로",
    "tour.s5.summary":
      "아이디어를 등록하고 투표를 받은 뒤 제안을 거쳐 실제 계획으로 진행합니다.",
    "tour.s5.step.1":
      "아이디어를 열고 등록에 아이디어 제목과 제안 설명을 입력합니다. 위쪽 화살표로 투표하며 득표가 많은 아이디어가 먼저 표시됩니다.",
    "tour.s5.step.2":
      "전환 대상을 고르고 제안으로 전환을 선택합니다. 아무도 추진하지 않을 아이디어는 대신 기각할 수 있습니다.",
    "tour.s5.step.3":
      "제안(업무 접수)을 엽니다. 초안은 제출된 뒤 검토를 거쳐 승인되거나 반려됩니다. 중복 여부?로 중복된 수요를 확인합니다.",
    "tour.s5.step.4":
      "승인된 제안에서 승격을 선택합니다. 제안이 계획이 되고, 업무 항목 링크로 해당 계획에 이동합니다.",
    "tour.s6.title": "거버넌스로 계획 이끌기",
    "tour.s6.summary":
      "하나의 패널에 계획의 게이트, 위험, 예산, 효익, 마일스톤, 배정이 모여 있습니다.",
    "tour.s6.step.1": "계획을 열고 거버넌스를 선택합니다.",
    "tour.s6.step.2":
      "게이트 진행에서 결정(승인, 조건부 승인, 보류, 반려)을 고르고 결정 기록을 선택해 다음 게이트로 넘어갑니다.",
    "tour.s6.step.3":
      "새 위험을 제기하고 커지면 에스컬레이션합니다. 분류와 계획 금액이 있는 예산 항목을 추가하고 효익을 선언한 뒤, 발생하는 대로 실현 처리합니다.",
    "tour.s6.step.4":
      "마일스톤을 추가하고 완료 처리하며, 배정하기로 인력에 역량을 배정합니다. 일정 링크는 날짜와 의존 관계를 그려 줍니다.",
    "signin.sso": "SSO로 로그인",
    "signin.oidc": "{provider}(으)로 로그인",
    "signin.oidcError": "로그인이 완료되지 않았습니다. 다시 시도하세요.",
    "signin.oidcDenied": "로그인이 취소되었거나 조직에서 허용하지 않습니다.",
    "signin.oidcUnavailable":
      "로그인 서비스에 연결할 수 없습니다. 나중에 다시 시도하세요.",
  },
  "pt-001": {
    "nav.merge": "Mesclar",
    "merge.title": "Mesclar planos",
    "merge.mainId": "ID do plano mantido",
    "merge.mainIdHint": "O plano que é mantido.",
    "merge.dupId": "ID do plano duplicado",
    "merge.dupIdHint": "O plano incorporado e excluído de forma reversível.",
    "merge.reason": "Motivo",
    "merge.reasonHint": "Opcional; registrado no histórico de mesclagens.",
    "merge.reasonPlaceholder": "Duplicidade confirmada",
    "merge.loadPreview": "Carregar pré-visualização",
    "merge.merging": "Mesclando…",
    "merge.merge": "Mesclar",
    "merge.bothIdsRequired": "Os dois IDs de plano são obrigatórios.",
    "merge.mustDiffer":
      "O plano mantido e o plano duplicado devem ser diferentes.",
    "merge.preview": "Pré-visualização",
    "merge.main": "Plano mantido",
    "merge.duplicate": "Plano duplicado",
    "merge.completed": "Mesclagem concluída",
    "merge.viewMain": "Ver plano mantido",
    "merge.recent": "Mesclagens recentes",
    "merge.recentEmpty": "Nenhuma mesclagem registrada ainda.",
    "merge.mergedAt": "Mesclado em",
    "merge.actor": "Autor",
    "merge.tooLong":
      "Em conjunto, os dois planos contêm mais do que um plano pode conter, por exemplo demasiadas palavras-chave ou nomes alternativos. Encurte um deles e volte a fundir.",
    "merge.linked":
      "Os planos não foram fundidos: outros planos estão ligados ao plano duplicado ou às suas tarefas. Remova primeiro essas ligações e volte a fundir.",
    "merge.confirm":
      "Mesclar {dup} em {main}? O duplicado é excluído de forma reversível.",
    "ppm.nav.engineering": "Engenharia",
    "ppm.nav.calendar": "Calendário",
    "ppm.common.board": "Quadro",
    "ppm.nav.board": "Quadro",
    "ppm.nav.auditor": "Auditoria",
    "ppm.nav.compliance": "Conformidade",
    "ppm.nav.risk": "Risco",
    "ppm.nav.security": "Segurança",
    "ppm.nav.regulator": "Regulador",
    "ppm.nav.executive": "Executivo",
    "ppm.nav.financials": "Finanças",
    "ppm.nav.technology": "Tecnologia",
    "ppm.nav.gantt": "Gantt",
    "brand.name": "Main X · Planos",
    "nav.toggle": "Alternar navegação",
    "nav.cases": "Planos",
    "nav.newCase": "Novo plano",
    "chrome.language": "Idioma",
    "nav.share": "Compartilhar",
    "nav.text_size": "Tamanho do texto",
    "share.copy_link": "Copiar link",
    "share.copied": "Link copiado",
    "share.copy_failed": "Não foi possível copiar — copie da barra de endereço",
    "chrome.theme": "Tema",
    "chrome.theme_system": "Seguir este dispositivo",
    "session.title": "Sessão",
    "session.tokenAttached": "Token anexado.",
    "session.clearToken": "Limpar token",
    "session.noToken": "Sem token.",
    "session.signIn": "Entrar",
    "session.pasteToken": "Colar um token",
    "session.accessToken": "Token de acesso",
    "session.pastePlaceholder": "Cole o token de acesso",
    "session.useToken": "Usar token",
    "session.hint": "Do serviço de autenticação (login por link mágico).",
    "list.title": "Planos",
    "list.new": "Novo",
    "list.loading": "Carregando…",
    "list.empty": "Ainda não há planos.",
    "list.createOne": "Criar um",
    "list.loadFailed": "Falha ao carregar os planos",
    "detail.loading": "Carregando…",
    "detail.notFound": "Não encontrado",
    "detail.caseType": "Tipo:",
    "detail.status": "Status:",
    "detail.priority": "Prioridade:",
    "detail.agency": "Organização responsável:",
    "detail.caseNumber": "Código:",
    "detail.opened": "Plano pai:",
    "detail.subjects": "Etiquetas:",
    "detail.identifiers": "Identificadores:",
    "detail.keywords": "Palavras-chave:",
    "detail.id": "ID:",
    "detail.edit": "Editar",
    "detail.checkDuplicates": "Verificar duplicidades",
    "detail.checking": "Verificando…",
    "detail.checkFailed": "Falha na verificação",
    "detail.delete": "Excluir",
    "detail.potentialDuplicates": "Possíveis duplicidades",
    "detail.noneAboveThreshold": "Nenhuma acima do limite de correspondência.",
    "new.title": "Novo plano",
    "new.create": "Criar",
    "edit.title": "Editar plano",
    "edit.loading": "Carregando…",
    "edit.notFound": "Não encontrado",
    "edit.saveChanges": "Salvar alterações",
    "form.title": "Nome",
    "form.caseType": "Tipo",
    "form.status": "Status",
    "form.priority": "Prioridade",
    "form.caseNumber": "Código",
    "form.openedDate": "Plano pai (pid)",
    "form.agencyId": "ID da organização responsável",
    "form.agencyName": "Nome da organização responsável",
    "form.alternateTitles": "Títulos alternativos",
    "form.subjects": "Etiquetas",
    "form.keywords": "Palavras-chave",
    "form.sameAs": "URLs equivalentes (same-as)",
    "form.languages": "Idioma",
    "form.commaSeparated": "(separados por vírgula)",
    "form.commaSeparatedIso": "(uma etiqueta de idioma, como en ou pt)",
    "form.identifiers": "Identificadores",
    "form.valuePlaceholder": "valor",
    "form.remove": "Remover",
    "form.addIdentifier": "+ Adicionar identificador",
    "form.empty": "—",
    "form.save": "Salvar",
    "form.saving": "Salvando…",
    "form.titleRequired": "O nome é obrigatório.",
    "form.saveFailed": "Falha ao salvar",
    "form.sessionEnded":
      "Sua sessão terminou. O que você digitou continua aqui: entre novamente em uma nova aba e depois salve.",
    "form.signInNewTab": "Entrar novamente (abre uma nova aba)",
    "form.leaveUnsaved":
      "Há alterações não salvas. Sair desta página mesmo assim?",
    "ppm.nav.dashboard": "Painel",
    "ppm.nav.proposals": "Propostas",
    "ppm.nav.ideas": "Ideias",
    "ppm.nav.scenarios": "Cenários",
    "ppm.nav.objectives": "Objetivos",
    "ppm.nav.capacity": "Capacidade",
    "ppm.nav.reports": "Relatórios",
    "ppm.common.loadFailed": "falha ao carregar",
    "ppm.common.actionFailed": "falha na ação",
    "ppm.common.loading": "Carregando…",
    "ppm.common.asOf": "em",
    "ppm.common.governance": "Governança",
    "ppm.common.schedule": "Cronograma",
    "ppm.dashboard.title": "Painel do portfólio",
    "ppm.dashboard.workItems": "itens de trabalho",
    "ppm.dashboard.openProposals": "propostas abertas",
    "ppm.dashboard.materializedRisks": "riscos materializados",
    "ppm.dashboard.exposure": "exposição a riscos abertos",
    "ppm.dashboard.violations": "violações de cronograma",
    "ppm.dashboard.overAllocated": "pessoas superalocadas",
    "ppm.dashboard.collection": "Coleção",
    "ppm.dashboard.total": "Total",
    "ppm.dashboard.red": "Vermelho",
    "ppm.dashboard.amber": "Âmbar",
    "ppm.dashboard.green": "Verde",
    "ppm.dashboard.stages": "Etapas",
    "ppm.proposals.title": "Entrada de trabalho",
    "ppm.proposals.formTitle": "Título da proposta",
    "ppm.proposals.formSummary": "Resumo",
    "ppm.proposals.requested": "Solicitado (unidades principais)",
    "ppm.proposals.open": "Abrir proposta",
    "ppm.proposals.filter": "Filtro:",
    "ppm.proposals.allOpen": "todas abertas",
    "ppm.proposals.duplicates": "duplicidades?",
    "ppm.proposals.noDuplicates": "Nenhuma demanda duplicada encontrada.",
    "ppm.proposals.workItem": "item de trabalho",
    "ppm.ideas.title": "Ideias",
    "ppm.ideas.formTitle": "Título da ideia",
    "ppm.ideas.formPitch": "Apresentação",
    "ppm.ideas.capture": "Registrar",
    "ppm.ideas.convertTarget": "Destino da conversão:",
    "ppm.ideas.toProposal": "Para proposta",
    "ppm.ideas.dismiss": "Descartar",
    "ppm.ideas.empty": "Nenhuma ideia aberta — registre uma acima.",
    "ppm.scenarios.title": "Planejamento de cenários",
    "ppm.scenarios.name": "Nome do cenário",
    "ppm.scenarios.cap": "Limite de orçamento (principal)",
    "ppm.scenarios.create": "Criar",
    "ppm.scenarios.evaluate": "Avaliar",
    "ppm.scenarios.commit": "Confirmar",
    "ppm.scenarios.feasible": "viável",
    "ppm.scenarios.exposure": "exposição",
    "ppm.scenarios.alignment": "alinhamento",
    "ppm.objectives.title": "Objetivos (OKRs)",
    "ppm.objectives.formTitle": "Título do objetivo",
    "ppm.objectives.register": "Registrar",
    "ppm.objectives.alignment": "Alinhamento",
    "ppm.objectives.totalWeight": "peso total",
    "ppm.objectives.mapHint":
      "Associe itens a objetivos no painel de governança de cada item.",
    "ppm.capacity.title": "Capacidade de recursos",
    "ppm.capacity.person": "Pessoa",
    "ppm.capacity.allocated": "Alocado",
    "ppm.capacity.load": "Carga",
    "ppm.capacity.apply": "Aplicar",
    "ppm.capacity.empty":
      "Nenhuma alocação ainda — adicione-as no painel de governança de um item.",
    "ppm.reports.title": "Relatórios",
    "ppm.reports.name": "Nome do relatório",
    "ppm.reports.save": "Salvar",
    "ppm.reports.run": "Executar",
    "ppm.reports.rows": "linhas",
    "ppm.gov.title": "Governança",
    "ppm.gov.backToItem": "← voltar ao item de trabalho",
    "ppm.gov.gates": "Percurso de portões",
    "ppm.gov.recordDecision": "Registrar decisão",
    "ppm.gov.journeyComplete": "Percurso de portões concluído.",
    "ppm.gov.risks": "Riscos",
    "ppm.gov.raise": "Levantar",
    "ppm.gov.escalate": "escalar",
    "ppm.gov.budget": "Orçamento",
    "ppm.gov.addLine": "Adicionar linha",
    "ppm.gov.benefits": "Benefícios",
    "ppm.gov.declare": "Declarar",
    "ppm.gov.realize": "realizar",
    "ppm.gov.objectives": "Objetivos",
    "ppm.gov.map": "Associar",
    "ppm.gov.noMappings": "Nenhuma associação de objetivos ainda.",
    "ppm.gov.milestones": "Marcos",
    "ppm.gov.add": "Adicionar",
    "ppm.gov.complete": "concluir",
    "ppm.gov.overdue": "atrasado",
    "ppm.gov.done": "concluído",
    "ppm.gov.allocations": "Alocações",
    "ppm.gov.allocate": "Alocar",
    "ppm.schedule.title": "Cronograma do portfólio",
    "ppm.schedule.dependencies": "Dependências",
    "ppm.schedule.undated": "sem data",
    "ppm.schedule.critical": "crítico",
    "ppm.schedule.portfoliosOnly":
      "Os cronogramas são desenhados por portfólio agregador.",
    "auth.signin": "Entrar",
    "auth.signout": "Sair",
    "share.email": "Enviar link por e-mail",
    "share.linkedin": "Compartilhar no LinkedIn",
    "share.reddit": "Compartilhar no Reddit",
    "share.bluesky": "Compartilhar no Bluesky",
    "share.mastodon": "Compartilhar no Mastodon",
    "splash.hero.secondary": "Veja o que há dentro",
    "splash.benefits.title": "Por que as equipes escolhem",
    "splash.features.title": "O que você pode fazer",
    "splash.trust.title": "Feito para a confiança",
    "splash.trust.1.title": "Login sem senha",
    "splash.trust.1.body":
      "Um link mágico enviado ao seu e-mail: nenhuma senha para vazar ou reutilizar.",
    "splash.trust.2.title": "Permissões baseadas em atributos",
    "splash.trust.2.body":
      "Regras detalhadas decidem quem pode ler, gravar, mesclar ou excluir.",
    "splash.trust.3.title": "Trilha de auditoria à prova de adulteração",
    "splash.trust.3.body":
      "Um histórico somente de acréscimo registra cada alteração e quem a fez.",
    "splash.trust.4.title": "Controles de privacidade",
    "splash.trust.4.body":
      "Detalhes sensíveis são ocultados, a menos que você tenha direito de vê-los.",
    "splash.trust.5.title": "Padrões abertos",
    "splash.trust.5.body":
      "REST com OpenAPI e HL7 FHIR onde os sistemas de saúde precisam.",
    "splash.trust.6.title": "Fala o seu idioma",
    "splash.trust.6.body":
      "Árabe, chinês, inglês, francês, alemão, hindi, espanhol e galês.",
    "splash.cta.title": "Pronto para começar?",
    "splash.cta.body":
      "Entre com um link mágico enviado ao seu e-mail. Não precisa de senha.",
    "splash.hero.title": "Todos os planos, uma visão conectada",
    "splash.hero.subtitle":
      "Gerencie portfólios, projetos e produtos em uma única árvore recursiva de planos, da primeira ideia à entrega, com governança, cronogramas e trilha de auditoria incorporados.",
    "splash.benefits.1.title": "Uma árvore de planos",
    "splash.benefits.1.body":
      "Todo plano pode conter qualquer outro, de um portfólio inteiro até uma única tarefa.",
    "splash.benefits.2.title": "Saúde num relance",
    "splash.benefits.2.body":
      "Painéis consolidam o status de etapa, risco e orçamento de todos os planos.",
    "splash.benefits.3.title": "Menos planos duplicados",
    "splash.benefits.3.body":
      "A correspondência sinaliza um provável plano duplicado ao criá-lo, e a mesclagem mantém apenas um.",
    "splash.benefits.4.title": "Decisões com evidências",
    "splash.benefits.4.body":
      "As visões executiva, financeira e de tecnologia mostram o que precisa de atenção agora.",
    "splash.benefits.5.title": "Trabalho que flui",
    "splash.benefits.5.body":
      "Quadros Kanban e gráficos de burndown mostram o progresso real, não um status otimista.",
    "splash.benefits.6.title": "Da ideia à entrega",
    "splash.benefits.6.body":
      "Ideias viram propostas e depois planos, por um fluxo que todos podem ver.",
    "splash.features.1.title": "Planos recursivos",
    "splash.features.1.body":
      "Um rótulo de tipo opcional e um vínculo com o pai, com consolidação em todos os níveis.",
    "splash.features.2.title": "Quadros de tarefas",
    "splash.features.2.body":
      "Um quadro Kanban, sprints e um burndown fiel para cada plano.",
    "splash.features.3.title": "Governança",
    "splash.features.3.body":
      "Portões de etapa, riscos, linhas de orçamento, benefícios e marcos em um só painel.",
    "splash.features.4.title": "Cronograma e Gantt",
    "splash.features.4.body":
      "Planos filhos com datas, dependências e o caminho crítico em um gráfico de Gantt.",
    "splash.features.5.title": "Entrada e cenários",
    "splash.features.5.body":
      "Registre ideias, vote em propostas e compare portfólios hipotéticos.",
    "splash.features.6.title": "Objetivos e capacidade",
    "splash.features.6.body":
      "Alinhe planos aos OKRs e veja a carga por pessoa, com a superalocação sinalizada.",
    "nav.tour": "Visita guiada",
    "splash.hero.tour": "Faça a visita guiada",
    "tour.head": "Faça a visita guiada",
    "tour.toc": "Nesta página",
    "tour.open": "Abrir esta tela",
    "tour.top": "Voltar ao topo",
    "tour.start.title": "Antes de começar",
    "tour.start.summary":
      "Você precisa de uma conta para trabalhar com dados reais. Entrar leva menos de um minuto e não exige senha.",
    "tour.start.step.1":
      "Escolha Entrar no canto superior direito e informe seu endereço de e-mail.",
    "tour.start.step.2":
      "Abra o link mágico que enviamos por e-mail. Ele funciona uma vez e expira rápido.",
    "tour.start.step.3":
      "Você volta ao aplicativo já conectado, sem nada para lembrar ou redefinir.",
    "tour.start.step.4":
      "Use os botões ao lado de Entrar para mudar o tema, o idioma e o tamanho do texto, ou para compartilhar a página.",
    "tour.intro":
      "Um passo a passo guiado do registro de planos: como criar um plano, operar seu quadro de entrega, ler seu fluxo, levar uma ideia até um plano e conduzi-lo pela governança.",
    "tour.s1.title": "Criar um plano",
    "tour.s1.summary":
      "Registre um plano com nome, um rótulo de tipo opcional e um pai, para que ele fique na única árvore de planos.",
    "tour.s1.step.1":
      "Abra Planos e escolha Novo (ou vá direto ao formulário de novo plano).",
    "tour.s1.step.2":
      "Preencha Nome, que é obrigatório, depois escolha Tipo, Status e Prioridade (opcionais) e adicione Código, Organização responsável, etiquetas e palavras-chave.",
    "tour.s1.step.3":
      "Defina Portfólio pai (pid) para colocar o plano dentro de outro plano e adicione os identificadores que você já tiver.",
    "tour.s1.step.4":
      "Escolha Criar. O plano é salvo e você chega à página de detalhes dele.",
    "tour.s2.title": "Encontrar um plano e lidar com duplicidades",
    "tour.s2.summary":
      "Filtre a lista de planos, abra um registro e verifique se ele repete outro plano antes de mesclá-lo.",
    "tour.s2.step.1":
      "Em Planos, use o filtro da grade para restringir a lista por Nome e abra um plano para ver seu Tipo, Status, Código, Organização responsável, etiquetas e identificadores.",
    "tour.s2.step.2":
      "Na página de detalhes, escolha Verificar duplicidades. As prováveis correspondências aparecem em Possíveis duplicidades, com suas pontuações.",
    "tour.s2.step.3":
      "Abra o plano correspondente para comparar os dois e use Editar para corrigir qualquer um dos registros.",
    "tour.s2.step.4":
      "Em Mesclar, informe o ID do plano mantido e o ID do plano duplicado, escolha Carregar pré-visualização e depois Mesclar. O duplicado é excluído de forma reversível e listado em Mesclagens recentes.",
    "tour.s3.title": "Operar o quadro de entrega",
    "tour.s3.summary":
      "Cada plano tem um quadro Kanban, com sprints e um burndown, para acompanhar suas tarefas.",
    "tour.s3.step.1": "Abra um plano e escolha Quadro.",
    "tour.s3.step.2":
      "Informe o título da Nova tarefa, pontos de história opcionais e uma sprint, e escolha Adicionar tarefa.",
    "tour.s3.step.3":
      "Arraste um cartão entre A fazer, Em andamento, Em revisão, Concluído e Bloqueado. Cada arrasto é salvo como uma mudança de status.",
    "tour.s3.step.4":
      "Em Sprints, informe um Nome da sprint com data de início e de término e escolha Adicionar sprint. Selecione-a para ver o burndown e use as seções de reunião diária, notas de retrospectiva e velocidade.",
    "tour.s4.title": "Ler o fluxo de um plano",
    "tour.s4.summary":
      "A análise baseada no tempo mostra para onde vai o tempo de calendário de um plano, e não apenas quão ocupadas as pessoas estão.",
    "tour.s4.step.1": "Abra um plano e escolha Fluxo.",
    "tour.s4.step.2":
      "Leia primeiro os blocos de destaque: Expectativa de nível de serviço, Eficiência de fluxo, Rendimento na primeira passagem e Trabalho em andamento.",
    "tour.s4.step.3":
      "Verifique Envelhecimento do trabalho em andamento para itens que esperaram mais que o previsto e depois veja Bloqueado e Retrabalho.",
    "tour.s4.step.4":
      "Use a janela de Fluxo cumulativo, o ranking de Restrições e as Distribuições para ver o que está atrasando a entrega. Nada aqui classifica pessoas individualmente.",
    "tour.s5.title": "Da ideia ao plano",
    "tour.s5.summary":
      "Registre uma ideia, deixe as pessoas votarem e leve-a por uma proposta até virar um plano de verdade.",
    "tour.s5.step.1":
      "Abra Ideias e use Registrar com um Título da ideia e uma Apresentação. As pessoas votam com a seta para cima, e as ideias mais votadas vêm primeiro.",
    "tour.s5.step.2":
      "Escolha um Destino da conversão e selecione Para proposta. Uma ideia que ninguém vai executar pode ser descartada.",
    "tour.s5.step.3":
      "Abra Propostas (entrada de trabalho). Um rascunho é enviado, depois revisado e então aprovado ou rejeitado. Use duplicidades? para verificar demanda repetida.",
    "tour.s5.step.4":
      "Escolha promover em uma proposta aprovada. Ela vira um plano, e o link do item de trabalho leva você até ele.",
    "tour.s6.title": "Conduzir um plano com a governança",
    "tour.s6.summary":
      "Um painel reúne os portões, riscos, orçamento, benefícios, marcos e alocações de um plano.",
    "tour.s6.step.1": "Abra um plano e escolha Governança.",
    "tour.s6.step.2":
      "Em Percurso de portões, escolha uma decisão (aprovado, aprovado com condições, em espera ou rejeitado) e Registrar decisão para avançar ao próximo portão.",
    "tour.s6.step.3":
      "Levante um Novo risco e escale-o se ele crescer. Adicione Linhas de orçamento com categoria e valor planejado, declare Benefícios e depois realize-os conforme chegam.",
    "tour.s6.step.4":
      "Adicione Marcos, marque-os como concluídos e use Alocar para dar capacidade às pessoas. O link Cronograma desenha as datas e dependências.",
    "signin.sso": "Entrar com SSO",
    "signin.oidc": "Entrar com {provider}",
    "signin.oidcError": "O login não foi concluído. Tente novamente.",
    "signin.oidcDenied":
      "O login foi cancelado ou não é permitido pela sua organização.",
    "signin.oidcUnavailable":
      "Não foi possível acessar o serviço de login. Tente novamente mais tarde.",
  },
  "ru-001": {
    "nav.merge": "Слияние",
    "merge.title": "Слияние планов",
    "merge.mainId": "Идентификатор сохраняемого плана",
    "merge.mainIdHint": "План, который будет сохранён.",
    "merge.dupId": "Идентификатор плана-дубликата",
    "merge.dupIdHint":
      "План, который включается в сохраняемый и помечается как удалённый.",
    "merge.reason": "Причина",
    "merge.reasonHint": "Необязательно; записывается в историю слияний.",
    "merge.reasonPlaceholder": "Подтверждённый дубликат",
    "merge.loadPreview": "Загрузить предпросмотр",
    "merge.merging": "Слияние…",
    "merge.merge": "Объединить",
    "merge.bothIdsRequired": "Необходимо указать оба идентификатора планов.",
    "merge.mustDiffer": "Сохраняемый план и дубликат должны различаться.",
    "merge.preview": "Предпросмотр",
    "merge.main": "Сохраняемый план",
    "merge.duplicate": "План-дубликат",
    "merge.completed": "Слияние завершено",
    "merge.viewMain": "Открыть сохраняемый план",
    "merge.recent": "Последние слияния",
    "merge.recentEmpty": "Слияний пока не зарегистрировано.",
    "merge.mergedAt": "Время слияния",
    "merge.actor": "Исполнитель",
    "merge.tooLong":
      "Вместе два плана содержат больше, чем допускается для одного плана, например слишком много ключевых слов или альтернативных названий. Сократите один из них и повторите объединение.",
    "merge.linked":
      "Планы не объединены: с планом-дубликатом или с его задачами связаны другие планы. Сначала удалите эти связи, затем повторите объединение.",
    "merge.confirm":
      "Объединить {dup} с {main}? Дубликат будет помечен как удалённый.",
    "ppm.nav.engineering": "Инженерия",
    "ppm.nav.calendar": "Календарь",
    "ppm.common.board": "Доска",
    "ppm.nav.board": "Доска",
    "ppm.nav.auditor": "Аудитор",
    "ppm.nav.compliance": "Соответствие требованиям",
    "ppm.nav.risk": "Риски",
    "ppm.nav.security": "Безопасность",
    "ppm.nav.regulator": "Регулятор",
    "ppm.nav.executive": "Руководство",
    "ppm.nav.financials": "Финансы",
    "ppm.nav.technology": "Технологии",
    "ppm.nav.gantt": "Диаграмма Ганта",
    "brand.name": "Main X · Планы",
    "nav.toggle": "Показать или скрыть навигацию",
    "nav.cases": "Планы",
    "nav.newCase": "Новый план",
    "chrome.language": "Язык",
    "nav.share": "Поделиться",
    "nav.text_size": "Размер текста",
    "share.copy_link": "Копировать ссылку",
    "share.copied": "Ссылка скопирована",
    "share.copy_failed":
      "Не удалось скопировать — скопируйте ссылку из адресной строки",
    "chrome.theme": "Тема",
    "chrome.theme_system": "Как на устройстве",
    "session.title": "Сеанс",
    "session.tokenAttached": "Токен прикреплён.",
    "session.clearToken": "Удалить токен",
    "session.noToken": "Токена нет.",
    "session.signIn": "Войти",
    "session.pasteToken": "Вставить токен",
    "session.accessToken": "Токен доступа",
    "session.pastePlaceholder": "Вставьте токен доступа",
    "session.useToken": "Использовать токен",
    "session.hint": "Из службы аутентификации (вход по волшебной ссылке).",
    "list.title": "Планы",
    "list.new": "Создать",
    "list.loading": "Загрузка…",
    "list.empty": "Планов пока нет.",
    "list.createOne": "Создать план",
    "list.loadFailed": "Не удалось загрузить планы",
    "detail.loading": "Загрузка…",
    "detail.notFound": "Не найдено",
    "detail.caseType": "Вид:",
    "detail.status": "Статус:",
    "detail.priority": "Приоритет:",
    "detail.agency": "Организация-владелец:",
    "detail.caseNumber": "Код:",
    "detail.opened": "Родительский план:",
    "detail.subjects": "Теги:",
    "detail.identifiers": "Идентификаторы:",
    "detail.keywords": "Ключевые слова:",
    "detail.id": "ID:",
    "detail.edit": "Изменить",
    "detail.checkDuplicates": "Проверить на дубликаты",
    "detail.checking": "Проверка…",
    "detail.checkFailed": "Проверка не удалась",
    "detail.delete": "Удалить",
    "detail.potentialDuplicates": "Возможные дубликаты",
    "detail.noneAboveThreshold": "Выше порога совпадения ничего нет.",
    "new.title": "Новый план",
    "new.create": "Создать",
    "edit.title": "Изменить план",
    "edit.loading": "Загрузка…",
    "edit.notFound": "Не найдено",
    "edit.saveChanges": "Сохранить изменения",
    "form.title": "Название",
    "form.caseType": "Вид",
    "form.status": "Статус",
    "form.priority": "Приоритет",
    "form.caseNumber": "Код",
    "form.openedDate": "Родительский план (pid)",
    "form.agencyId": "Идентификатор организации-владельца",
    "form.agencyName": "Название организации-владельца",
    "form.alternateTitles": "Альтернативные названия",
    "form.subjects": "Теги",
    "form.keywords": "Ключевые слова",
    "form.sameAs": "URL-адреса «то же, что»",
    "form.languages": "Язык",
    "form.commaSeparated": "(через запятую)",
    "form.commaSeparatedIso": "(один тег языка, например en или ru)",
    "form.identifiers": "Идентификаторы",
    "form.valuePlaceholder": "значение",
    "form.remove": "Удалить",
    "form.addIdentifier": "+ Добавить идентификатор",
    "form.empty": "—",
    "form.save": "Сохранить",
    "form.saving": "Сохранение…",
    "form.titleRequired": "Необходимо указать название.",
    "form.saveFailed": "Не удалось сохранить",
    "form.sessionEnded":
      "Ваш сеанс завершён. Введённые данные сохранены на странице: войдите снова в новой вкладке, затем сохраните.",
    "form.signInNewTab": "Войти снова (откроется новая вкладка)",
    "form.leaveUnsaved":
      "Есть несохранённые изменения. Всё равно покинуть страницу?",
    "ppm.nav.dashboard": "Панель",
    "ppm.nav.proposals": "Предложения",
    "ppm.nav.ideas": "Идеи",
    "ppm.nav.scenarios": "Сценарии",
    "ppm.nav.objectives": "Цели",
    "ppm.nav.capacity": "Мощности",
    "ppm.nav.reports": "Отчёты",
    "ppm.common.loadFailed": "не удалось загрузить",
    "ppm.common.actionFailed": "не удалось выполнить действие",
    "ppm.common.loading": "Загрузка…",
    "ppm.common.asOf": "по состоянию на",
    "ppm.common.governance": "Управление",
    "ppm.common.schedule": "Расписание",
    "ppm.dashboard.title": "Панель портфеля",
    "ppm.dashboard.workItems": "рабочих элементов",
    "ppm.dashboard.openProposals": "открытых предложений",
    "ppm.dashboard.materializedRisks": "наступивших рисков",
    "ppm.dashboard.exposure": "открытая подверженность рискам",
    "ppm.dashboard.violations": "нарушений расписания",
    "ppm.dashboard.overAllocated": "перегруженных сотрудников",
    "ppm.dashboard.collection": "Набор",
    "ppm.dashboard.total": "Итого",
    "ppm.dashboard.red": "Красный",
    "ppm.dashboard.amber": "Жёлтый",
    "ppm.dashboard.green": "Зелёный",
    "ppm.dashboard.stages": "Этапы",
    "ppm.proposals.title": "Приём работ",
    "ppm.proposals.formTitle": "Название предложения",
    "ppm.proposals.formSummary": "Краткое описание",
    "ppm.proposals.requested": "Запрошено (в основных единицах)",
    "ppm.proposals.open": "Открыть предложение",
    "ppm.proposals.filter": "Фильтр:",
    "ppm.proposals.allOpen": "все открытые",
    "ppm.proposals.duplicates": "дубликаты?",
    "ppm.proposals.noDuplicates": "Дублирующих запросов не найдено.",
    "ppm.proposals.workItem": "рабочий элемент",
    "ppm.ideas.title": "Идеи",
    "ppm.ideas.formTitle": "Название идеи",
    "ppm.ideas.formPitch": "Обоснование",
    "ppm.ideas.capture": "Зафиксировать",
    "ppm.ideas.convertTarget": "Преобразовать в:",
    "ppm.ideas.toProposal": "В предложение",
    "ppm.ideas.dismiss": "Отклонить",
    "ppm.ideas.empty": "Открытых идей нет — зафиксируйте идею выше.",
    "ppm.scenarios.title": "Планирование сценариев",
    "ppm.scenarios.name": "Название сценария",
    "ppm.scenarios.cap": "Лимит бюджета (в основных единицах)",
    "ppm.scenarios.create": "Создать",
    "ppm.scenarios.evaluate": "Оценить",
    "ppm.scenarios.commit": "Зафиксировать",
    "ppm.scenarios.feasible": "осуществимо",
    "ppm.scenarios.exposure": "подверженность рискам",
    "ppm.scenarios.alignment": "согласованность",
    "ppm.objectives.title": "Цели (OKR)",
    "ppm.objectives.formTitle": "Название цели",
    "ppm.objectives.register": "Зарегистрировать",
    "ppm.objectives.alignment": "Согласованность",
    "ppm.objectives.totalWeight": "общий вес",
    "ppm.objectives.mapHint":
      "Привязывайте элементы к целям на панели управления каждого элемента.",
    "ppm.capacity.title": "Мощности ресурсов",
    "ppm.capacity.person": "Сотрудник",
    "ppm.capacity.allocated": "Назначено",
    "ppm.capacity.load": "Загрузка",
    "ppm.capacity.apply": "Применить",
    "ppm.capacity.empty":
      "Назначений пока нет — добавьте их на панели управления элемента.",
    "ppm.reports.title": "Отчёты",
    "ppm.reports.name": "Название отчёта",
    "ppm.reports.save": "Сохранить",
    "ppm.reports.run": "Запустить",
    "ppm.reports.rows": "строк",
    "ppm.gov.title": "Управление",
    "ppm.gov.backToItem": "← назад к рабочему элементу",
    "ppm.gov.gates": "Прохождение контрольных точек",
    "ppm.gov.recordDecision": "Записать решение",
    "ppm.gov.journeyComplete": "Все контрольные точки пройдены.",
    "ppm.gov.risks": "Риски",
    "ppm.gov.raise": "Зарегистрировать",
    "ppm.gov.escalate": "эскалировать",
    "ppm.gov.budget": "Бюджет",
    "ppm.gov.addLine": "Добавить статью",
    "ppm.gov.benefits": "Выгоды",
    "ppm.gov.declare": "Заявить",
    "ppm.gov.realize": "реализовать",
    "ppm.gov.objectives": "Цели",
    "ppm.gov.map": "Привязать",
    "ppm.gov.noMappings": "Привязок к целям пока нет.",
    "ppm.gov.milestones": "Вехи",
    "ppm.gov.add": "Добавить",
    "ppm.gov.complete": "завершена",
    "ppm.gov.overdue": "просрочена",
    "ppm.gov.done": "выполнено",
    "ppm.gov.allocations": "Назначения",
    "ppm.gov.allocate": "Назначить",
    "ppm.schedule.title": "Расписание портфеля",
    "ppm.schedule.dependencies": "Зависимости",
    "ppm.schedule.undated": "без дат",
    "ppm.schedule.critical": "критический",
    "ppm.schedule.portfoliosOnly":
      "Расписания строятся для каждого объединяющего портфеля.",
    "auth.signin": "Войти",
    "auth.signout": "Выйти",
    "share.email": "Отправить ссылку по электронной почте",
    "share.linkedin": "Поделиться в LinkedIn",
    "share.reddit": "Поделиться в Reddit",
    "share.bluesky": "Поделиться в Bluesky",
    "share.mastodon": "Поделиться в Mastodon",
    "splash.hero.secondary": "Посмотреть, что внутри",
    "splash.benefits.title": "Почему команды выбирают PPM",
    "splash.features.title": "Что можно делать",
    "splash.trust.title": "Создано для доверия",
    "splash.trust.1.title": "Вход без пароля",
    "splash.trust.1.body":
      "Волшебная ссылка приходит на вашу электронную почту: пароль нельзя ни утерять, ни использовать повторно.",
    "splash.trust.2.title": "Права на основе атрибутов",
    "splash.trust.2.body":
      "Детальные правила определяют, кто может читать, изменять, объединять или удалять.",
    "splash.trust.3.title": "Журнал аудита с защитой от подделки",
    "splash.trust.3.body":
      "История, допускающая только добавление записей, фиксирует каждое изменение и его автора.",
    "splash.trust.4.title": "Средства защиты конфиденциальности",
    "splash.trust.4.body":
      "Чувствительные сведения скрыты, если у вас нет права их видеть.",
    "splash.trust.5.title": "Открытые стандарты",
    "splash.trust.5.body":
      "REST с OpenAPI и HL7 FHIR там, где это нужно системам здравоохранения.",
    "splash.trust.6.title": "Говорит на вашем языке",
    "splash.trust.6.body":
      "Арабский, китайский, английский, французский, немецкий, хинди, испанский и валлийский.",
    "splash.cta.title": "Готовы начать?",
    "splash.cta.body":
      "Войдите по волшебной ссылке, отправленной на вашу электронную почту. Пароль не нужен.",
    "splash.hero.title": "Все планы в едином связанном виде",
    "splash.hero.subtitle":
      "Управляйте портфелями, проектами и продуктами в одном рекурсивном дереве планов от первой идеи до реализации. Управление, расписания и журнал аудита встроены.",
    "splash.benefits.1.title": "Единое дерево планов",
    "splash.benefits.1.body":
      "Любой план может содержать любой другой: от целого портфеля до отдельной задачи.",
    "splash.benefits.2.title": "Состояние с первого взгляда",
    "splash.benefits.2.body":
      "Панели сводят состояние этапов, рисков и бюджета по всем планам.",
    "splash.benefits.3.title": "Меньше дублирующихся планов",
    "splash.benefits.3.body":
      "Сопоставление отмечает вероятный дубликат плана при его создании, а слияние оставляет один.",
    "splash.benefits.4.title": "Решения, основанные на данных",
    "splash.benefits.4.body":
      "Представления для руководства, финансов и технологий показывают, что требует внимания сейчас.",
    "splash.benefits.5.title": "Работа без задержек",
    "splash.benefits.5.body":
      "Канбан-доски и диаграммы сгорания показывают реальный прогресс, а не желаемый статус.",
    "splash.benefits.6.title": "От идеи до реализации",
    "splash.benefits.6.body":
      "Идеи становятся предложениями, затем планами в процессе, который виден всем.",
    "splash.features.1.title": "Рекурсивные планы",
    "splash.features.1.body":
      "Необязательная метка вида и ссылка на родителя со сводкой на каждом уровне.",
    "splash.features.2.title": "Доски задач",
    "splash.features.2.body":
      "Канбан-доска, спринты и честная диаграмма сгорания для каждого плана.",
    "splash.features.3.title": "Управление",
    "splash.features.3.body":
      "Контрольные точки, риски, статьи бюджета, выгоды и вехи на одной панели.",
    "splash.features.4.title": "Расписание и диаграмма Ганта",
    "splash.features.4.body":
      "Дочерние планы с датами, зависимости и критический путь на диаграмме Ганта.",
    "splash.features.5.title": "Приём предложений и сценарии",
    "splash.features.5.body":
      "Фиксируйте идеи, голосуйте за предложения и сравнивайте портфели по принципу «что, если».",
    "splash.features.6.title": "Цели и мощности",
    "splash.features.6.body":
      "Согласуйте планы с OKR и смотрите загрузку каждого сотрудника: перегрузка отмечается.",
    "nav.tour": "Обзор",
    "splash.hero.tour": "Пройти обзор",
    "tour.head": "Пройти обзор",
    "tour.toc": "На этой странице",
    "tour.open": "Открыть этот экран",
    "tour.top": "Наверх",
    "tour.start.title": "Перед началом",
    "tour.start.summary":
      "Для работы с реальными данными нужна учётная запись. Вход занимает меньше минуты и не требует пароля.",
    "tour.start.step.1":
      "Выберите «Войти» в правом верхнем углу и введите адрес электронной почты.",
    "tour.start.step.2":
      "Откройте волшебную ссылку из письма. Она работает один раз и быстро истекает.",
    "tour.start.step.3":
      "Вы вернётесь в приложение уже выполнив вход, и ничего не придётся запоминать или сбрасывать.",
    "tour.start.step.4":
      "Кнопки рядом с «Войти» меняют тему, язык и размер текста, а также позволяют поделиться страницей.",
    "tour.intro":
      "Пошаговый обзор реестра планов: как создать план, вести его доску выполнения, читать его поток, провести идею до плана и управлять им через контрольные точки.",
    "tour.s1.title": "Создание плана",
    "tour.s1.summary":
      "Зарегистрируйте план с названием, необязательной меткой вида и родителем, чтобы он встал в единое дерево планов.",
    "tour.s1.step.1":
      "Откройте «Планы» и выберите «Создать» (или сразу перейдите к форме нового плана).",
    "tour.s1.step.2":
      "Заполните обязательное поле «Название», затем выберите необязательные «Вид», «Статус» и «Приоритет» и добавьте «Код», «Организация-владелец», теги и ключевые слова.",
    "tour.s1.step.3":
      "Укажите «Родительский портфель (pid)», чтобы поместить план внутрь другого плана, и добавьте уже имеющиеся идентификаторы.",
    "tour.s1.step.4":
      "Выберите «Создать». План сохранится, и вы попадёте на его страницу.",
    "tour.s2.title": "Поиск плана и работа с дубликатами",
    "tour.s2.summary":
      "Отфильтруйте список планов, откройте запись и проверьте, не повторяет ли она другой план, прежде чем объединять.",
    "tour.s2.step.1":
      "В «Планах» отфильтруйте список по названию с помощью фильтра таблицы, затем откройте план, чтобы увидеть его вид, статус, код, организацию-владельца, теги и идентификаторы.",
    "tour.s2.step.2":
      "На странице плана выберите «Проверить на дубликаты». Вероятные совпадения появятся в разделе «Возможные дубликаты» с оценками.",
    "tour.s2.step.3":
      "Откройте совпавший план, чтобы сравнить два плана, и при необходимости исправьте любую из записей через «Изменить».",
    "tour.s2.step.4":
      "В разделе «Слияние» введите идентификатор сохраняемого плана и идентификатор плана-дубликата, выберите «Загрузить предпросмотр», затем «Объединить». Дубликат будет помечен как удалённый и появится в разделе «Последние слияния».",
    "tour.s3.title": "Ведение доски выполнения",
    "tour.s3.summary":
      "У каждого плана есть канбан-доска со спринтами и диаграммой сгорания для отслеживания задач.",
    "tour.s3.step.1": "Откройте план и выберите «Доска».",
    "tour.s3.step.2":
      "Введите название новой задачи, при необходимости сторипоинты и спринт, затем выберите «Добавить задачу».",
    "tour.s3.step.3":
      "Перетаскивайте карточку между столбцами «К выполнению», «В работе», «На проверке», «Выполнено» и «Заблокировано». Каждое перетаскивание сохраняется как изменение статуса.",
    "tour.s3.step.4":
      "В разделе «Спринты» введите название спринта с датами начала и окончания и выберите «Добавить спринт». Выберите его, чтобы увидеть диаграмму сгорания, и пользуйтесь разделами планёрки, заметок ретроспективы и скорости.",
    "tour.s4.title": "Чтение потока плана",
    "tour.s4.summary":
      "Анализ по времени показывает, на что уходит календарное время плана, а не только насколько заняты люди.",
    "tour.s4.step.1": "Откройте план и выберите «Поток».",
    "tour.s4.step.2":
      "Сначала прочитайте основные плитки: «Ожидаемый уровень обслуживания», «Эффективность потока», «Выход с первого раза» и «Незавершённая работа».",
    "tour.s4.step.3":
      "Проверьте «Старение незавершённой работы» на элементы, ожидающие дольше обычного, затем посмотрите «Заблокировано» и «Доработка».",
    "tour.s4.step.4":
      "Окно «Накопительный поток», рейтинг ограничений и распределения покажут, что замедляет выполнение. Отдельных людей здесь никто не оценивает.",
    "tour.s5.title": "От идеи к плану",
    "tour.s5.summary":
      "Зафиксируйте идею, дайте людям проголосовать, затем проведите её через предложение до настоящего плана.",
    "tour.s5.step.1":
      "Откройте «Идеи» и воспользуйтесь «Зафиксировать», указав название идеи и обоснование. Люди голосуют стрелкой вверх, и самые популярные идеи идут первыми.",
    "tour.s5.step.2":
      "Выберите «Преобразовать в» и нажмите «В предложение». Идею, по которой никто не будет действовать, можно отклонить.",
    "tour.s5.step.3":
      "Откройте «Предложения» (приём работ). Черновик отправляется, затем рассматривается, затем утверждается или отклоняется. Кнопка «дубликаты?» проверяет, нет ли повторяющегося запроса.",
    "tour.s5.step.4":
      "Выберите «повысить» для утверждённого предложения. Оно станет планом, а ссылка «рабочий элемент» приведёт к нему.",
    "tour.s6.title": "Управление планом через контроль",
    "tour.s6.summary":
      "На одной панели собраны контрольные точки, риски, бюджет, выгоды, вехи и назначения плана.",
    "tour.s6.step.1": "Откройте план и выберите «Управление».",
    "tour.s6.step.2":
      "В разделе «Прохождение контрольных точек» выберите решение (утверждено, утверждено с условиями, приостановлено или отклонено) и «Записать решение», чтобы перейти к следующей контрольной точке.",
    "tour.s6.step.3":
      "Зарегистрируйте новый риск и эскалируйте его, если он растёт. Добавляйте статьи бюджета с категорией и плановой суммой, заявляйте выгоды и затем реализуйте их по мере получения.",
    "tour.s6.step.4":
      "Добавляйте вехи, отмечайте их завершёнными и используйте «Назначить», чтобы выделять людям мощности. Ссылка «Расписание» показывает даты и зависимости.",
    "signin.sso": "Войти через SSO",
    "signin.oidc": "Войти через {provider}",
    "signin.oidcError": "Вход не завершён. Попробуйте ещё раз.",
    "signin.oidcDenied": "Вход был отменён или не разрешён вашей организацией.",
    "signin.oidcUnavailable":
      "Служба входа недоступна. Повторите попытку позже.",
  },
  "vi-001": {
    "nav.merge": "Gộp",
    "merge.title": "Gộp kế hoạch",
    "merge.mainId": "Mã kế hoạch được giữ lại",
    "merge.mainIdHint": "Kế hoạch được giữ lại.",
    "merge.dupId": "Mã kế hoạch trùng lặp",
    "merge.dupIdHint": "Kế hoạch được gộp vào và bị xóa mềm.",
    "merge.reason": "Lý do",
    "merge.reasonHint": "Tùy chọn; được ghi trong lịch sử gộp.",
    "merge.reasonPlaceholder": "Đã xác nhận trùng lặp",
    "merge.loadPreview": "Tải bản xem trước",
    "merge.merging": "Đang gộp…",
    "merge.merge": "Gộp",
    "merge.bothIdsRequired": "Cần có cả hai mã kế hoạch.",
    "merge.mustDiffer":
      "Kế hoạch được giữ lại và kế hoạch trùng lặp phải khác nhau.",
    "merge.preview": "Xem trước",
    "merge.main": "Kế hoạch được giữ lại",
    "merge.duplicate": "Kế hoạch trùng lặp",
    "merge.completed": "Đã gộp xong",
    "merge.viewMain": "Xem kế hoạch được giữ lại",
    "merge.recent": "Các lần gộp gần đây",
    "merge.recentEmpty": "Chưa ghi nhận lần gộp nào.",
    "merge.mergedAt": "Gộp lúc",
    "merge.actor": "Người thực hiện",
    "merge.tooLong":
      "Hai kế hoạch gộp lại chứa nhiều hơn mức một kế hoạch được phép, chẳng hạn quá nhiều từ khóa hoặc tên thay thế. Hãy rút gọn một trong hai rồi gộp lại.",
    "merge.linked":
      "Hai kế hoạch chưa được gộp: có kế hoạch khác liên kết với kế hoạch trùng lặp hoặc với công việc của nó. Hãy gỡ các liên kết đó trước, rồi gộp lại.",
    "merge.confirm": "Gộp {dup} vào {main}? Bản trùng lặp sẽ bị xóa mềm.",
    "ppm.nav.engineering": "Kỹ thuật",
    "ppm.nav.calendar": "Lịch",
    "ppm.common.board": "Bảng",
    "ppm.nav.board": "Ban giám đốc",
    "ppm.nav.auditor": "Kiểm toán viên",
    "ppm.nav.compliance": "Tuân thủ",
    "ppm.nav.risk": "Rủi ro",
    "ppm.nav.security": "An ninh",
    "ppm.nav.regulator": "Cơ quan quản lý",
    "ppm.nav.executive": "Điều hành",
    "ppm.nav.financials": "Tài chính",
    "ppm.nav.technology": "Công nghệ",
    "ppm.nav.gantt": "Gantt",
    "brand.name": "Main X · Kế hoạch",
    "nav.toggle": "Bật/tắt điều hướng",
    "nav.cases": "Kế hoạch",
    "nav.newCase": "Kế hoạch mới",
    "chrome.language": "Ngôn ngữ",
    "nav.share": "Chia sẻ",
    "nav.text_size": "Cỡ chữ",
    "share.copy_link": "Sao chép liên kết",
    "share.copied": "Đã sao chép liên kết",
    "share.copy_failed": "Không thể sao chép — hãy sao chép từ thanh địa chỉ",
    "chrome.theme": "Giao diện",
    "chrome.theme_system": "Theo thiết bị này",
    "session.title": "Phiên",
    "session.tokenAttached": "Đã gắn mã thông báo.",
    "session.clearToken": "Xóa mã thông báo",
    "session.noToken": "Không có mã thông báo.",
    "session.signIn": "Đăng nhập",
    "session.pasteToken": "Dán mã thông báo",
    "session.accessToken": "Mã thông báo truy cập",
    "session.pastePlaceholder": "Dán mã thông báo truy cập",
    "session.useToken": "Dùng mã thông báo",
    "session.hint": "Từ dịch vụ xác thực (đăng nhập bằng liên kết ma thuật).",
    "list.title": "Kế hoạch",
    "list.new": "Mới",
    "list.loading": "Đang tải…",
    "list.empty": "Chưa có kế hoạch nào.",
    "list.createOne": "Tạo một kế hoạch",
    "list.loadFailed": "Không tải được các kế hoạch",
    "detail.loading": "Đang tải…",
    "detail.notFound": "Không tìm thấy",
    "detail.caseType": "Loại:",
    "detail.status": "Trạng thái:",
    "detail.priority": "Ưu tiên:",
    "detail.agency": "Tổ chức sở hữu:",
    "detail.caseNumber": "Mã:",
    "detail.opened": "Kế hoạch cha:",
    "detail.subjects": "Thẻ:",
    "detail.identifiers": "Mã định danh:",
    "detail.keywords": "Từ khóa:",
    "detail.id": "ID:",
    "detail.edit": "Sửa",
    "detail.checkDuplicates": "Kiểm tra trùng lặp",
    "detail.checking": "Đang kiểm tra…",
    "detail.checkFailed": "Kiểm tra thất bại",
    "detail.delete": "Xóa",
    "detail.potentialDuplicates": "Có thể trùng lặp",
    "detail.noneAboveThreshold": "Không có mục nào vượt ngưỡng khớp.",
    "new.title": "Kế hoạch mới",
    "new.create": "Tạo",
    "edit.title": "Sửa kế hoạch",
    "edit.loading": "Đang tải…",
    "edit.notFound": "Không tìm thấy",
    "edit.saveChanges": "Lưu thay đổi",
    "form.title": "Tên",
    "form.caseType": "Loại",
    "form.status": "Trạng thái",
    "form.priority": "Ưu tiên",
    "form.caseNumber": "Mã",
    "form.openedDate": "Kế hoạch cha (pid)",
    "form.agencyId": "ID tổ chức sở hữu",
    "form.agencyName": "Tên tổ chức sở hữu",
    "form.alternateTitles": "Tên thay thế",
    "form.subjects": "Thẻ",
    "form.keywords": "Từ khóa",
    "form.sameAs": "URL tương đương",
    "form.languages": "Ngôn ngữ",
    "form.commaSeparated": "(phân tách bằng dấu phẩy)",
    "form.commaSeparatedIso": "(một thẻ ngôn ngữ, ví dụ en hoặc vi)",
    "form.identifiers": "Mã định danh",
    "form.valuePlaceholder": "giá trị",
    "form.remove": "Gỡ bỏ",
    "form.addIdentifier": "+ Thêm mã định danh",
    "form.empty": "—",
    "form.save": "Lưu",
    "form.saving": "Đang lưu…",
    "form.titleRequired": "Cần có tên.",
    "form.saveFailed": "Lưu thất bại",
    "form.sessionEnded":
      "Phiên của bạn đã kết thúc. Nội dung bạn đã nhập vẫn còn đây: hãy đăng nhập lại trong một thẻ mới, rồi lưu.",
    "form.signInNewTab": "Đăng nhập lại (mở thẻ mới)",
    "form.leaveUnsaved": "Bạn có thay đổi chưa lưu. Vẫn rời khỏi trang này?",
    "ppm.nav.dashboard": "Bảng điều khiển",
    "ppm.nav.proposals": "Đề xuất",
    "ppm.nav.ideas": "Ý tưởng",
    "ppm.nav.scenarios": "Kịch bản",
    "ppm.nav.objectives": "Mục tiêu",
    "ppm.nav.capacity": "Năng lực",
    "ppm.nav.reports": "Báo cáo",
    "ppm.common.loadFailed": "tải thất bại",
    "ppm.common.actionFailed": "thao tác thất bại",
    "ppm.common.loading": "Đang tải…",
    "ppm.common.asOf": "tính đến",
    "ppm.common.governance": "Quản trị",
    "ppm.common.schedule": "Lịch trình",
    "ppm.dashboard.title": "Bảng điều khiển danh mục",
    "ppm.dashboard.workItems": "mục công việc",
    "ppm.dashboard.openProposals": "đề xuất đang mở",
    "ppm.dashboard.materializedRisks": "rủi ro đã xảy ra",
    "ppm.dashboard.exposure": "mức phơi nhiễm rủi ro đang mở",
    "ppm.dashboard.violations": "vi phạm lịch trình",
    "ppm.dashboard.overAllocated": "người bị phân bổ quá mức",
    "ppm.dashboard.collection": "Bộ sưu tập",
    "ppm.dashboard.total": "Tổng",
    "ppm.dashboard.red": "Đỏ",
    "ppm.dashboard.amber": "Vàng cam",
    "ppm.dashboard.green": "Xanh lá",
    "ppm.dashboard.stages": "Giai đoạn",
    "ppm.proposals.title": "Tiếp nhận công việc",
    "ppm.proposals.formTitle": "Tiêu đề đề xuất",
    "ppm.proposals.formSummary": "Tóm tắt",
    "ppm.proposals.requested": "Số tiền yêu cầu (đơn vị chính)",
    "ppm.proposals.open": "Mở đề xuất",
    "ppm.proposals.filter": "Bộ lọc:",
    "ppm.proposals.allOpen": "tất cả đang mở",
    "ppm.proposals.duplicates": "trùng lặp?",
    "ppm.proposals.noDuplicates": "Không tìm thấy nhu cầu trùng lặp.",
    "ppm.proposals.workItem": "mục công việc",
    "ppm.ideas.title": "Ý tưởng",
    "ppm.ideas.formTitle": "Tiêu đề ý tưởng",
    "ppm.ideas.formPitch": "Giới thiệu ngắn",
    "ppm.ideas.capture": "Ghi nhận",
    "ppm.ideas.convertTarget": "Đích chuyển đổi:",
    "ppm.ideas.toProposal": "Thành đề xuất",
    "ppm.ideas.dismiss": "Bác bỏ",
    "ppm.ideas.empty":
      "Không có ý tưởng nào đang mở — hãy ghi nhận một ý tưởng ở trên.",
    "ppm.scenarios.title": "Lập kế hoạch kịch bản",
    "ppm.scenarios.name": "Tên kịch bản",
    "ppm.scenarios.cap": "Trần ngân sách (đơn vị chính)",
    "ppm.scenarios.create": "Tạo",
    "ppm.scenarios.evaluate": "Đánh giá",
    "ppm.scenarios.commit": "Cam kết",
    "ppm.scenarios.feasible": "khả thi",
    "ppm.scenarios.exposure": "mức phơi nhiễm",
    "ppm.scenarios.alignment": "mức phù hợp",
    "ppm.objectives.title": "Mục tiêu (OKR)",
    "ppm.objectives.formTitle": "Tiêu đề mục tiêu",
    "ppm.objectives.register": "Đăng ký",
    "ppm.objectives.alignment": "Mức phù hợp",
    "ppm.objectives.totalWeight": "tổng trọng số",
    "ppm.objectives.mapHint":
      "Ánh xạ các mục tới mục tiêu từ bảng quản trị của từng mục.",
    "ppm.capacity.title": "Năng lực nguồn lực",
    "ppm.capacity.person": "Người",
    "ppm.capacity.allocated": "Đã phân bổ",
    "ppm.capacity.load": "Tải",
    "ppm.capacity.apply": "Áp dụng",
    "ppm.capacity.empty":
      "Chưa có phân bổ nào — hãy thêm trên bảng quản trị của một mục.",
    "ppm.reports.title": "Báo cáo",
    "ppm.reports.name": "Tên báo cáo",
    "ppm.reports.save": "Lưu",
    "ppm.reports.run": "Chạy",
    "ppm.reports.rows": "hàng",
    "ppm.gov.title": "Quản trị",
    "ppm.gov.backToItem": "← quay lại mục công việc",
    "ppm.gov.gates": "Hành trình qua các cổng",
    "ppm.gov.recordDecision": "Ghi nhận quyết định",
    "ppm.gov.journeyComplete": "Hành trình qua các cổng đã hoàn tất.",
    "ppm.gov.risks": "Rủi ro",
    "ppm.gov.raise": "Nêu",
    "ppm.gov.escalate": "leo thang",
    "ppm.gov.budget": "Ngân sách",
    "ppm.gov.addLine": "Thêm dòng",
    "ppm.gov.benefits": "Lợi ích",
    "ppm.gov.declare": "Khai báo",
    "ppm.gov.realize": "ghi nhận thực hiện",
    "ppm.gov.objectives": "Mục tiêu",
    "ppm.gov.map": "Ánh xạ",
    "ppm.gov.noMappings": "Chưa có ánh xạ mục tiêu nào.",
    "ppm.gov.milestones": "Cột mốc",
    "ppm.gov.add": "Thêm",
    "ppm.gov.complete": "hoàn thành",
    "ppm.gov.overdue": "quá hạn",
    "ppm.gov.done": "xong",
    "ppm.gov.allocations": "Phân bổ",
    "ppm.gov.allocate": "Phân bổ",
    "ppm.schedule.title": "Lịch trình danh mục",
    "ppm.schedule.dependencies": "Phụ thuộc",
    "ppm.schedule.undated": "chưa có ngày",
    "ppm.schedule.critical": "găng",
    "ppm.schedule.portfoliosOnly":
      "Lịch trình được vẽ theo từng danh mục bao trùm.",
    "auth.signin": "Đăng nhập",
    "auth.signout": "Đăng xuất",
    "share.email": "Gửi liên kết qua email",
    "share.linkedin": "Chia sẻ trên LinkedIn",
    "share.reddit": "Chia sẻ trên Reddit",
    "share.bluesky": "Chia sẻ trên Bluesky",
    "share.mastodon": "Chia sẻ trên Mastodon",
    "splash.hero.secondary": "Xem bên trong có gì",
    "splash.benefits.title": "Vì sao các nhóm chọn phần mềm này",
    "splash.features.title": "Bạn có thể làm gì",
    "splash.trust.title": "Xây dựng cho sự tin cậy",
    "splash.trust.1.title": "Đăng nhập không mật khẩu",
    "splash.trust.1.body":
      "Một liên kết ma thuật gửi đến email của bạn: không có mật khẩu nào để bị lộ hay dùng lại.",
    "splash.trust.2.title": "Quyền hạn dựa trên thuộc tính",
    "splash.trust.2.body":
      "Các quy tắc chi tiết quyết định ai được đọc, ghi, gộp hoặc xóa.",
    "splash.trust.3.title": "Nhật ký kiểm toán chống can thiệp",
    "splash.trust.3.body":
      "Một lịch sử chỉ cho phép thêm vào ghi lại mọi thay đổi và người thực hiện.",
    "splash.trust.4.title": "Kiểm soát quyền riêng tư",
    "splash.trust.4.body":
      "Các chi tiết nhạy cảm bị che đi trừ khi bạn được phép xem.",
    "splash.trust.5.title": "Chuẩn mở",
    "splash.trust.5.body":
      "REST với OpenAPI, và HL7 FHIR khi các hệ thống y tế cần đến.",
    "splash.trust.6.title": "Nói ngôn ngữ của bạn",
    "splash.trust.6.body":
      "Tiếng Ả Rập, Trung, Anh, Pháp, Đức, Hindi, Tây Ban Nha và xứ Wales.",
    "splash.cta.title": "Sẵn sàng bắt đầu?",
    "splash.cta.body":
      "Đăng nhập bằng liên kết ma thuật gửi đến email của bạn. Không cần mật khẩu.",
    "splash.hero.title": "Mọi kế hoạch, một góc nhìn liên kết",
    "splash.hero.subtitle":
      "Quản lý danh mục, dự án và sản phẩm trong một cây kế hoạch đệ quy, từ ý tưởng đầu tiên đến bàn giao, với quản trị, lịch trình và nhật ký kiểm toán được tích hợp sẵn.",
    "splash.benefits.1.title": "Một cây kế hoạch",
    "splash.benefits.1.body":
      "Mọi kế hoạch đều có thể chứa kế hoạch khác, từ cả một danh mục xuống một nhiệm vụ đơn lẻ.",
    "splash.benefits.2.title": "Nắm tình trạng trong nháy mắt",
    "splash.benefits.2.body":
      "Bảng điều khiển tổng hợp tình trạng giai đoạn, rủi ro và ngân sách của mọi kế hoạch.",
    "splash.benefits.3.title": "Ít kế hoạch trùng lặp hơn",
    "splash.benefits.3.body":
      "Việc đối chiếu gắn cờ kế hoạch có khả năng trùng lặp ngay khi nó được tạo, và việc gộp giữ lại một kế hoạch.",
    "splash.benefits.4.title": "Quyết định có bằng chứng",
    "splash.benefits.4.body":
      "Các góc nhìn điều hành, tài chính và công nghệ cho thấy điều gì cần chú ý ngay bây giờ.",
    "splash.benefits.5.title": "Công việc trôi chảy",
    "splash.benefits.5.body":
      "Bảng kanban và biểu đồ burndown cho thấy tiến độ thực, không phải trạng thái mong muốn.",
    "splash.benefits.6.title": "Từ ý tưởng đến bàn giao",
    "splash.benefits.6.body":
      "Ý tưởng trở thành đề xuất, rồi thành kế hoạch, qua một quy trình mà mọi người đều thấy.",
    "splash.features.1.title": "Kế hoạch đệ quy",
    "splash.features.1.body":
      "Một nhãn loại tùy chọn và một liên kết cha, với số liệu tổng hợp qua mọi cấp.",
    "splash.features.2.title": "Bảng nhiệm vụ",
    "splash.features.2.body":
      "Một bảng kanban, các sprint và biểu đồ burndown trung thực cho mỗi kế hoạch.",
    "splash.features.3.title": "Quản trị",
    "splash.features.3.body":
      "Cổng giai đoạn, rủi ro, dòng ngân sách, lợi ích và cột mốc trong một bảng điều khiển.",
    "splash.features.4.title": "Lịch trình và Gantt",
    "splash.features.4.body":
      "Các kế hoạch con có ngày, các phụ thuộc và đường găng trên biểu đồ Gantt.",
    "splash.features.5.title": "Tiếp nhận và kịch bản",
    "splash.features.5.body":
      "Ghi nhận ý tưởng, bình chọn đề xuất và so sánh các danh mục giả định.",
    "splash.features.6.title": "Mục tiêu và năng lực",
    "splash.features.6.body":
      "Căn chỉnh kế hoạch theo OKR và xem tải theo từng người, với việc phân bổ quá mức được gắn cờ.",
    "nav.tour": "Hướng dẫn",
    "splash.hero.tour": "Xem hướng dẫn",
    "tour.head": "Xem hướng dẫn",
    "tour.toc": "Trên trang này",
    "tour.open": "Mở màn hình này",
    "tour.top": "Về đầu trang",
    "tour.start.title": "Trước khi bắt đầu",
    "tour.start.summary":
      "Bạn cần một tài khoản để làm việc với dữ liệu thật. Đăng nhập mất chưa đến một phút và không cần mật khẩu.",
    "tour.start.step.1":
      "Chọn Đăng nhập ở phía trên bên phải và nhập địa chỉ email của bạn.",
    "tour.start.step.2":
      "Mở liên kết ma thuật chúng tôi gửi qua email. Liên kết chỉ dùng được một lần và nhanh hết hạn.",
    "tour.start.step.3":
      "Bạn quay lại ứng dụng với trạng thái đã đăng nhập, không có gì phải nhớ hay đặt lại.",
    "tour.start.step.4":
      "Dùng các nút bên cạnh Đăng nhập để đổi giao diện, ngôn ngữ và cỡ chữ, hoặc để chia sẻ trang.",
    "tour.intro":
      "Một hướng dẫn từng bước về sổ đăng ký kế hoạch: cách tạo kế hoạch, vận hành bảng bàn giao, đọc luồng của kế hoạch, đưa một ý tưởng đi trọn đường đến kế hoạch, và điều hướng nó qua quản trị.",
    "tour.s1.title": "Tạo một kế hoạch",
    "tour.s1.summary":
      "Đăng ký một kế hoạch với tên, một nhãn loại tùy chọn và một kế hoạch cha, để nó nằm trong cây kế hoạch duy nhất.",
    "tour.s1.step.1":
      "Mở Kế hoạch và chọn Mới (hoặc đi thẳng đến biểu mẫu kế hoạch mới).",
    "tour.s1.step.2":
      "Điền Tên, là trường bắt buộc, rồi chọn Loại, Trạng thái và Ưu tiên tùy chọn, và thêm Mã, Tổ chức sở hữu, thẻ và từ khóa.",
    "tour.s1.step.3":
      "Đặt Danh mục cha (pid) để đặt kế hoạch vào bên trong một kế hoạch khác, và thêm các mã định danh bạn đã có.",
    "tour.s1.step.4":
      "Chọn Tạo. Kế hoạch được lưu và bạn đến trang chi tiết của nó.",
    "tour.s2.title": "Tìm một kế hoạch và xử lý trùng lặp",
    "tour.s2.summary":
      "Lọc danh sách kế hoạch, mở một bản ghi và kiểm tra xem nó có lặp lại kế hoạch khác hay không trước khi gộp.",
    "tour.s2.step.1":
      "Ở Kế hoạch, dùng bộ lọc lưới để thu hẹp danh sách theo Tên, rồi mở một kế hoạch để xem Loại, Trạng thái, Mã, Tổ chức sở hữu, thẻ và mã định danh của nó.",
    "tour.s2.step.2":
      "Trên trang chi tiết chọn Kiểm tra trùng lặp. Các kết quả khớp có khả năng xuất hiện dưới Có thể trùng lặp cùng với điểm số.",
    "tour.s2.step.3":
      "Mở kế hoạch khớp để so sánh hai kế hoạch, rồi dùng Sửa để chỉnh bản ghi nào cần.",
    "tour.s2.step.4":
      "Ở Gộp, nhập Mã kế hoạch được giữ lại và Mã kế hoạch trùng lặp, chọn Tải bản xem trước, rồi Gộp. Bản trùng lặp bị xóa mềm và được liệt kê dưới Các lần gộp gần đây.",
    "tour.s3.title": "Vận hành bảng bàn giao",
    "tour.s3.summary":
      "Mỗi kế hoạch có một bảng kanban, với các sprint và biểu đồ burndown, để theo dõi các nhiệm vụ.",
    "tour.s3.step.1": "Mở một kế hoạch và chọn Bảng.",
    "tour.s3.step.2":
      "Nhập tiêu đề Nhiệm vụ mới, điểm câu chuyện tùy chọn và một sprint, rồi chọn Thêm nhiệm vụ.",
    "tour.s3.step.3":
      "Kéo một thẻ giữa Cần làm, Đang thực hiện, Đang rà soát, Xong và Bị chặn. Mỗi lần kéo được lưu thành một thay đổi trạng thái.",
    "tour.s3.step.4":
      "Dưới Sprint, nhập Tên sprint cùng ngày bắt đầu và kết thúc rồi chọn Thêm sprint. Chọn nó để xem burndown, và dùng các phần họp đứng, ghi chú hồi cứu và vận tốc.",
    "tour.s4.title": "Đọc luồng của một kế hoạch",
    "tour.s4.summary":
      "Phân tích theo thời gian cho thấy thời gian lịch của kế hoạch đi đâu, chứ không chỉ mọi người bận đến mức nào.",
    "tour.s4.step.1": "Mở một kế hoạch và chọn Luồng.",
    "tour.s4.step.2":
      "Hãy đọc các ô tiêu đề trước: Kỳ vọng mức dịch vụ, Hiệu suất luồng, Tỷ lệ đạt ngay lần đầu và Công việc đang thực hiện.",
    "tour.s4.step.3":
      "Kiểm tra Công việc đang thực hiện theo thời gian chờ để tìm các mục đã chờ lâu hơn dự kiến, rồi xem Bị chặn và Làm lại.",
    "tour.s4.step.4":
      "Dùng cửa sổ Luồng tích lũy, bảng xếp hạng Ràng buộc và các Phân bố để xem điều gì đang làm chậm việc bàn giao. Không có nội dung nào ở đây xếp hạng từng cá nhân.",
    "tour.s5.title": "Từ ý tưởng đến kế hoạch",
    "tour.s5.summary":
      "Ghi nhận một ý tưởng, để mọi người bình chọn, rồi chuyển nó qua đề xuất thành một kế hoạch thực sự.",
    "tour.s5.step.1":
      "Mở Ý tưởng và dùng Ghi nhận với Tiêu đề ý tưởng và Giới thiệu ngắn. Mọi người bình chọn bằng mũi tên lên, và các ý tưởng được bình chọn nhiều nhất xếp đầu.",
    "tour.s5.step.2":
      "Chọn một Đích chuyển đổi và chọn Thành đề xuất. Một ý tưởng không ai thực hiện có thể được bác bỏ thay thế.",
    "tour.s5.step.3":
      "Mở Đề xuất (tiếp nhận công việc). Bản nháp được gửi, sau đó được rà soát, rồi được phê duyệt hoặc bị từ chối. Dùng trùng lặp? để kiểm tra nhu cầu bị lặp lại.",
    "tour.s5.step.4":
      "Chọn thăng cấp trên một đề xuất đã được phê duyệt. Đề xuất trở thành một kế hoạch, và liên kết mục công việc sẽ đưa bạn đến đó.",
    "tour.s6.title": "Điều hướng kế hoạch bằng quản trị",
    "tour.s6.summary":
      "Một bảng điều khiển chứa các cổng, rủi ro, ngân sách, lợi ích, cột mốc và phân bổ của kế hoạch.",
    "tour.s6.step.1": "Mở một kế hoạch và chọn Quản trị.",
    "tour.s6.step.2":
      "Trong Hành trình qua các cổng, chọn một quyết định (phê duyệt, phê duyệt có điều kiện, tạm dừng hoặc từ chối) và Ghi nhận quyết định để chuyển sang cổng tiếp theo.",
    "tour.s6.step.3":
      "Nêu một Rủi ro mới và leo thang nếu nó gia tăng. Thêm các dòng Ngân sách với hạng mục và số tiền dự kiến, khai báo Lợi ích, rồi ghi nhận thực hiện khi chúng xuất hiện.",
    "tour.s6.step.4":
      "Thêm Cột mốc, đánh dấu hoàn thành, và dùng Phân bổ để cấp năng lực cho mọi người. Liên kết Lịch trình sẽ vẽ các ngày và các phụ thuộc.",
    "signin.sso": "Đăng nhập bằng SSO",
    "signin.oidc": "Đăng nhập bằng {provider}",
    "signin.oidcError": "Đăng nhập chưa hoàn tất. Vui lòng thử lại.",
    "signin.oidcDenied":
      "Đăng nhập đã bị hủy hoặc tổ chức của bạn không cho phép.",
    "signin.oidcUnavailable":
      "Không thể kết nối đến dịch vụ đăng nhập. Vui lòng thử lại sau.",
  },
  "zh-001": {
    // Merge page (/plans/merge)
    "nav.merge": "合并",
    "merge.title": "合并计划",
    "merge.mainId": "保留计划 ID",
    "merge.mainIdHint": "将被保留的计划。",
    "merge.dupId": "重复计划 ID",
    "merge.dupIdHint": "将被并入并软删除的计划。",
    "merge.reason": "原因",
    "merge.reasonHint": "可选；将记入合并历史。",
    "merge.reasonPlaceholder": "已确认重复",
    "merge.loadPreview": "加载预览",
    "merge.merging": "正在合并…",
    "merge.merge": "合并",
    "merge.bothIdsRequired": "两个计划 ID 均为必填。",
    "merge.mustDiffer": "保留计划与重复计划必须不同。",
    "merge.preview": "预览",
    "merge.main": "保留计划",
    "merge.duplicate": "重复计划",
    "merge.completed": "合并完成",
    "merge.viewMain": "查看保留计划",
    "merge.recent": "最近的合并",
    "merge.recentEmpty": "暂无合并记录。",
    "merge.mergedAt": "合并时间",
    "merge.actor": "操作者",
    "merge.tooLong":
      "两个计划合起来超出了一个计划允许的内容，例如关键词或别名过多。请缩短其中一个，然后重新合并。",
    "merge.linked":
      "计划未合并：其他计划与重复计划或它的任务有关联。请先移除这些关联，然后再次合并。",
    "merge.confirm": "确定将 {dup} 合并到 {main} 吗？重复计划将被软删除。",
    "ppm.nav.engineering": "工程",
    "ppm.nav.calendar": "日历",
    "ppm.common.board": "看板",
    "ppm.nav.board": "董事会",
    "ppm.nav.auditor": "审计",
    "ppm.nav.compliance": "合规",
    "ppm.nav.risk": "风险",
    "ppm.nav.security": "安全",
    "ppm.nav.regulator": "监管",
    "ppm.nav.executive": "高管",
    "ppm.nav.financials": "财务",
    "ppm.nav.technology": "技术",
    "ppm.nav.gantt": "甘特图",
    "brand.name": "Main X · 计划",
    "nav.toggle": "切换导航",
    "nav.cases": "计划",
    "nav.newCase": "新建计划",
    "chrome.language": "语言",
    "nav.share": "分享",
    "nav.text_size": "文字大小",
    "share.copy_link": "复制链接",
    "share.copied": "链接已复制",
    "share.copy_failed": "无法复制 — 请从地址栏复制",
    "chrome.theme": "主题",
    "chrome.theme_system": "跟随此设备",
    "session.title": "会话",
    "session.tokenAttached": "已附加令牌。",
    "session.clearToken": "清除令牌",
    "session.noToken": "无令牌。",
    "session.signIn": "登录",
    "session.pasteToken": "粘贴令牌",
    "session.accessToken": "访问令牌",
    "session.pastePlaceholder": "粘贴访问令牌",
    "session.useToken": "使用令牌",
    "session.hint": "来自 authentication-service（魔法链接登录）。",
    "list.title": "计划",
    "list.new": "新建计划",
    "list.loading": "加载中…",
    "list.empty": "暂无计划。",
    "list.createOne": "创建一个",
    "list.loadFailed": "加载计划失败",
    "detail.loading": "加载中…",
    "detail.notFound": "未找到",
    "detail.caseType": "类型：",
    "detail.status": "状态：",
    "detail.priority": "优先级：",
    "detail.agency": "所属组织：",
    "detail.caseNumber": "代码：",
    "detail.opened": "上级计划：",
    "detail.subjects": "标签：",
    "detail.identifiers": "标识符：",
    "detail.keywords": "关键词：",
    "detail.id": "ID：",
    "detail.edit": "编辑",
    "detail.checkDuplicates": "检查重复",
    "detail.checking": "检查中…",
    "detail.checkFailed": "检查失败",
    "detail.delete": "删除",
    "detail.potentialDuplicates": "潜在重复",
    "detail.noneAboveThreshold": "没有超过匹配阈值的项。",
    "new.title": "新建计划",
    "new.create": "创建",
    "edit.title": "编辑计划",
    "edit.loading": "加载中…",
    "edit.notFound": "未找到",
    "edit.saveChanges": "保存更改",
    "form.title": "名称",
    "form.caseType": "类型",
    "form.status": "状态",
    "form.priority": "优先级",
    "form.caseNumber": "代码",
    "form.openedDate": "上级计划（pid）",
    "form.agencyId": "所属组织 ID",
    "form.agencyName": "所属组织名称",
    "form.alternateTitles": "备用标题",
    "form.subjects": "标签",
    "form.keywords": "关键词",
    "form.sameAs": "相同 URL",
    "form.languages": "语言",
    "form.commaSeparated": "（用逗号分隔）",
    "form.commaSeparatedIso": "（一个语言标签，例如 en 或 zh）",
    "form.identifiers": "标识符",
    "form.valuePlaceholder": "值",
    "form.remove": "移除",
    "form.addIdentifier": "+ 添加标识符",
    "form.empty": "—",
    "form.save": "保存",
    "form.saving": "保存中…",
    "form.titleRequired": "名称为必填项。",
    "form.saveFailed": "保存失败",
    "form.sessionEnded":
      "您的会话已结束。您输入的内容仍在此处：请在新标签页中重新登录，然后保存。",
    "form.signInNewTab": "重新登录（在新标签页中打开）",
    "form.leaveUnsaved": "您有未保存的更改。仍要离开此页面吗？",
    // PPM catalogue views (added 2026-07-18)
    "ppm.nav.dashboard": "仪表盘",
    "ppm.nav.proposals": "提案",
    "ppm.nav.ideas": "想法",
    "ppm.nav.scenarios": "情景",
    "ppm.nav.objectives": "目标",
    "ppm.nav.capacity": "产能",
    "ppm.nav.reports": "报表",
    "ppm.common.loadFailed": "加载失败",
    "ppm.common.actionFailed": "操作失败",
    "ppm.common.loading": "加载中…",
    "ppm.common.asOf": "截至",
    "ppm.common.governance": "治理",
    "ppm.common.schedule": "进度表",
    "ppm.dashboard.title": "组合仪表盘",
    "ppm.dashboard.workItems": "工作项",
    "ppm.dashboard.openProposals": "开放提案",
    "ppm.dashboard.materializedRisks": "已发生风险",
    "ppm.dashboard.exposure": "未决风险敞口",
    "ppm.dashboard.violations": "进度冲突",
    "ppm.dashboard.overAllocated": "超负荷人员",
    "ppm.dashboard.collection": "集合",
    "ppm.dashboard.total": "总计",
    "ppm.dashboard.red": "红",
    "ppm.dashboard.amber": "黄",
    "ppm.dashboard.green": "绿",
    "ppm.dashboard.stages": "阶段",
    "ppm.proposals.title": "工作受理",
    "ppm.proposals.formTitle": "提案标题",
    "ppm.proposals.formSummary": "摘要",
    "ppm.proposals.requested": "申请金额(主单位)",
    "ppm.proposals.open": "新建提案",
    "ppm.proposals.filter": "筛选:",
    "ppm.proposals.allOpen": "全部开放",
    "ppm.proposals.duplicates": "查重?",
    "ppm.proposals.noDuplicates": "未发现重复需求。",
    "ppm.proposals.workItem": "工作项",
    "ppm.ideas.title": "想法",
    "ppm.ideas.formTitle": "想法标题",
    "ppm.ideas.formPitch": "简述",
    "ppm.ideas.capture": "记录",
    "ppm.ideas.convertTarget": "转换目标:",
    "ppm.ideas.toProposal": "转为提案",
    "ppm.ideas.dismiss": "驳回",
    "ppm.ideas.empty": "暂无开放想法 — 请在上方记录。",
    "ppm.scenarios.title": "情景规划",
    "ppm.scenarios.name": "情景名称",
    "ppm.scenarios.cap": "预算上限(主单位)",
    "ppm.scenarios.create": "创建",
    "ppm.scenarios.evaluate": "评估",
    "ppm.scenarios.commit": "确认",
    "ppm.scenarios.feasible": "可行",
    "ppm.scenarios.exposure": "风险",
    "ppm.scenarios.alignment": "对齐度",
    "ppm.objectives.title": "目标 (OKR)",
    "ppm.objectives.formTitle": "目标标题",
    "ppm.objectives.register": "登记",
    "ppm.objectives.alignment": "对齐",
    "ppm.objectives.totalWeight": "总权重",
    "ppm.objectives.mapHint": "请在各工作项的治理面板中将其关联到目标。",
    "ppm.capacity.title": "资源产能",
    "ppm.capacity.person": "人员",
    "ppm.capacity.allocated": "已分配",
    "ppm.capacity.load": "负荷",
    "ppm.capacity.apply": "应用",
    "ppm.capacity.empty": "暂无分配 — 请在工作项的治理面板中添加。",
    "ppm.reports.title": "报表",
    "ppm.reports.name": "报表名称",
    "ppm.reports.save": "保存",
    "ppm.reports.run": "运行",
    "ppm.reports.rows": "行",
    "ppm.gov.title": "治理",
    "ppm.gov.backToItem": "← 返回工作项",
    "ppm.gov.gates": "阶段关口",
    "ppm.gov.recordDecision": "记录决定",
    "ppm.gov.journeyComplete": "阶段关口已全部通过。",
    "ppm.gov.risks": "风险",
    "ppm.gov.raise": "登记",
    "ppm.gov.escalate": "升级",
    "ppm.gov.budget": "预算",
    "ppm.gov.addLine": "添加条目",
    "ppm.gov.benefits": "收益",
    "ppm.gov.declare": "申报",
    "ppm.gov.realize": "实现",
    "ppm.gov.objectives": "目标",
    "ppm.gov.map": "关联",
    "ppm.gov.noMappings": "暂无目标关联。",
    "ppm.gov.milestones": "里程碑",
    "ppm.gov.add": "添加",
    "ppm.gov.complete": "完成",
    "ppm.gov.overdue": "逾期",
    "ppm.gov.done": "已完成",
    "ppm.gov.allocations": "分配",
    "ppm.gov.allocate": "分配",
    "ppm.schedule.title": "组合进度表",
    "ppm.schedule.dependencies": "依赖关系",
    "ppm.schedule.undated": "无日期",
    "ppm.schedule.critical": "关键",
    "ppm.schedule.portfoliosOnly": "进度表按伞形组合绘制。",
    "auth.signin": "登录",
    "auth.signout": "退出登录",
    "share.email": "通过邮件发送链接",
    "share.linkedin": "分享到 LinkedIn",
    "share.reddit": "分享到 Reddit",
    "share.bluesky": "分享到 Bluesky",
    "share.mastodon": "分享到 Mastodon",
    "splash.hero.secondary": "了解详情",
    "splash.benefits.title": "团队为何选择它",
    "splash.features.title": "你可以做什么",
    "splash.trust.title": "以信任为本",
    "splash.trust.1.title": "免密码登录",
    "splash.trust.1.body": "魔法链接发送到你的邮箱：没有密码可泄露或重复使用。",
    "splash.trust.2.title": "基于属性的权限",
    "splash.trust.2.body": "细粒度规则决定谁可以读取、写入、合并或删除。",
    "splash.trust.3.title": "防篡改审计记录",
    "splash.trust.3.body": "仅追加的历史记录会记下每一次更改及操作者。",
    "splash.trust.4.title": "隐私控制",
    "splash.trust.4.body": "除非你有权查看，否则敏感信息会被屏蔽。",
    "splash.trust.5.title": "开放标准",
    "splash.trust.5.body":
      "REST 搭配 OpenAPI，并在医疗系统需要时支持 HL7 FHIR。",
    "splash.trust.6.title": "支持你的语言",
    "splash.trust.6.body":
      "阿拉伯语、中文、德语、英语、法语、印地语、西班牙语和威尔士语。",
    "splash.cta.title": "准备好开始了吗？",
    "splash.cta.body": "通过发送到邮箱的魔法链接登录，无需密码。",
    "splash.hero.title": "每项计划，一个互联视图",
    "splash.hero.subtitle":
      "在一棵递归的计划树中管理组合、项目和产品，从最初的想法到交付，并内置治理、进度计划和审计记录。",
    "splash.benefits.1.title": "一棵计划树",
    "splash.benefits.1.body":
      "任何计划都可以包含其他计划，从整个组合到单个任务。",
    "splash.benefits.2.title": "健康状况一目了然",
    "splash.benefits.2.body": "仪表板汇总所有计划的阶段、风险和预算状态。",
    "splash.benefits.3.title": "更少重复计划",
    "splash.benefits.3.body":
      "创建时匹配会标出疑似重复的计划，合并后只保留一份。",
    "splash.benefits.4.title": "有据可依的决策",
    "splash.benefits.4.body": "管理层、财务和技术视图显示当前需要关注的事项。",
    "splash.benefits.5.title": "顺畅的工作流",
    "splash.benefits.5.body": "看板和燃尽图展示真实进展，而非一厢情愿的状态。",
    "splash.benefits.6.title": "从想法到交付",
    "splash.benefits.6.body": "想法经过人人可见的流程，变成提案，再变成计划。",
    "splash.features.1.title": "递归计划",
    "splash.features.1.body": "可选的类型标签和父级链接，并逐层汇总。",
    "splash.features.2.title": "任务看板",
    "splash.features.2.body": "每项计划都有看板、冲刺和真实的燃尽图。",
    "splash.features.3.title": "治理",
    "splash.features.3.body":
      "阶段关口、风险、预算项、效益和里程碑集于一个面板。",
    "splash.features.4.title": "进度与甘特图",
    "splash.features.4.body":
      "在甘特图上查看带日期的子计划、依赖关系和关键路径。",
    "splash.features.5.title": "需求收集与情景",
    "splash.features.5.body": "收集想法，对提案投票，并比较假设情景下的组合。",
    "splash.features.6.title": "目标与产能",
    "splash.features.6.body":
      "将计划与 OKR 对齐，查看每个人的负载，并标出超额分配。",
    "nav.tour": "导览",
    "splash.hero.tour": "开始导览",
    "tour.head": "开始导览",
    "tour.toc": "本页内容",
    "tour.open": "打开此页面",
    "tour.top": "返回顶部",
    "tour.start.title": "开始之前",
    "tour.start.summary":
      "处理真实数据需要账号。登录不到一分钟，也不需要密码。",
    "tour.start.step.1": "点击右上角的“登录”，输入你的邮箱地址。",
    "tour.start.step.2":
      "打开我们发到邮箱的魔法链接。它只能使用一次，且很快过期。",
    "tour.start.step.3": "你会以已登录状态回到应用，无需记忆或重置任何内容。",
    "tour.start.step.4":
      "使用“登录”旁边的按钮切换主题、语言和文字大小，或分享此页面。",
    "tour.intro":
      "计划登记库的图文导览：如何创建计划、运行交付看板、读懂流程数据、把想法变成计划，并通过治理来推进。",
    "tour.s1.title": "创建计划",
    "tour.s1.summary":
      "用名称、可选的类型标签和上级来登记计划，使其位于同一棵计划树中。",
    "tour.s1.step.1": "打开“计划”并选择“新建”（或直接进入新建计划表单）。",
    "tour.s1.step.2":
      "填写必填的“名称”，再按需选择“类型”“状态”和“优先级”，并添加“代码”、所属组织、标签和关键词。",
    "tour.s1.step.3":
      "设置“上级组合 (pid)”把计划放到另一个计划之内，并添加你已有的标识符。",
    "tour.s1.step.4": "选择“创建”。计划随即保存，并跳转到它的详情页。",
    "tour.s2.title": "查找计划并处理重复",
    "tour.s2.summary":
      "筛选计划列表，打开记录，并在合并前检查它是否与其他计划重复。",
    "tour.s2.step.1":
      "在“计划”中用表格筛选按名称缩小范围，再打开计划查看其类型、状态、代码、所属组织、标签和标识符。",
    "tour.s2.step.2":
      "在详情页选择“检查重复”。可能的匹配项会连同分数显示在“潜在重复”下。",
    "tour.s2.step.3":
      "打开匹配的计划进行对比，然后用“编辑”修正其中任一条记录。",
    "tour.s2.step.4":
      "在“合并”中输入保留计划的 id 和重复计划的 id，选择“加载预览”，再点“合并”。重复项被软删除，并列在“最近合并”中。",
    "tour.s3.title": "运行交付看板",
    "tour.s3.summary": "每个计划都有带冲刺和燃尽图的看板，用来跟踪任务。",
    "tour.s3.step.1": "打开计划并选择“看板”。",
    "tour.s3.step.2": "输入新任务标题、可选的故事点和冲刺，然后选择 Add task。",
    "tour.s3.step.3":
      "在 Todo、In progress、In review、Done 和 Blocked 之间拖动卡片。每次拖动都会保存为一次状态变更。",
    "tour.s3.step.4":
      "在 Sprints 下输入冲刺名称及开始、结束日期，选择 Add sprint。选中它即可查看燃尽图，并使用站会、回顾笔记和速率部分。",
    "tour.s4.title": "读懂计划的流程数据",
    "tour.s4.summary":
      "基于时间的分析显示计划的日历时间花在哪里，而不仅仅是大家有多忙。",
    "tour.s4.step.1": "打开计划并选择 Flow。",
    "tour.s4.step.2":
      "先看核心指标：Service level expectation、Flow efficiency、First pass yield 和 Work in progress。",
    "tour.s4.step.3":
      "在 Aging work in progress 中查看等待时间超出预期的事项，再看 Blocked 和 Rework。",
    "tour.s4.step.4":
      "用 Cumulative flow 时间窗、Constraints 排名和 Distributions 找出拖慢交付的原因。这里不会对任何个人排名。",
    "tour.s5.title": "从想法到计划",
    "tour.s5.summary": "记录一个想法，让大家投票，再经由提案变成真正的计划。",
    "tour.s5.step.1":
      "打开“想法”，用“记录”填写想法标题和简介。大家用向上箭头投票，得票最多的想法排在最前。",
    "tour.s5.step.2":
      "选择转换目标，再点“转为提案”。没人会跟进的想法可以直接驳回。",
    "tour.s5.step.3":
      "打开“提案”（工作受理）。草稿先提交、再审阅，然后批准或拒绝。用 duplicates? 检查重复需求。",
    "tour.s5.step.4":
      "在已批准的提案上选择 promote。它会变成计划，工作项链接会带你过去。",
    "tour.s6.title": "用治理推进计划",
    "tour.s6.summary":
      "一个面板汇集计划的关口、风险、预算、收益、里程碑和资源分配。",
    "tour.s6.step.1": "打开计划并选择“治理”。",
    "tour.s6.step.2":
      "在“阶段关口”下选择一个决定（approved、approved_with_conditions、hold 或 rejected），点“记录决定”进入下一关口。",
    "tour.s6.step.3":
      "提出新风险，风险扩大时上报。添加带类别和计划金额的预算行，声明收益，并在收益到位时标记实现。",
    "tour.s6.step.4":
      "添加里程碑并标记完成，用 Allocate 给人员分配容量。“进度表”链接会画出日期和依赖关系。",
    "signin.sso": "使用 SSO 登录",
    "signin.oidc": "使用 {provider} 登录",
    "signin.oidcError": "登录未完成，请重试。",
    "signin.oidcDenied": "登录已取消，或您的组织不允许登录。",
    "signin.oidcUnavailable": "无法访问登录服务，请稍后再试。",
  },
  "zh-cn": {
    // Merge page (/plans/merge)
    "nav.merge": "合并",
    "merge.title": "合并计划",
    "merge.mainId": "保留计划 ID",
    "merge.mainIdHint": "将被保留的计划。",
    "merge.dupId": "重复计划 ID",
    "merge.dupIdHint": "将被并入并软删除的计划。",
    "merge.reason": "原因",
    "merge.reasonHint": "可选；将记入合并历史。",
    "merge.reasonPlaceholder": "已确认重复",
    "merge.loadPreview": "加载预览",
    "merge.merging": "正在合并…",
    "merge.merge": "合并",
    "merge.bothIdsRequired": "两个计划 ID 均为必填。",
    "merge.mustDiffer": "保留计划与重复计划必须不同。",
    "merge.preview": "预览",
    "merge.main": "保留计划",
    "merge.duplicate": "重复计划",
    "merge.completed": "合并完成",
    "merge.viewMain": "查看保留计划",
    "merge.recent": "最近的合并",
    "merge.recentEmpty": "暂无合并记录。",
    "merge.mergedAt": "合并时间",
    "merge.actor": "操作者",
    "merge.tooLong":
      "两个计划合起来超出了一个计划允许的内容，例如关键词或别名过多。请缩短其中一个，然后重新合并。",
    "merge.linked":
      "计划未合并：其他计划与重复计划或它的任务有关联。请先移除这些关联，然后再次合并。",
    "merge.confirm": "确定将 {dup} 合并到 {main} 吗？重复计划将被软删除。",
    "ppm.nav.engineering": "工程",
    "ppm.nav.calendar": "日历",
    "ppm.common.board": "看板",
    "ppm.nav.board": "董事会",
    "ppm.nav.auditor": "审计",
    "ppm.nav.compliance": "合规",
    "ppm.nav.risk": "风险",
    "ppm.nav.security": "安全",
    "ppm.nav.regulator": "监管",
    "ppm.nav.executive": "高管",
    "ppm.nav.financials": "财务",
    "ppm.nav.technology": "技术",
    "ppm.nav.gantt": "甘特图",
    "brand.name": "Main X · 计划",
    "nav.toggle": "切换导航",
    "nav.cases": "计划",
    "nav.newCase": "新建计划",
    "chrome.language": "语言",
    "nav.share": "分享",
    "nav.text_size": "文字大小",
    "share.copy_link": "复制链接",
    "share.copied": "链接已复制",
    "share.copy_failed": "无法复制 — 请从地址栏复制",
    "chrome.theme": "主题",
    "chrome.theme_system": "跟随此设备",
    "session.title": "会话",
    "session.tokenAttached": "已附加令牌。",
    "session.clearToken": "清除令牌",
    "session.noToken": "无令牌。",
    "session.signIn": "登录",
    "session.pasteToken": "粘贴令牌",
    "session.accessToken": "访问令牌",
    "session.pastePlaceholder": "粘贴访问令牌",
    "session.useToken": "使用令牌",
    "session.hint": "来自 authentication-service（魔法链接登录）。",
    "list.title": "计划",
    "list.new": "新建计划",
    "list.loading": "加载中…",
    "list.empty": "暂无计划。",
    "list.createOne": "创建一个",
    "list.loadFailed": "加载计划失败",
    "detail.loading": "加载中…",
    "detail.notFound": "未找到",
    "detail.caseType": "类型：",
    "detail.status": "状态：",
    "detail.priority": "优先级：",
    "detail.agency": "所属组织：",
    "detail.caseNumber": "代码：",
    "detail.opened": "上级计划：",
    "detail.subjects": "标签：",
    "detail.identifiers": "标识符：",
    "detail.keywords": "关键词：",
    "detail.id": "ID：",
    "detail.edit": "编辑",
    "detail.checkDuplicates": "检查重复",
    "detail.checking": "检查中…",
    "detail.checkFailed": "检查失败",
    "detail.delete": "删除",
    "detail.potentialDuplicates": "潜在重复",
    "detail.noneAboveThreshold": "没有超过匹配阈值的项。",
    "new.title": "新建计划",
    "new.create": "创建",
    "edit.title": "编辑计划",
    "edit.loading": "加载中…",
    "edit.notFound": "未找到",
    "edit.saveChanges": "保存更改",
    "form.title": "名称",
    "form.caseType": "类型",
    "form.status": "状态",
    "form.priority": "优先级",
    "form.caseNumber": "代码",
    "form.openedDate": "上级计划（pid）",
    "form.agencyId": "所属组织 ID",
    "form.agencyName": "所属组织名称",
    "form.alternateTitles": "备用标题",
    "form.subjects": "标签",
    "form.keywords": "关键词",
    "form.sameAs": "相同 URL",
    "form.languages": "语言",
    "form.commaSeparated": "（用逗号分隔）",
    "form.commaSeparatedIso": "（一个语言标签，例如 en 或 zh）",
    "form.identifiers": "标识符",
    "form.valuePlaceholder": "值",
    "form.remove": "移除",
    "form.addIdentifier": "+ 添加标识符",
    "form.empty": "—",
    "form.save": "保存",
    "form.saving": "保存中…",
    "form.titleRequired": "名称为必填项。",
    "form.saveFailed": "保存失败",
    "form.sessionEnded":
      "您的会话已结束。您输入的内容仍在此处：请在新标签页中重新登录，然后保存。",
    "form.signInNewTab": "重新登录（在新标签页中打开）",
    "form.leaveUnsaved": "您有未保存的更改。仍要离开此页面吗？",
    // PPM catalogue views (added 2026-07-18)
    "ppm.nav.dashboard": "仪表盘",
    "ppm.nav.proposals": "提案",
    "ppm.nav.ideas": "想法",
    "ppm.nav.scenarios": "情景",
    "ppm.nav.objectives": "目标",
    "ppm.nav.capacity": "产能",
    "ppm.nav.reports": "报表",
    "ppm.common.loadFailed": "加载失败",
    "ppm.common.actionFailed": "操作失败",
    "ppm.common.loading": "加载中…",
    "ppm.common.asOf": "截至",
    "ppm.common.governance": "治理",
    "ppm.common.schedule": "进度表",
    "ppm.dashboard.title": "组合仪表盘",
    "ppm.dashboard.workItems": "工作项",
    "ppm.dashboard.openProposals": "开放提案",
    "ppm.dashboard.materializedRisks": "已发生风险",
    "ppm.dashboard.exposure": "未决风险敞口",
    "ppm.dashboard.violations": "进度冲突",
    "ppm.dashboard.overAllocated": "超负荷人员",
    "ppm.dashboard.collection": "集合",
    "ppm.dashboard.total": "总计",
    "ppm.dashboard.red": "红",
    "ppm.dashboard.amber": "黄",
    "ppm.dashboard.green": "绿",
    "ppm.dashboard.stages": "阶段",
    "ppm.proposals.title": "工作受理",
    "ppm.proposals.formTitle": "提案标题",
    "ppm.proposals.formSummary": "摘要",
    "ppm.proposals.requested": "申请金额(主单位)",
    "ppm.proposals.open": "新建提案",
    "ppm.proposals.filter": "筛选:",
    "ppm.proposals.allOpen": "全部开放",
    "ppm.proposals.duplicates": "查重?",
    "ppm.proposals.noDuplicates": "未发现重复需求。",
    "ppm.proposals.workItem": "工作项",
    "ppm.ideas.title": "想法",
    "ppm.ideas.formTitle": "想法标题",
    "ppm.ideas.formPitch": "简述",
    "ppm.ideas.capture": "记录",
    "ppm.ideas.convertTarget": "转换目标:",
    "ppm.ideas.toProposal": "转为提案",
    "ppm.ideas.dismiss": "驳回",
    "ppm.ideas.empty": "暂无开放想法 — 请在上方记录。",
    "ppm.scenarios.title": "情景规划",
    "ppm.scenarios.name": "情景名称",
    "ppm.scenarios.cap": "预算上限(主单位)",
    "ppm.scenarios.create": "创建",
    "ppm.scenarios.evaluate": "评估",
    "ppm.scenarios.commit": "确认",
    "ppm.scenarios.feasible": "可行",
    "ppm.scenarios.exposure": "风险",
    "ppm.scenarios.alignment": "对齐度",
    "ppm.objectives.title": "目标 (OKR)",
    "ppm.objectives.formTitle": "目标标题",
    "ppm.objectives.register": "登记",
    "ppm.objectives.alignment": "对齐",
    "ppm.objectives.totalWeight": "总权重",
    "ppm.objectives.mapHint": "请在各工作项的治理面板中将其关联到目标。",
    "ppm.capacity.title": "资源产能",
    "ppm.capacity.person": "人员",
    "ppm.capacity.allocated": "已分配",
    "ppm.capacity.load": "负荷",
    "ppm.capacity.apply": "应用",
    "ppm.capacity.empty": "暂无分配 — 请在工作项的治理面板中添加。",
    "ppm.reports.title": "报表",
    "ppm.reports.name": "报表名称",
    "ppm.reports.save": "保存",
    "ppm.reports.run": "运行",
    "ppm.reports.rows": "行",
    "ppm.gov.title": "治理",
    "ppm.gov.backToItem": "← 返回工作项",
    "ppm.gov.gates": "阶段关口",
    "ppm.gov.recordDecision": "记录决定",
    "ppm.gov.journeyComplete": "阶段关口已全部通过。",
    "ppm.gov.risks": "风险",
    "ppm.gov.raise": "登记",
    "ppm.gov.escalate": "升级",
    "ppm.gov.budget": "预算",
    "ppm.gov.addLine": "添加条目",
    "ppm.gov.benefits": "收益",
    "ppm.gov.declare": "申报",
    "ppm.gov.realize": "实现",
    "ppm.gov.objectives": "目标",
    "ppm.gov.map": "关联",
    "ppm.gov.noMappings": "暂无目标关联。",
    "ppm.gov.milestones": "里程碑",
    "ppm.gov.add": "添加",
    "ppm.gov.complete": "完成",
    "ppm.gov.overdue": "逾期",
    "ppm.gov.done": "已完成",
    "ppm.gov.allocations": "分配",
    "ppm.gov.allocate": "分配",
    "ppm.schedule.title": "组合进度表",
    "ppm.schedule.dependencies": "依赖关系",
    "ppm.schedule.undated": "无日期",
    "ppm.schedule.critical": "关键",
    "ppm.schedule.portfoliosOnly": "进度表按伞形组合绘制。",
    "auth.signin": "登录",
    "auth.signout": "退出登录",
    "share.email": "通过邮件发送链接",
    "share.linkedin": "分享到 LinkedIn",
    "share.reddit": "分享到 Reddit",
    "share.bluesky": "分享到 Bluesky",
    "share.mastodon": "分享到 Mastodon",
    "splash.hero.secondary": "了解详情",
    "splash.benefits.title": "团队为何选择它",
    "splash.features.title": "你可以做什么",
    "splash.trust.title": "以信任为本",
    "splash.trust.1.title": "免密码登录",
    "splash.trust.1.body": "魔法链接发送到你的邮箱：没有密码可泄露或重复使用。",
    "splash.trust.2.title": "基于属性的权限",
    "splash.trust.2.body": "细粒度规则决定谁可以读取、写入、合并或删除。",
    "splash.trust.3.title": "防篡改审计记录",
    "splash.trust.3.body": "仅追加的历史记录会记下每一次更改及操作者。",
    "splash.trust.4.title": "隐私控制",
    "splash.trust.4.body": "除非你有权查看，否则敏感信息会被屏蔽。",
    "splash.trust.5.title": "开放标准",
    "splash.trust.5.body":
      "REST 搭配 OpenAPI，并在医疗系统需要时支持 HL7 FHIR。",
    "splash.trust.6.title": "支持你的语言",
    "splash.trust.6.body":
      "阿拉伯语、中文、德语、英语、法语、印地语、西班牙语和威尔士语。",
    "splash.cta.title": "准备好开始了吗？",
    "splash.cta.body": "通过发送到邮箱的魔法链接登录，无需密码。",
    "splash.hero.title": "每项计划，一个互联视图",
    "splash.hero.subtitle":
      "在一棵递归的计划树中管理组合、项目和产品，从最初的想法到交付，并内置治理、进度计划和审计记录。",
    "splash.benefits.1.title": "一棵计划树",
    "splash.benefits.1.body":
      "任何计划都可以包含其他计划，从整个组合到单个任务。",
    "splash.benefits.2.title": "健康状况一目了然",
    "splash.benefits.2.body": "仪表板汇总所有计划的阶段、风险和预算状态。",
    "splash.benefits.3.title": "更少重复计划",
    "splash.benefits.3.body":
      "创建时匹配会标出疑似重复的计划，合并后只保留一份。",
    "splash.benefits.4.title": "有据可依的决策",
    "splash.benefits.4.body": "管理层、财务和技术视图显示当前需要关注的事项。",
    "splash.benefits.5.title": "顺畅的工作流",
    "splash.benefits.5.body": "看板和燃尽图展示真实进展，而非一厢情愿的状态。",
    "splash.benefits.6.title": "从想法到交付",
    "splash.benefits.6.body": "想法经过人人可见的流程，变成提案，再变成计划。",
    "splash.features.1.title": "递归计划",
    "splash.features.1.body": "可选的类型标签和父级链接，并逐层汇总。",
    "splash.features.2.title": "任务看板",
    "splash.features.2.body": "每项计划都有看板、冲刺和真实的燃尽图。",
    "splash.features.3.title": "治理",
    "splash.features.3.body":
      "阶段关口、风险、预算项、效益和里程碑集于一个面板。",
    "splash.features.4.title": "进度与甘特图",
    "splash.features.4.body":
      "在甘特图上查看带日期的子计划、依赖关系和关键路径。",
    "splash.features.5.title": "需求收集与情景",
    "splash.features.5.body": "收集想法，对提案投票，并比较假设情景下的组合。",
    "splash.features.6.title": "目标与产能",
    "splash.features.6.body":
      "将计划与 OKR 对齐，查看每个人的负载，并标出超额分配。",
    "nav.tour": "导览",
    "splash.hero.tour": "开始导览",
    "tour.head": "开始导览",
    "tour.toc": "本页内容",
    "tour.open": "打开此页面",
    "tour.top": "返回顶部",
    "tour.start.title": "开始之前",
    "tour.start.summary":
      "处理真实数据需要账号。登录不到一分钟，也不需要密码。",
    "tour.start.step.1": "点击右上角的“登录”，输入你的邮箱地址。",
    "tour.start.step.2":
      "打开我们发到邮箱的魔法链接。它只能使用一次，且很快过期。",
    "tour.start.step.3": "你会以已登录状态回到应用，无需记忆或重置任何内容。",
    "tour.start.step.4":
      "使用“登录”旁边的按钮切换主题、语言和文字大小，或分享此页面。",
    "tour.intro":
      "计划登记库的图文导览：如何创建计划、运行交付看板、读懂流程数据、把想法变成计划，并通过治理来推进。",
    "tour.s1.title": "创建计划",
    "tour.s1.summary":
      "用名称、可选的类型标签和上级来登记计划，使其位于同一棵计划树中。",
    "tour.s1.step.1": "打开“计划”并选择“新建”（或直接进入新建计划表单）。",
    "tour.s1.step.2":
      "填写必填的“名称”，再按需选择“类型”“状态”和“优先级”，并添加“代码”、所属组织、标签和关键词。",
    "tour.s1.step.3":
      "设置“上级组合 (pid)”把计划放到另一个计划之内，并添加你已有的标识符。",
    "tour.s1.step.4": "选择“创建”。计划随即保存，并跳转到它的详情页。",
    "tour.s2.title": "查找计划并处理重复",
    "tour.s2.summary":
      "筛选计划列表，打开记录，并在合并前检查它是否与其他计划重复。",
    "tour.s2.step.1":
      "在“计划”中用表格筛选按名称缩小范围，再打开计划查看其类型、状态、代码、所属组织、标签和标识符。",
    "tour.s2.step.2":
      "在详情页选择“检查重复”。可能的匹配项会连同分数显示在“潜在重复”下。",
    "tour.s2.step.3":
      "打开匹配的计划进行对比，然后用“编辑”修正其中任一条记录。",
    "tour.s2.step.4":
      "在“合并”中输入保留计划的 id 和重复计划的 id，选择“加载预览”，再点“合并”。重复项被软删除，并列在“最近合并”中。",
    "tour.s3.title": "运行交付看板",
    "tour.s3.summary": "每个计划都有带冲刺和燃尽图的看板，用来跟踪任务。",
    "tour.s3.step.1": "打开计划并选择“看板”。",
    "tour.s3.step.2": "输入新任务标题、可选的故事点和冲刺，然后选择 Add task。",
    "tour.s3.step.3":
      "在 Todo、In progress、In review、Done 和 Blocked 之间拖动卡片。每次拖动都会保存为一次状态变更。",
    "tour.s3.step.4":
      "在 Sprints 下输入冲刺名称及开始、结束日期，选择 Add sprint。选中它即可查看燃尽图，并使用站会、回顾笔记和速率部分。",
    "tour.s4.title": "读懂计划的流程数据",
    "tour.s4.summary":
      "基于时间的分析显示计划的日历时间花在哪里，而不仅仅是大家有多忙。",
    "tour.s4.step.1": "打开计划并选择 Flow。",
    "tour.s4.step.2":
      "先看核心指标：Service level expectation、Flow efficiency、First pass yield 和 Work in progress。",
    "tour.s4.step.3":
      "在 Aging work in progress 中查看等待时间超出预期的事项，再看 Blocked 和 Rework。",
    "tour.s4.step.4":
      "用 Cumulative flow 时间窗、Constraints 排名和 Distributions 找出拖慢交付的原因。这里不会对任何个人排名。",
    "tour.s5.title": "从想法到计划",
    "tour.s5.summary": "记录一个想法，让大家投票，再经由提案变成真正的计划。",
    "tour.s5.step.1":
      "打开“想法”，用“记录”填写想法标题和简介。大家用向上箭头投票，得票最多的想法排在最前。",
    "tour.s5.step.2":
      "选择转换目标，再点“转为提案”。没人会跟进的想法可以直接驳回。",
    "tour.s5.step.3":
      "打开“提案”（工作受理）。草稿先提交、再审阅，然后批准或拒绝。用 duplicates? 检查重复需求。",
    "tour.s5.step.4":
      "在已批准的提案上选择 promote。它会变成计划，工作项链接会带你过去。",
    "tour.s6.title": "用治理推进计划",
    "tour.s6.summary":
      "一个面板汇集计划的关口、风险、预算、收益、里程碑和资源分配。",
    "tour.s6.step.1": "打开计划并选择“治理”。",
    "tour.s6.step.2":
      "在“阶段关口”下选择一个决定（approved、approved_with_conditions、hold 或 rejected），点“记录决定”进入下一关口。",
    "tour.s6.step.3":
      "提出新风险，风险扩大时上报。添加带类别和计划金额的预算行，声明收益，并在收益到位时标记实现。",
    "tour.s6.step.4":
      "添加里程碑并标记完成，用 Allocate 给人员分配容量。“进度表”链接会画出日期和依赖关系。",
    "signin.sso": "使用 SSO 登录",
    "signin.oidc": "使用 {provider} 登录",
    "signin.oidcError": "登录未完成，请重试。",
    "signin.oidcDenied": "登录已取消，或您的组织不允许登录。",
    "signin.oidcUnavailable": "无法访问登录服务，请稍后再试。",
  },
} as const;

/** The set of valid translation keys (derived from the English catalog). */
export type StringKey = keyof (typeof STRINGS)["en-001"];

/**
 * Every translatable key (the English catalog's key set). Exported so a
 * coverage test can assert that each locale defines every key.
 */
export const STRING_KEYS = Object.keys(STRINGS["en-001"]) as StringKey[];

// WW-1.1, AU-144: the page catalogue of every language but English is loaded only when its locale is used, so a page
// carries English and the one language it shows, not all of them. English is always there, as the fallback.
// Loading merges the catalogue into that locale's table; until then its page keys read English.
const LAZY_PAGES: Partial<
  Record<Locale, () => Promise<Record<string, string>>>
> = {
  "ar-001": () => import("./i18n-pages.ar").then((m) => m.PAGES_AR),
  "bn-001": () => import("./i18n-pages.bn").then((m) => m.PAGES_BN),
  "cy-001": () => import("./i18n-pages.cy").then((m) => m.PAGES_CY),
  "de-001": () => import("./i18n-pages.de").then((m) => m.PAGES_DE),
  "de-de": () => import("./i18n-pages.de").then((m) => m.PAGES_DE),
  "es-001": () => import("./i18n-pages.es").then((m) => m.PAGES_ES),
  "fr-001": () => import("./i18n-pages.fr").then((m) => m.PAGES_FR),
  "hi-001": () => import("./i18n-pages.hi").then((m) => m.PAGES_HI),
  "id-001": () => import("./i18n-pages.id").then((m) => m.PAGES_ID),
  "ja-001": () => import("./i18n-pages.ja").then((m) => m.PAGES_JA),
  "ko-001": () => import("./i18n-pages.ko").then((m) => m.PAGES_KO),
  "pt-001": () => import("./i18n-pages.pt").then((m) => m.PAGES_PT),
  "ru-001": () => import("./i18n-pages.ru").then((m) => m.PAGES_RU),
  "vi-001": () => import("./i18n-pages.vi").then((m) => m.PAGES_VI),
  "zh-001": () => import("./i18n-pages.zh").then((m) => m.PAGES_ZH),
  "zh-cn": () => import("./i18n-pages.zh").then((m) => m.PAGES_ZH),
};
// Not reactive on purpose: `pagesVersion` is what redraws; this only remembers what was loaded.
// eslint-disable-next-line svelte/prefer-svelte-reactivity
const loadedPages = new Set<Locale>();
// Bumped when a catalogue arrives, so text already drawn through `t` is drawn again.
let pagesVersion = $state(0);

/**
 * Load `locale`'s page catalogue if it is loaded lazily and not yet loaded. The `reroute` hook awaits it before any
 * load function runs (so a title made in one is right), and the root layout before the page is drawn.
 */
export async function loadLocale(locale: Locale): Promise<void> {
  if (loadedPages.has(locale)) return;
  const load = LAZY_PAGES[locale];
  if (load)
    Object.assign(STRINGS[locale] as Record<string, string>, await load());
  loadedPages.add(locale);
  pagesVersion += 1;
}

/** Every locale's page catalogue (for tests and tools that read all of them). */
export async function loadAllLocales(): Promise<void> {
  await Promise.all(LOCALES.map((l) => loadLocale(l)));
}

/** Raw per-locale strings table, exposed for coverage testing. */
export const STRINGS_BY_LOCALE: Record<
  Locale,
  Record<string, string>
> = STRINGS;

// MessageFormat 2 reads `{`, `}` and `\` in text as syntax. The catalog is
// plain text with `{name}` placeholders, so convert once at registration:
// escape the text, turn each `{name}` into `{$name}`, and wrap the whole thing
// as a quoted pattern (which also keeps a leading `.` or space literal).
const PLACEHOLDER = /\{([A-Za-z_]\w*)\}/g;

/** One catalog string as an MF2 message. Exported for the coverage test. */
export function toMessageFormat(source: string): string {
  let out = "";
  let last = 0;
  const text = (s: string) =>
    s.replace(/\\/g, "\\\\").replace(/[{}]/g, (c) => `\\${c}`);
  for (const m of source.matchAll(PLACEHOLDER)) {
    out += text(source.slice(last, m.index)) + `{$${m[1]}}`;
    last = (m.index ?? 0) + m[0].length;
  }
  return `{{${out}${text(source.slice(last))}}}`;
}

// Only the interface strings: `translate` reads the page text (`PAGE_KEYS`) from the table above, never from here.
initSveltia({ fallbackLocale: DEFAULT_LOCALE });
for (const locale of LOCALES) {
  addMessages(
    locale,
    Object.fromEntries(
      Object.entries(STRINGS[locale])
        .filter(([k]) => !PAGE_KEYS.has(k))
        .map(([k, v]) => [k, toMessageFormat(v)]),
    ),
  );
}

// Seed the reactive locale from localStorage (default off the browser).
function readStoredLocale(): Locale {
  // Guard on `localStorage` availability, not just `browser`: a jsdom test
  // run can set the browser resolve condition while leaving `localStorage`
  // undefined.
  if (!browser || typeof localStorage === "undefined") return DEFAULT_LOCALE;
  return normalizeLocale(localStorage.getItem(LOCALE_KEY)) ?? DEFAULT_LOCALE;
}

// Reactive current-locale state; mutating it re-renders every `t(...)` call.
let current = $state<Locale>(readStoredLocale());

/**
 * Reactive current-locale store with persistence.
 *
 * Reading `i18n.locale` (or calling {@link t}) inside a component subscribes
 * that component to locale changes, so switching the locale re-renders the UI.
 */
export const i18n = {
  /** The currently selected locale. */
  get locale(): Locale {
    return current;
  },
  /**
   * Switch the active locale and remember the choice. The root layout calls
   * this with the locale named in the URL.
   *
   * @param next - Desired locale (a region subtag like `es-MX` is
   *   accepted); unsupported input falls back to {@link DEFAULT_LOCALE}.
   */
  set(next: string): void {
    const locale = normalizeLocale(next) ?? DEFAULT_LOCALE;
    current = locale;
    void sveltiaLocale.set(locale);
    loadLocale(locale).catch(() => undefined);
    if (browser && typeof localStorage !== "undefined")
      localStorage.setItem(LOCALE_KEY, locale);
  },
  /** The list of supported locales (for rendering the switcher). */
  get locales(): readonly Locale[] {
    return LOCALES;
  },
};

/** Values for a message's `{name}` placeholders. */
export type MessageValues = Record<
  string,
  string | number | boolean | null | undefined
>;

/**
 * Translate `key` in `locale` with graceful fallbacks.
 *
 * Falls back to the English translation when the target locale lacks the
 * key, then to the key string itself if even English lacks it. Pure — safe
 * to unit-test without a Svelte component (does not read reactive state
 * unless `locale` is defaulted to the current locale).
 *
 * @param key - A valid {@link StringKey}.
 * @param locale - Target locale; defaults to the current reactive locale.
 * @param values - Values for the message's `{name}` placeholders.
 * @returns The translated string (or the key as a last resort).
 */
export function translate(
  key: StringKey,
  locale: Locale = current,
  values?: MessageValues,
): string {
  // A plural form only some languages have (`_few`) is no English key: it belongs where its `_other` does (AU-49).
  const sibling = key.replace(
    /_(zero|one|two|few|many)$/,
    "_other",
  ) as StringKey;
  if (PAGE_KEYS.has(key) || PAGE_KEYS.has(sibling))
    return interpolate(rawString(key, locale), values);
  return format(key, {
    locale,
    values: values as Record<string, string | number>,
  });
}

/** The catalogue string for `key` in `locale`, falling back to English then to the key. */
function rawString(key: StringKey, locale: Locale): string {
  return (
    (STRINGS[locale] as Record<string, string>)[key] ??
    (STRINGS[DEFAULT_LOCALE] as Record<string, string>)[key] ??
    key
  );
}

/**
 * Plain `{name}` interpolation for the page catalogue: a value prints as it would in a Svelte
 * template (`null` and `undefined` as nothing, everything else as `String(value)`), with no
 * locale number formatting and no bidi marks, so a page reads exactly as it did before it was
 * translated. A placeholder with no value is left as written.
 */
export function interpolate(template: string, values?: MessageValues): string {
  if (!values) return template;
  return template.replace(/\{([A-Za-z_]\w*)\}/g, (whole, name: string) =>
    name in values ? String(values[name] ?? "") : whole,
  );
}

/**
 * Reactive translation accessor for components: `t("list.title")`.
 *
 * Reads the current reactive locale, so a locale switch re-renders every
 * string rendered through it.
 *
 * @param key - A valid {@link StringKey}.
 * @param values - Values for the message's `{name}` placeholders.
 * @returns The translated string in the current locale.
 */
export function t(key: StringKey, values?: MessageValues): string {
  void pagesVersion;
  return translate(key, current, values);
}

const STRING_KEY_SET: ReadonlySet<string> = new Set(STRING_KEYS);

/**
 * Like {@link t}, for a key put together at run time (`l.enum.${group}.${value}`), which the compiler
 * cannot check. A name that is not a key comes back as it was given, as `t` does for a missing one.
 * Use `t` for a literal key, so a misspelling fails the type check.
 */
export function tDynamic(key: string, values?: MessageValues): string {
  return STRING_KEY_SET.has(key) ? t(key as StringKey, values) : key;
}

// Plurals (WW-1.24 in part). SHARED IN BEHAVIOUR with the workforce planning management UI's `tn` in its
// `i18n.svelte.ts` (WPM-T374): a string that fills a count is a *plural group*, chosen with `Intl.PluralRules` in the
// page's locale, never with `n === 1` (English's rule). Adapted to this catalogue, which is flat: a group is the keys
// `<base>_one`, `<base>_other` and, where a language uses them, `<base>_zero`, `_two`, `_few`, `_many` (CLDR's names),
// where WPM nests them as `<base>.one`. `tests/unit/plurals.test.ts` holds the forms and scans `src/` for the old
// `=== 1 ? …_one : …_other` pattern.

/** The CLDR plural categories, in CLDR's order. */
export const PLURAL_CATEGORIES = [
  "zero",
  "one",
  "two",
  "few",
  "many",
  "other",
] as const;
export type PluralCategory = (typeof PLURAL_CATEGORIES)[number];

/** The base key of a plural group: `p.common.business_day` for `…_one` and `…_other`. */
type PluralBase<K> = K extends `${infer B}_other`
  ? `${B}_one` extends StringKey
    ? B
    : never
  : never;
export type PluralKey = PluralBase<StringKey>;

/** Every plural group's base key, from the English catalogue (a key `X_other` with an `X_one` beside it). */
export const PLURAL_KEYS = STRING_KEYS.filter(
  (k) => k.endsWith("_other") && STRING_KEY_SET.has(`${k.slice(0, -6)}_one`),
).map((k) => k.slice(0, -6)) as PluralKey[];

/** The plural categories `locale` uses for whole and decimal counts (`Intl.PluralRules`). */
export function pluralCategories(locale: string): PluralCategory[] {
  try {
    const have = new Intl.PluralRules(locale).resolvedOptions()
      .pluralCategories as string[];
    return PLURAL_CATEGORIES.filter((c) => have.includes(c));
  } catch {
    return ["one", "other"];
  }
}

/** The CLDR plural category of `count` in `locale`: "one" for 1 in English, "few" for 3 in Arabic, "other" for anything in Chinese. */
export function pluralCategory(count: number, locale: string): PluralCategory {
  try {
    return new Intl.PluralRules(locale).select(count) as PluralCategory;
  } catch {
    return Math.abs(count) === 1 ? "one" : "other";
  }
}

/**
 * The key of plural group `base` for `count` in `locale`: the locale's own category, then the group's `other` in that
 * locale, and only then English's form by English's rules (a locale with no text for the group reads English, as
 * {@link translate} does for any missing key). Pure.
 */
export function pluralKey(
  base: PluralKey,
  count: number,
  locale: Locale = current,
): StringKey {
  const table = STRINGS[locale] as Record<string, string>;
  const category = pluralCategory(count, locale);
  for (const k of [`${base}_${category}`, `${base}_other`])
    if (table[k] !== undefined) return k as StringKey;
  const en = `${base}_${pluralCategory(count, DEFAULT_LOCALE)}`;
  return (STRING_KEY_SET.has(en) ? en : `${base}_other`) as StringKey;
}

/** The text of plural group `base` for `count` in `locale`, placeholders filled. Pure. */
export function translatePlural(
  base: PluralKey,
  count: number,
  locale: Locale = current,
  values?: MessageValues,
): string {
  return translate(pluralKey(base, count, locale), locale, values);
}

/**
 * Reactive plural translation: `tn("p.common.business_day", n, { n })` picks the CLDR form for `n` in the page's
 * locale and fills the placeholders. The count is passed in `values` under the name the string uses; `count` only
 * chooses the form.
 */
export function tn(
  base: PluralKey,
  count: number,
  values?: MessageValues,
): string {
  void pagesVersion;
  return translatePlural(base, count, current, values);
}

/**
 * An app path under the current locale: `localeHref("/plans")` is
 * `/cy-001/plans` while Welsh is showing. Reactive, like {@link t}. Use it for
 * every in-app `href` and `goto`.
 */
export function localeHref(path: string): string {
  return localizePath(path, current);
}

/**
 * A page's `<title>` for the load functions (`page.data.title`). The language comes from the URL,
 * not from the reactive store: a load runs before the layout has switched the store to a newly
 * chosen language, and the URL is already right.
 */
export function pageTitle(
  url: { pathname: string },
  key: StringKey,
  values?: MessageValues,
): string {
  return translate(key, localeOfPath(url.pathname) ?? DEFAULT_LOCALE, values);
}
