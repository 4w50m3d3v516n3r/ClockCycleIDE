// Monaco with what we need: all of the editor, and colours for Rust, our assembler, and a few more.
import "monaco-editor/features/register.all";
import "monaco-editor/languages/definitions/rust/register";
import "monaco-editor/languages/definitions/markdown/register";
import "monaco-editor/languages/definitions/ini/register";
import * as monaco from "monaco-editor/editor/editor.api";
import EditorWorker from "monaco-editor/editor/editor.worker?worker";

self.MonacoEnvironment = { getWorker: () => new EditorWorker() };

// The mos assembler in the .s files: LLVM's directives, the 6502's instructions.
const OPCODES =
  "adc and asl bcc bcs beq bit bmi bne bpl brk bvc bvs clc cld cli clv cmp cpx cpy dec dex dey eor inc inx iny jmp jsr lda ldx ldy lsr nop ora pha php pla plp rol ror rti rts sbc sec sed sei sta stx sty tax tay tsx txa txs tya " +
  "slo rla sre rra sax lax dcp isc anc alr arr axs sbx las tas shx shy sha";

monaco.languages.register({ id: "mos-asm", extensions: [".s", ".inc"], aliases: ["6502 assembler"] });
monaco.languages.setLanguageConfiguration("mos-asm", {
  comments: { lineComment: ";", blockComment: ["/*", "*/"] },
  brackets: [["(", ")"]],
  autoClosingPairs: [{ open: '"', close: '"' }, { open: "(", close: ")" }],
});
monaco.languages.setMonarchTokensProvider("mos-asm", {
  ignoreCase: true,
  opcodes: OPCODES.split(" "),
  tokenizer: {
    root: [
      [/;.*$|\/\/.*$/, "comment"],
      [/\/\*/, "comment", "@block"],
      [/^\s*[\w.$]+:/, "type"],
      [/\d+:/, "type"],
      [/\.[a-z_][\w]*/, "keyword.directive"],
      [/#?\$[0-9a-f]+|#?0x[0-9a-f]+|#?%[01]+|#?\d+[bf]?\b/, "number"],
      [/"([^"\\]|\\.)*"/, "string"],
      [/'.'?/, "string"],
      [/\b[axy]\b(?!\s*=)/, "variable.predefined"],
      [/[a-z_]\w*/, { cases: { "@opcodes": "keyword", "@default": "identifier" } }],
    ],
    block: [[/\*\//, "comment", "@pop"], [/./, "comment"]],
  },
});
monaco.languages.register({ id: "toml", extensions: [".toml", ".lock"] });
monaco.languages.setLanguageConfiguration("toml", { comments: { lineComment: "#" }, brackets: [["[", "]"], ["{", "}"]] });
monaco.languages.setMonarchTokensProvider("toml", {
  tokenizer: {
    root: [
      [/#.*$/, "comment"],
      [/^\s*\[\[?[^\]]*\]\]?/, "type"],
      [/^\s*[\w."-]+(?=\s*=)/, "variable"],
      [/"([^"\\]|\\.)*"|'[^']*'/, "string"],
      [/\b(true|false)\b/, "keyword"],
      [/\b\d[\d_.]*\b/, "number"],
    ],
  },
});

monaco.editor.defineTheme("clockcycle", {
  base: "vs-dark",
  inherit: true,
  rules: [
    { token: "comment", foreground: "8d88a6" },
    { token: "keyword", foreground: "b9a7f5" },
    { token: "keyword.directive", foreground: "e0a070" },
    { token: "type", foreground: "7fd0c6" },
    { token: "number", foreground: "d9d48a" },
    { token: "string", foreground: "a3d79a" },
  ],
  colors: {
    "editor.background": "#1b1a24",
    "editorGutter.background": "#1b1a24",
    "editor.lineHighlightBackground": "#ffffff08",
    "editorLineNumber.foreground": "#938fac",
    "editorLineNumber.activeForeground": "#c9c5de",
    "editorWidget.background": "#262433",
    "editorWidget.border": "#3b3850",
    focusBorder: "#8f7fe0",
  },
});

export { monaco };
