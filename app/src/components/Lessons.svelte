<script lang="ts">
  import { tick } from "svelte";
  import { commands as c } from "../lib/commands";
  import { ide } from "../lib/ide.svelte";
  import { learn } from "../lib/learn.svelte";
  import { monaco } from "../lib/monaco";
  import { t } from "../lib/strings";

  const lib = $derived(learn.library);
  const lesson = $derived(learn.lesson);
  const step = $derived(lesson?.steps[learn.step] ?? null);
  const given = $derived(learn.answers[learn.step] ?? null);
  /** The exercise of this lesson is the open project. */
  const exerciseOpen = $derived(!!lesson && learn.exercise === lesson.id);
  const checked = $derived(lesson && learn.checked?.lesson === lesson.id ? learn.checked : null);
  const title = (id: string) => lib?.courses.flatMap((c) => c.lessons).find((l) => l.id === id)?.title ?? id;

  let value = $state("");
  let choice = $state<number | null>(null);
  let article = $state<HTMLElement>();

  // A new step: no answer typed yet, and the text at its top.
  $effect(() => {
    void learn.step;
    void lesson;
    value = "";
    choice = null;
    article?.parentElement?.scrollTo(0, 0);
  });

  // Rust in the text in the editor's colours.
  $effect(() => {
    void step?.html;
    void tick().then(() => {
      for (const code of article?.querySelectorAll<HTMLElement>("code.language-rust, code.language-asm") ?? []) {
        if (code.dataset.lang) continue;
        code.dataset.lang = code.classList.contains("language-asm") ? "mos-asm" : "rust";
        void monaco.editor.colorizeElement(code, { theme: "clockcycle" });
      }
    });
  });

  const seen = (n: number) => lesson?.done.seen.includes(n) || n === learn.step;
</script>

<section class="lessons" aria-label={t.lessons}>
  <header>
    {#if lesson}
      <button class="plain" onclick={() => learn.back()}>‹ {t.allCourses}</button>
    {:else}
      <h2>{t.courses}</h2>
    {/if}
    <button class="plain close" title={t.close} aria-label="{t.close} {t.lessons}" onclick={() => learn.toggle()}>×</button>
  </header>

  <div class="scroll body">
    {#if !lesson}
      {#if lib}
        <p class="quiet">{t.coursesIntro}</p>
        {#each lib.proposals as p (p.id)}
          <div class="proposal">
            <span>{t.proposals(1)}: <b>{title(p.lesson)}</b></span>
            {#if p.summary}<span class="quiet">{p.summary}</span>{/if}
            <button onclick={() => learn.startReview(p)}>{t.review}</button>
          </div>
        {/each}
        {#if lib.next}
          <button class="primary continue" onclick={() => learn.continue()}>{t.continueAt(title(lib.next.lesson))}</button>
        {/if}
        {#each lib.courses as course (course.id)}
          {@const state = lib.states.find((s) => s.id === course.id)}
          <div class="course">
            <h3>{course.title}</h3>
            <p class="quiet">{course.about}</p>
            {#if state}
              <div class="bar" role="progressbar" aria-valuemin={0} aria-valuemax={state.lessons} aria-valuenow={state.done} aria-label={t.lessonsDone(state.done, state.lessons)}>
                <span style:width="{state.lessons ? (100 * state.done) / state.lessons : 0}%"></span>
              </div>
            {/if}
            <ol>
              {#each course.lessons as l (l.id)}
                <li>
                  <button class="plain lesson" onclick={() => learn.open(l.id)}>
                    <span>{l.title}</span>
                    <span class="quiet">{l.done ? `✓ ${t.done}` : t.minutes(l.minutes)}</span>
                  </button>
                </li>
              {/each}
            </ol>
          </div>
        {/each}
        <h3>{t.badges}</h3>
        <ul class="badges">
          {#each lib.badges as b (b.name)}
            <li class={{ earned: b.earned }} title={b.why}>{b.earned ? "★" : "☆"} {b.name}</li>
          {/each}
        </ul>
        {#if lib.problems.length}
          <h3>{t.problemsInCourses}</h3>
          <ul class="problems">{#each lib.problems as p (p)}<li>{p}</li>{/each}</ul>
        {/if}
      {:else}
        <p class="quiet">{t.checking}</p>
      {/if}
    {:else if step}
      <p class="quiet crumb">{lesson.courseTitle}</p>
      <h2>{lesson.title}</h2>
      {#if lesson.requires.length}<p class="quiet">{t.requires(lesson.requires.map(title).join(", "))}</p>{/if}
      <nav aria-label={t.stepOf(learn.step + 1, lesson.steps.length)}>
        {#each lesson.steps as s, n (n)}
          <button
            class={["dot", seen(n) && "seen"]}
            aria-current={n === learn.step ? "step" : undefined}
            title={s.title}
            aria-label="{n + 1}. {s.title}"
            onclick={() => learn.go(n)}>{n + 1}</button
          >
        {/each}
      </nav>
      <h3>{step.title}</h3>
      <article bind:this={article}>{@html step.html}</article>

      {#if step.kind === "program"}
        <button class="primary" disabled={learn.busy || !!ide.busy} onclick={() => learn.openProgram()}>{t.openProgram}</button>
      {:else if step.kind === "quiz"}
        <div class="quiz">
          <p><b>{step.question}</b></p>
          {#if step.ask === "line" && step.code}
            <p class="quiet">{t.lineHint}</p>
            <div class="lines" role="group" aria-label={step.question ?? ""}>
              {#each step.code.split("\n") as line, n (n)}
                <button
                  class={["line", given?.given === String(n + 1) && (given.right ? "right" : "wrong")]}
                  disabled={given?.right}
                  onclick={() => learn.answer(String(n + 1))}><span class="quiet">{n + 1}</span> {line}</button
                >
              {/each}
            </div>
          {:else}
            {#if step.code}<pre class="code">{step.code}</pre>{/if}
            {#if step.ask === "choice"}
              <div class="choices" role="radiogroup" aria-label={step.question ?? ""}>
                {#each step.choices as text, n (n)}
                  <label><input type="radio" name="choice" value={n} bind:group={choice} disabled={given?.right} /> {text}</label>
                {/each}
              </div>
              <button disabled={choice === null || given?.right} onclick={() => learn.answer(String(choice))}>{t.answer}</button>
            {:else}
              <form
                class="row"
                onsubmit={(e) => {
                  e.preventDefault();
                  void learn.answer(value);
                }}
              >
                <input bind:value placeholder={t.valueHint} aria-label={step.question ?? t.answer} disabled={given?.right} />
                <button disabled={!value.trim() || given?.right}>{t.answer}</button>
              </form>
            {/if}
          {/if}
          {#if given}
            <p role="status" class={given.right ? "good" : "bad"}>{given.right ? t.right : t.wrong}</p>
            {#if given.right}<p>{given.why}</p>{/if}
          {/if}
        </div>
      {:else if step.kind === "exercise"}
        <div class="exercise">
          {#if exerciseOpen}
            <p class="quiet">{t.exerciseOpen}</p>
            <button class="primary" disabled={!c.checkExercise.enabled?.()} onclick={() => c.checkExercise.run()}>
              {ide.busy === "checking" ? t.checkingExercise : t.checkExercise}
            </button>
          {:else}
            <button class="primary" disabled={learn.busy || !!ide.busy} onclick={() => learn.openExercise()}>{t.openExercise}</button>
          {/if}
          {#if lesson.done.passed && !checked}<p class="good">✓ {t.passed}</p>{/if}
          {#if checked}
            <p role="status" class={checked.passed ? "good" : "bad"}>
              {checked.passed ? t.passedAll : t.failedSome(checked.outcomes.filter((o) => !o.ok).length, checked.outcomes.length)}
            </p>
            <ul class="outcomes">
              {#each checked.outcomes as o, n (n)}<li class={o.ok ? "good" : "bad"}>{o.ok ? "✓" : "✗"} <span>{o.message}</span></li>{/each}
            </ul>
          {/if}
          {#if lesson.hintCount}
            <h4>{t.hints}</h4>
            {#if lesson.hints.length}
              <ol class="hints">{#each lesson.hints as h, n (n)}<li>{h}</li>{/each}</ol>
            {/if}
            {#if lesson.hints.length < lesson.hintCount}
              <p class="quiet">{lesson.hints.length ? t.moreHints(lesson.hintCount - lesson.hints.length) : t.noHintYet}</p>
            {/if}
          {/if}
        </div>
      {/if}

      <footer>
        <button disabled={learn.step === 0} onclick={() => learn.go(learn.step - 1)}>{t.previousStep}</button>
        <span class="quiet">{t.stepOf(learn.step + 1, lesson.steps.length)}</span>
        {#if learn.step + 1 < lesson.steps.length}
          <button class="primary" onclick={() => learn.go(learn.step + 1)}>{t.nextStep}</button>
        {:else if lesson.next}
          <button class="primary" onclick={() => learn.open(lesson.next!)}>{t.nextLesson}</button>
        {:else}
          <button onclick={() => learn.back()}>{t.allCourses}</button>
        {/if}
      </footer>
    {/if}
  </div>
</section>

<style>
  .lessons { height: 100%; display: flex; flex-direction: column; background: var(--raised); min-width: 0; }
  header { display: flex; align-items: center; gap: 6px; padding: 4px 8px; border-bottom: 1px solid var(--line); flex: none; min-height: 32px; }
  header h2 { font-size: 13px; margin: 0; font-weight: 600; }
  header .close { margin-left: auto; padding: 2px 8px; }
  .body { flex: 1; min-height: 0; padding: 10px 14px 20px; display: flex; flex-direction: column; gap: 8px; }
  h2 { font-size: 18px; margin: 0; }
  h3 { font-size: 14px; margin: 8px 0 0; }
  h4 { font-size: 13px; margin: 8px 0 0; }
  p { margin: 0; overflow-wrap: anywhere; }
  .crumb { font-size: 12px; }
  .continue { align-self: flex-start; }
  .proposal { display: grid; gap: 6px; border: 1px solid var(--accent); border-radius: 6px; padding: 8px 10px; justify-items: start; }
  .course { display: grid; gap: 6px; border-top: 1px solid var(--line); padding-top: 8px; }
  .course h3 { margin: 0; }
  .bar { height: 5px; background: var(--field); border-radius: 3px; overflow: hidden; }
  .bar span { display: block; height: 100%; background: var(--good); }
  ol { margin: 0; padding: 0 0 0 20px; }
  .lesson { display: flex; justify-content: space-between; gap: 8px; width: 100%; text-align: left; padding: 3px 4px; }
  .badges { list-style: none; margin: 0; padding: 0; display: flex; flex-wrap: wrap; gap: 6px; }
  .badges li { border: 1px solid var(--line); border-radius: 12px; padding: 2px 10px; color: var(--quiet); font-size: 12px; }
  .badges li.earned { color: var(--warning); border-color: var(--warning); }
  .problems { margin: 0; padding-left: 18px; color: var(--warning); font-size: 12px; }
  nav { display: flex; flex-wrap: wrap; gap: 4px; }
  .dot { width: 26px; height: 26px; padding: 0; border-radius: 50%; font-size: 12px; color: var(--quiet); }
  .dot.seen { border-color: var(--good); }
  .dot[aria-current="step"] { background: var(--accent); border-color: var(--accent); color: #fff; }
  article { line-height: 1.55; overflow-wrap: anywhere; }
  article :global(pre) { background: var(--field); border: 1px solid var(--line); border-radius: 5px; padding: 8px 10px; overflow-x: auto; font: 12px/1.5 var(--mono); }
  article :global(code) { font: 0.92em var(--mono); }
  article :global(table) { border-collapse: collapse; font-size: 12px; }
  article :global(th), article :global(td) { border: 1px solid var(--line); padding: 3px 6px; text-align: left; vertical-align: top; }
  article :global(ul), article :global(ol) { padding-left: 20px; }
  .quiz, .exercise { display: grid; gap: 8px; justify-items: start; border-top: 1px solid var(--line); padding-top: 8px; }
  .choices { display: grid; gap: 4px; }
  .row { display: flex; gap: 6px; }
  .code { margin: 0; background: var(--field); padding: 8px 10px; border-radius: 5px; font: 12px/1.5 var(--mono); white-space: pre-wrap; justify-self: stretch; }
  .lines { display: grid; justify-self: stretch; background: var(--field); border-radius: 5px; padding: 4px 0; }
  .line { text-align: left; border: 0; border-radius: 0; background: none; font: 12px/1.5 var(--mono); white-space: pre; padding: 0 8px; }
  .line:hover:not(:disabled) { background: var(--hover); }
  .line.right { background: #1f5f2c; }
  .line.wrong { background: #6a2424; }
  .outcomes { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; }
  .outcomes li { display: flex; gap: 6px; }
  .outcomes span { color: var(--text); }
  .hints { margin: 0; }
  .good { color: var(--good); }
  .bad { color: var(--bad); }
  footer { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-top: 12px; border-top: 1px solid var(--line); padding-top: 10px; }
</style>
