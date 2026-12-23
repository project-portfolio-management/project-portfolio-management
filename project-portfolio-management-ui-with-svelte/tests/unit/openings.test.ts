// AU-180: an answer is for the opening of the form that was sent, not for whatever form shows the same record.
import { describe, expect, it } from "vitest";
import { Openings } from "../../src/lib/openings";

type Form = { title: string; words: string; tags: string[] };
const form = (title: string, words = "", tags: string[] = []): Form => ({
  title,
  words,
  tags,
});

describe("the form that was sent is still the one on the screen", () => {
  it("may close when nothing more was typed, and not when something was", () => {
    const openings = new Openings<Form>();
    openings.open("r1", form("Old"));
    const save = openings.sent(form("New"));
    expect(save.done(form("New"))).toBe(true);
    expect(save.done(form("New", "more"))).toBe(false);
  });

  it("takes what is stored, and keeps what was typed since the save", () => {
    const openings = new Openings<Form>();
    openings.open("r1", form("Old"));
    const save = openings.sent(form(" New "));
    expect(save.refill(form(" New ", "more"), form("New"))).toEqual(
      form("New", "more"),
    );
    // Read again: the first refill is what the form was last filled with.
    expect(save.refill(form("New", "more"), form("New", "theirs"))).toEqual(
      form("New", "more"),
    );
    expect(save.refill(form("New", "more"), form("Newer", "theirs"))).toEqual(
      form("Newer", "more"),
    );
  });

  it("remembers what was sent, not the object that was given", () => {
    const openings = new Openings<Form>();
    const filled = form("Old");
    openings.open("r1", filled);
    const typed = form("New");
    const save = openings.sent(typed);
    typed.title = "Newer";
    filled.title = "changed";
    expect(save.done(typed)).toBe(false);
    openings.open("r1", form("Old"));
    expect(save.refill(form("Old"), form("New")).title).toBe("New");
  });
});

describe("the same record opened again before the answer", () => {
  const again = () => {
    const openings = new Openings<Form>();
    openings.open("r1", form("Old", "as it was"));
    const save = openings.sent(form("New", "as it was"));
    openings.open("r1", form("Old", "as it was"));
    return save;
  };

  it("does not close, also when it reads as what was sent", () => {
    expect(again().done(form("New", "as it was"))).toBe(false);
    expect(again().still).toBe(false);
    expect(again().here).toBe(true);
  });

  it("shows what is stored where nothing was typed since that opening", () => {
    expect(
      again().refill(form("Old", "typed"), form("New", "as it was")),
    ).toEqual(form("New", "typed"));
    // The service need not answer with the record.
    expect(again().refill(form("Old", "typed"))).toEqual(form("New", "typed"));
  });
});

describe("another form on the screen", () => {
  it("is left as it is: another record, or a second new one", () => {
    for (const [first, second] of [
      ["r1", "r2"],
      ["r1", null],
      [null, "r1"],
      [null, null],
    ] as const) {
      const openings = new Openings<Form>();
      openings.open(first, form(""));
      const save = openings.sent(form("New"));
      openings.open(second, form(""));
      save.became("made");
      expect(save.here, `${first} then ${second}`).toBe(false);
      expect(save.done(form("New"))).toBe(false);
      expect(save.refill(form("mine"), form("New"))).toEqual(form("mine"));
    }
  });

  it("opened on the record that was just made is the same record", () => {
    const openings = new Openings<Form>();
    openings.open(null, form(""));
    const making = openings.sent(form("New"));
    making.became("made");
    const save = openings.sent(form("Newer"));
    openings.open("made", form("New"));
    expect(save.refill(form("New"), form("Newer"))).toEqual(form("Newer"));
    expect(making.still).toBe(false);
  });
});

it("a number box that was empty at the save keeps what is typed in it", () => {
  const openings = new Openings<{ days: number | undefined }>();
  openings.open("r1", { days: 3 });
  const save = openings.sent({ days: undefined });
  expect(save.refill({ days: 5 })).toEqual({ days: 5 });
});

it("an entry that moved in its list is still the same opening", () => {
  const openings = new Openings<Form>();
  openings.open(3, form("Old"));
  openings.moved(2);
  const save = openings.sent(form("New"));
  expect(save.done(form("New"))).toBe(true);
  openings.open(3, form("Another"));
  expect(save.here).toBe(false);
  openings.open(2, form("Old"));
  expect(save.here).toBe(true);
});

it("fields that belong together stay together, and choices are ticked one by one", () => {
  const openings = new Openings<Form>();
  openings.open("r1", form("Old", "", ["a", "b"]));
  const save = openings.sent(form("New", "x", ["a", "b"]));
  expect(
    save.refill(
      form("New", "typed", ["b", "c"]),
      form("N", "x", ["d", "b", "a"]),
      {
        together: [["title", "words"]],
        choices: ["tags"],
      },
    ),
  ).toEqual(form("New", "typed", ["d", "b", "c"]));
});
