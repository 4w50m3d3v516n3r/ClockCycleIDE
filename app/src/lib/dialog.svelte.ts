// Questions to the person, one after the other.
import { t } from "./strings";

export interface Question {
  title: string;
  text?: string;
  /** With a text field: what is in it at the beginning. */
  input?: string;
  /** A table below the text. */
  table?: { head: readonly string[]; rows: readonly (readonly string[])[] };
  /** The first is the usual one (Enter). Escape is always null. */
  buttons: { id: string; label: string; danger?: boolean }[];
  resolve: (answer: { id: string; input: string } | null) => void;
}

class Dialogs {
  waiting = $state.raw<Question[]>([]);

  ask(title: string, text: string, buttons: Question["buttons"]): Promise<string | null> {
    return this.#add({ title, text, buttons }).then((a) => a?.id ?? null);
  }

  prompt(title: string, input = ""): Promise<string | null> {
    return this.#add({ title, input, buttons: [{ id: "ok", label: t.ok }] }).then((a) => a?.input.trim() || null);
  }

  tell(title: string, problem: unknown): Promise<unknown> {
    return this.#add({ title, text: String(problem), buttons: [{ id: "ok", label: t.ok }] });
  }

  /** A text and a table, to read. */
  show(title: string, text: string, table: Question["table"]): Promise<unknown> {
    return this.#add({ title, text, table, buttons: [{ id: "ok", label: t.ok }] });
  }

  #add(q: Omit<Question, "resolve">): Promise<{ id: string; input: string } | null> {
    return new Promise((done) => {
      const all: Question = {
        ...q,
        resolve: (a) => {
          this.waiting = this.waiting.filter((x) => x !== all);
          done(a);
        },
      };
      this.waiting = [...this.waiting, all];
    });
  }
}

export const dialogs = new Dialogs();
