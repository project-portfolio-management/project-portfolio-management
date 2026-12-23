<!--
  Cumulative flow diagram — the board's composition over time, as a
  stacked area chart.

  Bands stack bottom-to-top by what the plan's states mean: finished work at
  the bottom (it only ever grows), then what is being worked on, what waits,
  and what has not started on top. Read that way the chart answers two
  questions at a glance that no table does: the **vertical gap** between the
  top line and the finished band is work in progress, and the **horizontal
  distance** between the two is approximately the cycle time — Little's Law
  read straight off the picture. The states are those of the plan's workflow
  (`cumulative-flow-view.ts`); a plan with more states than the palette has
  colours gets one band for each meaning, and the table keeps every state.

  Colours are the validated categorical palette, assigned to bands in a
  fixed order (never cycled, and never re-assigned when a band goes
  empty — colour follows the status, not its rank). Adjacent stacked
  pairs are what the palette's CVD gate is measured on, and this
  assignment puts the bands on adjacent slots deliberately. Three light
  slots sit below 3:1 against the surface, so the table view below is
  not optional decoration — it is the relief the palette requires.
-->
<script lang="ts">
  import { rowOf } from "#lib/row-of.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import { bandsOf, inBand, stackedStates, type Band } from "#lib/cumulative-flow-view.js";
  import { i18n, t, type StringKey } from "#lib/i18n.svelte.js";
  import { translated } from "#lib/issue-view.js";
  import { CATEGORY_KEY } from "#lib/plan-readings-view.js";
  import { isSeeded } from "#lib/task-state.js";
  import type { PlanWorkflow } from "#lib/api/ppm.js";
  import { formatDayMonth } from "#lib/locale-format.js";
  import type { FlowSample } from "#lib/api/tba.js";

  interface Props {
    /** Daily samples, oldest first. */
    samples: FlowSample[];
    /** The service's derivation note, shown verbatim. */
    note?: string;
    /** The plan's task workflow; without it the built-in states are meant. */
    workflow?: PlanWorkflow | null;
  }
  let { samples, note = "", workflow = null }: Props = $props();

  /** The words the chart has for the built-in states. */
  const BUILT_IN: Record<string, StringKey> = {
    done: "p.plans.pid.onboarding.done",
    in_review: "c.CumulativeFlow.in_review",
    in_progress: "c.CumulativeFlow.in_progress",
    blocked: "p.plans.pid.flow.blocked",
    todo: "c.CumulativeFlow.todo",
  };
  function nameOf(key: string): string {
    const own = workflow?.workflow.states.find((s) => s.key === key);
    const word = BUILT_IN[key];
    if (!own) return word ? t(word) : key;
    return translated(own.labels, i18n.locale) ?? (word && isSeeded(own) ? t(word) : own.label);
  }
  const states = $derived(stackedStates(workflow, samples));
  const bands = $derived(
    bandsOf(workflow, samples).map((b) => ({ ...b, label: b.category ? t(CATEGORY_KEY[b.category] ?? "p.readings.cat_other") : nameOf(b.id) })),
  );
  const grouped = $derived(bands.some((b) => b.category !== null));

  const W = 720;
  const H = 260;
  const PAD = { top: 12, right: 16, bottom: 30, left: 40 };

  let showTable = $state(false);
  let hover = $state<number | null>(null);

  const peak = $derived(
    Math.max(1, ...samples.map((s) => s.total)),
  );
  const plotW = $derived(W - PAD.left - PAD.right);
  const plotH = $derived(H - PAD.top - PAD.bottom);

  function x(index: number): number {
    const n = samples.length;
    if (n <= 1) return PAD.left + plotW / 2;
    return PAD.left + (index / (n - 1)) * plotW;
  }
  function y(value: number): number {
    return PAD.top + plotH - (value / peak) * plotH;
  }

  /**
   * Cumulative tops per band per sample. Index `b` holds the running
   * total through band `b`, so band `b`'s polygon runs between
   * `tops[b - 1]` and `tops[b]`.
   */
  const tops = $derived(
    bands.map((_, b) =>
      samples.map((sample) =>
        bands.slice(0, b + 1).reduce(
          (sum, band) => sum + inBand(sample, band),
          0,
        ),
      ),
    ),
  );

  /** The filled polygon for one band: its top edge, then back along the one below. */
  function bandPath(b: number): string {
    if (samples.length === 0) return "";
    const upper = tops[b] ?? [];
    const lower = b === 0 ? samples.map(() => 0) : (tops[b - 1] ?? []);
    const forward = upper.map((v, i) => `${x(i)},${y(v)}`).join(" ");
    const back = lower
      .map((v, i) => `${x(i)},${y(v)}`)
      .reverse()
      .join(" ");
    return `${forward} ${back}`;
  }

  /** Whether a band is present anywhere in the window (an all-zero band is dropped from the legend, not recoloured). */
  function bandUsed(band: Band): boolean {
    return samples.some((s) => inBand(s, band) > 0);
  }

  const ticks = $derived(
    samples.length === 0
      ? []
      : [0, Math.floor((samples.length - 1) / 2), samples.length - 1]
          .filter((i, at, all) => all.indexOf(i) === at)
          .map((i) => ({ i, label: dayLabel(samples[i]?.at_ms ?? 0) })),
  );

  function dayLabel(ms: number): string {
    return formatDayMonth(new Date(ms).toISOString().slice(0, 10));
  }

  /** The sample under the pointer, narrowed for the template. */
  const hoveredSample = $derived(
    hover === null ? undefined : samples[hover],
  );

  /** Nearest sample to a pointer position — the hit area is the whole column, not the line. */
  function onMove(event: PointerEvent) {
    const svg = event.currentTarget as SVGSVGElement;
    const box = svg.getBoundingClientRect();
    const px = ((event.clientX - box.left) / box.width) * W;
    if (samples.length === 0) return;
    const ratio = (px - PAD.left) / plotW;
    hover = Math.max(
      0,
      Math.min(samples.length - 1, Math.round(ratio * (samples.length - 1))),
    );
  }

  const columns: DataGridColumn[] = $derived([
    { id: "day", header: t("c.CumulativeFlow.day"), rowHeader: true, accessor: (r) => dayLabel(rowOf<FlowSample>(r).at_ms) },
    ...states.map((s): DataGridColumn => ({ id: s.key, header: nameOf(s.key), align: "end", accessor: (r) => rowOf<FlowSample>(r).counts[s.key] ?? 0 })),
    { id: "total", header: t("c.CumulativeFlow.total"), align: "end" },
  ]);
</script>

<figure class="cfd viz-root">
  <figcaption>
    <strong>{t("c.CumulativeFlow.cumulative_flow")}</strong>
    <span class="muted">
      {t("c.CumulativeFlow.the_vertical_gap_above_done")}
    </span>
  </figcaption>

  {#if samples.length === 0}
    <p class="muted">{t("c.CumulativeFlow.no_samples_in_this_window")}</p>
  {:else}
    <ul class="legend">
      {#each bands as band (band.id)}
        {#if bandUsed(band)}
          <li>
            <span class="swatch" style:background="var(--series-{band.slot})"
            ></span>
            {band.label}
          </li>
        {/if}
      {/each}
    </ul>
    {#if grouped}<p class="muted" data-testid="cfd-grouped">{t("c.CumulativeFlow.grouped")}</p>{/if}

    <svg
      viewBox={`0 0 ${W} ${H}`}
      role="img"
      aria-label={t("c.CumulativeFlow.chart_label", { days: samples.length, peak })}
      onpointermove={onMove}
      onpointerleave={() => (hover = null)}
    >
      <!-- Recessive hairline grid: solid, one shade off the surface. -->
      {#each [0, 0.5, 1] as fraction (fraction)}
        <line
          x1={PAD.left}
          x2={W - PAD.right}
          y1={y(peak * fraction)}
          y2={y(peak * fraction)}
          class="grid"
        />
        <text x={PAD.left - 6} y={y(peak * fraction) + 4} class="tick end">
          {Math.round(peak * fraction)}
        </text>
      {/each}

      {#each bands as band, b (band.id)}
        {#if bandUsed(band)}
          <!-- The 2px surface gap separates touching bands; it is drawn
               as a stroke in the surface colour, never a border. -->
          <polygon
            points={bandPath(b)}
            fill={`var(--series-${band.slot})`}
            stroke="var(--surface-1)"
            stroke-width="2"
            stroke-linejoin="round"
          />
        {/if}
      {/each}

      {#each ticks as tick (tick.i)}
        <!-- The end ticks anchor inward: centring them would push the
             first and last labels outside the plot, where the container
             clips them. -->
        <text
          x={x(tick.i)}
          y={H - 10}
          class="tick {tick.i === 0
            ? 'start'
            : tick.i === samples.length - 1
              ? 'end'
              : 'mid'}">{tick.label}</text
        >
      {/each}

      {#if hover !== null && samples[hover]}
        <line
          x1={x(hover)}
          x2={x(hover)}
          y1={PAD.top}
          y2={PAD.top + plotH}
          class="crosshair"
        />
      {/if}
    </svg>

    {#if hoveredSample}
      {@const sample = hoveredSample}
      <div class="tooltip" role="status">
        <strong>{dayLabel(sample.at_ms)}</strong>
        <span>{t("c.CumulativeFlow.total_in_progress_done", { total: sample.total, work_in_progress: sample.work_in_progress, done: sample.done })}</span>
        <ul>
          {#each bands as band (band.id)}
            {#if inBand(sample, band) > 0}
              <li>
                <span
                  class="swatch"
                  style:background="var(--series-{band.slot})"
                ></span>
                {band.label}: {inBand(sample, band)}
              </li>
            {/if}
          {/each}
        </ul>
      </div>
    {/if}

    <button
      type="button"
      class="link"
      onclick={() => (showTable = !showTable)}
      aria-expanded={showTable}
    >
      {showTable ? t("c.CumulativeFlow.hide_the_numbers") : t("c.CumulativeFlow.show_the_numbers")}
    </button>

    {#if showTable}
      <DataTable label={t("c.CumulativeFlow.day")} caption={t("c.CumulativeFlow.every_value_in_the_chart", { note })} columns={columns} rows={samples} rowId={(r) => String(r.at_ms)} sortable={false} testid="cfd-table" />
    {/if}
  {/if}
</figure>

<style>
  /* The validated categorical palette. Light values on :root; the dark
     steps are declared under BOTH the OS media query and the explicit
     theme stamp, so the app's theme picker wins in either direction. */
  .viz-root {
    color-scheme: light;
    --surface-1: #fcfcfb;
    --text-primary: #0b0b0b;
    --text-secondary: #52514e;
    --grid: #e6e5e1;
    --series-1: #2a78d6;
    --series-2: #eb6834;
    --series-3: #1baf7a;
    --series-4: #eda100;
    --series-5: #e87ba4;
  }
  @media (prefers-color-scheme: dark) {
    :root:where(:not([data-theme="light"])) .viz-root {
      color-scheme: dark;
      --surface-1: #1a1a19;
      --text-primary: #ffffff;
      --text-secondary: #c3c2b7;
      --grid: #383835;
      --series-1: #3987e5;
      --series-2: #d95926;
      --series-3: #199e70;
      --series-4: #c98500;
      --series-5: #d55181;
    }
  }
  :root[data-theme="dark"] .viz-root {
    color-scheme: dark;
    --surface-1: #1a1a19;
    --text-primary: #ffffff;
    --text-secondary: #c3c2b7;
    --grid: #383835;
    --series-1: #3987e5;
    --series-2: #d95926;
    --series-3: #199e70;
    --series-4: #c98500;
    --series-5: #d55181;
  }

  .cfd {
    margin: 0 0 1.5rem;
    background: var(--surface-1);
    color: var(--text-primary);
    padding: 0.75rem;
    border-radius: 6px;
    position: relative;
  }
  figcaption {
    display: flex;
    gap: 0.75rem;
    align-items: baseline;
    flex-wrap: wrap;
    margin-bottom: 0.5rem;
  }
  .muted {
    color: var(--text-secondary);
    font-size: 0.85rem;
  }
  svg {
    width: 100%;
    height: auto;
    display: block;
    touch-action: none;
  }
  .grid {
    stroke: var(--grid);
    stroke-width: 1;
  }
  .crosshair {
    stroke: var(--text-secondary);
    stroke-width: 1;
  }
  .tick {
    fill: var(--text-secondary);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }
  .tick.end {
    text-anchor: end;
  }
  .tick.mid {
    text-anchor: middle;
  }
  .tick.start {
    text-anchor: start;
  }
  .legend {
    list-style: none;
    display: flex;
    gap: 1rem;
    flex-wrap: wrap;
    padding: 0;
    margin: 0 0 0.5rem;
    font-size: 0.85rem;
  }
  .legend li,
  .tooltip li {
    display: flex;
    align-items: center;
    gap: 0.35rem;
  }
  .swatch {
    width: 12px;
    height: 12px;
    border-radius: 3px;
    display: inline-block;
    flex: none;
  }
  .tooltip {
    margin-top: 0.5rem;
    font-size: 0.85rem;
    display: flex;
    gap: 0.75rem;
    align-items: center;
    flex-wrap: wrap;
  }
  .tooltip ul {
    list-style: none;
    display: flex;
    gap: 0.75rem;
    flex-wrap: wrap;
    padding: 0;
    margin: 0;
  }
  button.link {
    background: none;
    border: 0;
    padding: 0.25rem 0;
    color: inherit;
    text-decoration: underline;
    cursor: pointer;
    font-size: 0.85rem;
  }
</style>
