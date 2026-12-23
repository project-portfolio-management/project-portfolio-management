// Which opening of a form an answer is about (AU-180). A form that is refilled or closed after a save asks "is this still the form
// that was sent?". The record it shows does not answer that: the reader may have closed the form and opened the same record again,
// or begun a second new record, before the answer came. So every opening has a number, taken at the save and compared at the answer.

import { rebasedChoices, rebasedForm, same } from "./rebase.js";

/** The record a form is open on; `null` for one that is not stored yet. */
type Id = string | number | null;

/** How the fields of a form are filled again. */
interface Refill<F> {
  /** Fields that mean something only with each other, as for `rebasedForm`. */
  together?: ReadonlyArray<readonly (keyof F)[]>;
  /** Fields that hold a list of ticked choices, as for `rebasedChoices`. */
  choices?: readonly (keyof F)[];
}

/** One save of a form, asked about when its answer is here. */
export interface Sent<F> {
  /** The form on the screen is the very opening that was sent. A reader may have closed it since: closing is no opening. */
  readonly still: boolean;
  /** As `still`, or the same stored record was opened again meanwhile. Two new records are never the same one. */
  readonly here: boolean;
  /** Whether the form may close: it is the opening that was sent, and nothing was typed in it since. */
  done(mine: F): boolean;
  /**
   * What the form holds from now on. `now` is the record as stored; without it, what was sent. A field typed in since the save, or since
   * the later opening of the same record, keeps its text; the others take what is stored. Another record's form is left as it is, and
   * so is the form once a later save of the same record was sent: a slow reload after the first save must not undo the second.
   */
  refill(mine: F, now?: F, how?: Refill<F>): F;
  /** The new record that was sent is stored as `id`: a form still open on it changes that one from now on. */
  became(id: string | number): void;
}

/** As it is now, also of a `$state` proxy. A number input that is empty holds `undefined`, so JSON would lose its field. */
function copy<T>(value: T): T {
  if (Array.isArray(value)) return value.map(copy) as T;
  if (value === null || typeof value !== "object") return value;
  return Object.fromEntries(
    Object.entries(value).map(([k, v]) => [k, copy(v)]),
  ) as T;
}

export class Openings<F extends object> {
  #turn = 0;
  #id: Id = null;
  #filled: F | null = null;
  #saves: { turn: number; id: Id }[] = [];

  /** The form was filled for a record: call it at every opening, also when a new record is begun and when the form is emptied. */
  open(id: Id, filled: F): void {
    this.#turn += 1;
    this.#id = id;
    this.#filled = copy(filled);
  }

  /** The record on the form is found under another id from now on, as when an entry of a list moves up. It is the same opening. */
  moved(id: string | number): void {
    this.#id = id;
  }

  /** The form is being saved as it is now: call it before the first `await`, and keep the answer. */
  sent(form: F): Sent<F> {
    const [turn, id, sent] = [this.#turn, this.#id, copy(form)];
    let first = true;
    const place = this.#saves.push({ turn, id });
    const overtaken = () =>
      this.#saves
        .slice(place)
        .some((s) => s.turn === turn || (id !== null && s.id === id));
    const still = () => this.#turn === turn;
    const here = () => still() || (id !== null && this.#id === id);
    return {
      get still() {
        return still();
      },
      get here() {
        return here();
      },
      done: (mine) => still() && same(sent, mine),
      refill: (mine, now = copy(sent), { together, choices = [] } = {}) => {
        if (!here() || overtaken()) return mine;
        const was = still() && first ? sent : (this.#filled ?? sent);
        first = false;
        this.#filled = copy(now);
        const out = rebasedForm(was, mine, now, together);
        for (const k of choices)
          out[k] = rebasedChoices(
            was[k] as readonly unknown[],
            mine[k] as readonly unknown[],
            now[k] as readonly unknown[],
          ) as F[typeof k];
        return out;
      },
      became: (stored) => {
        if (still()) this.#id = stored;
      },
    };
  }
}
