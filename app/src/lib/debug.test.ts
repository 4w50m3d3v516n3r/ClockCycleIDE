// @vitest-environment node
import { expect, test, vi } from "vitest";

vi.stubGlobal("localStorage", { getItem: () => null, setItem: () => undefined });
const ended = vi.hoisted(() => ({ done: () => {} }));
vi.mock("./api", () => ({
  api: {
    debug: {
      load: async () => null,
      end: () => new Promise<void>((done) => (ended.done = done)),
    },
  },
}));
const { debug } = await import("./debug.svelte");

test("a build that begins while VICE closes keeps its status", async () => {
  let [status, changes] = ["Stopped", 0];
  const say = (text: string) => ((status = text), changes++);
  await debug.open({
    show: async () => true,
    showCode: () => {},
    codeInFront: () => false,
    status: say,
    statusChanges: () => changes,
    inProject: () => null,
    onLinux: (p) => p,
  });
  const ending = debug.end(true);
  expect(debug.on).toBe(false);
  say("Building");
  ended.done();
  await ending;
  expect(status).toBe("Building");

  // Also when the build says the same as the debugger before: it was stopped.
  say("Stopped");
  const stopped = debug.end(true);
  say("Building");
  say("Stopped");
  ended.done();
  await stopped;
  expect(status).toBe("Stopped");

  // Without a build in between, the debugger's last word comes.
  const again = debug.end(false, "The program has ended.");
  ended.done();
  await again;
  expect(status).toBe("The program has ended.");
});
