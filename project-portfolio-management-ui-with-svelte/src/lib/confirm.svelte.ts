// One pending yes/no question at a time, answered by `ConfirmHost` (mounted once in the layout).
// Replaces the browser's `confirm()`, whose text and buttons follow the browser, not the chosen locale.

type Pending = {
  message: string;
  /** The words of a box offered with the question, never ticked to begin with. */
  tick?: string;
  ticked: boolean;
  resolve: (yes: boolean) => void;
};

export const confirmState = $state<{ pending: Pending | null }>({
  pending: null,
});

/** Ask the person to confirm. Resolves true on OK, false on Cancel or Escape. A second question while
 * one is open answers the first "no", so no promise is left hanging. */
export function askConfirm(message: string): Promise<boolean> {
  return ask(message).then((answer) => answer.yes);
}

/** Ask as `askConfirm` does, offering a box as well. `ticked` is false unless they ticked it and confirmed. */
export function askConfirmWith(
  message: string,
  tick: string,
): Promise<{ yes: boolean; ticked: boolean }> {
  return ask(message, tick);
}

function ask(
  message: string,
  tick?: string,
): Promise<{ yes: boolean; ticked: boolean }> {
  confirmState.pending?.resolve(false);
  return new Promise((resolve) => {
    confirmState.pending = {
      message,
      tick,
      ticked: false,
      resolve: (yes) =>
        resolve({ yes, ticked: yes && confirmState.pending?.ticked === true }),
    };
  });
}

/** Close the open question with `yes`. */
export function answerConfirm(yes: boolean): void {
  // Resolved first, as the answer reads the box.
  confirmState.pending?.resolve(yes);
  confirmState.pending = null;
}
