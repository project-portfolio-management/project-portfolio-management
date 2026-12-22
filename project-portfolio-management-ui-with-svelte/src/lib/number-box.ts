// What a `type="number"` box holds (AU-163). Svelte binds it to a number, and to `null` once it is emptied; it is
// never `""`. Asking whether the value is `""`, trimming it or taking it for true or false is wrong for one of an
// emptied box, a typed one and 0, so every page reads its boxes through here. Pure and tested.

/** The value bound to a number box: a number, or nothing when the box is empty. */
export type NumberBox = number | null | undefined;

/** The number in the box, or `null` when it holds none. 0 is a number. */
export const numberIn = (box: NumberBox): number | null =>
  typeof box === "number" && Number.isFinite(box) ? box : null;

/** The same for a query or a field that is left out when empty. */
export const numberOrLeftOut = (box: NumberBox): number | undefined =>
  numberIn(box) ?? undefined;
