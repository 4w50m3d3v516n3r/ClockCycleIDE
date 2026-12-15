// For tests: as much of Monaco's model as the designers use.

interface Edit {
  range: { startLineNumber: number; startColumn: number; endLineNumber: number; endColumn: number };
  text: string;
}

export class FakeModel {
  text = "";
  #old: string[] = [];
  #heard = () => {};
  getValue = () => this.text;
  getLineCount = () => this.text.split("\n").length;
  getLineMaxColumn = (n: number) => this.text.split("\n")[n - 1]!.length + 1;
  onDidChangeContent = (f: () => void) => (this.#heard = f);
  getFullModelRange = () => {
    const n = this.getLineCount();
    return { startLineNumber: 1, startColumn: 1, endLineNumber: n, endColumn: this.getLineMaxColumn(n) };
  };
  uri = { path: "/project/assets/tune.song.ron" };
  pushStackElement = () => {};
  pushEditOperations(_: unknown, [e]: [Edit]) {
    const at = (line: number, column: number) => this.text.split("\n").slice(0, line - 1).join("\n").length + (line > 1 ? 1 : 0) + column - 1;
    this.#old.push(this.text);
    this.text = this.text.slice(0, at(e.range.startLineNumber, e.range.startColumn)) + e.text + this.text.slice(at(e.range.endLineNumber, e.range.endColumn));
    this.#heard();
  }
  /** As if the person had typed it. */
  setValue(text: string) {
    this.#old.push(this.text);
    this.text = text;
    this.#heard();
  }
  undo() {
    this.text = this.#old.pop()!;
    this.#heard();
  }
}
