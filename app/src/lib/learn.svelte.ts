// The Lessons window: courses, the lesson that is open, its step, answers to quizzes, the last check, and
// the changes to lessons that Claude proposes.
import { api, type Checked, type Lesson, type Library, type Proposal } from "./api";
import { dialogs } from "./dialog.svelte";
import { ide } from "./ide.svelte";
import { t } from "./strings";

export interface Given {
  given: string;
  right: boolean;
  why: string;
}

export interface Review {
  proposal: Proposal;
  files: { path: string; now: string; proposed: string }[];
  /** The file shown. */
  index: number;
}

class Learn {
  library = $state.raw<Library | null>(null);
  lesson = $state.raw<Lesson | null>(null);
  step = $state(0);
  /** Answers to this lesson's quizzes, by step. */
  answers = $state<Record<number, Given>>({});
  /** The last check of this lesson's exercise. */
  checked = $state.raw<Checked | null>(null);
  /** The lesson whose exercise is the open project. */
  exercise = $state<string | null>(null);
  review = $state.raw<Review | null>(null);
  /** A project is being made. */
  busy = $state(false);

  /** Help > Courses: the window, at the list of courses. */
  async showCourses(): Promise<void> {
    // The lessons are beside the start page and the workbench, not beside Setup or a new project.
    ide.page = "main";
    ide.changeView({ lessons: true });
    this.lesson = null;
    await this.refresh();
  }

  /** View > Lessons: the window as it was. */
  async toggle(): Promise<void> {
    if (!ide.view.lessons) ide.page = "main";
    ide.changeView({ lessons: !ide.view.lessons });
    if (ide.view.lessons && !this.library) await this.refresh();
  }

  async refresh(): Promise<void> {
    try {
      this.library = await api.learn.library();
    } catch (e) {
      await dialogs.tell(t.courses, e);
    }
  }

  async open(id: string, step = 0): Promise<void> {
    try {
      const l = await api.learn.lesson(id);
      if (this.lesson?.id !== id) {
        this.answers = {};
        this.checked = null;
      }
      this.lesson = l;
      ide.changeView({ lessons: true });
      await this.go(Math.min(step, l.steps.length - 1));
    } catch (e) {
      await dialogs.tell(t.lessons, e);
    }
  }

  async go(step: number): Promise<void> {
    if (!this.lesson) return;
    this.step = step;
    await api.learn.see(this.lesson.id, step).catch(() => {});
  }

  /** Back to the list: what was done shows there. */
  async back(): Promise<void> {
    this.lesson = null;
    await this.refresh();
  }

  async continue(): Promise<void> {
    const next = this.library?.next;
    if (next) await this.open(next.lesson, next.step);
  }

  async answer(given: string): Promise<void> {
    const l = this.lesson;
    if (!l || !given.trim()) return;
    const step = this.step;
    const a = await api.learn.answer(l.id, step, given);
    this.answers = { ...this.answers, [step]: { given, ...a } };
  }

  /** The exercise as a project: made the first time, opened again later. */
  async openExercise(): Promise<void> {
    if (!this.lesson || this.busy) return;
    this.busy = true;
    try {
      const dir = await api.learn.exercise(this.lesson.id);
      await ide.openProject(dir);
    } catch (e) {
      await dialogs.tell(t.openExercise, e);
    } finally {
      this.busy = false;
    }
  }

  /** A lesson's program as a project of its own; it runs at once. */
  async openProgram(): Promise<void> {
    if (!this.lesson || this.busy) return;
    this.busy = true;
    try {
      const dir = await api.learn.program(this.lesson.id, this.step);
      await ide.openProject(dir);
      if (ide.project) await ide.build("run");
    } catch (e) {
      await dialogs.tell(t.openProgram, e);
    } finally {
      this.busy = false;
    }
  }

  /** A project was opened: is it a lesson's exercise? */
  async projectOpened(): Promise<void> {
    this.exercise = await api.learn.projectLesson().catch(() => null);
    if (this.exercise && ide.view.lessons && this.lesson?.id !== this.exercise) await this.open(this.exercise, this.exerciseStep());
  }

  projectClosed(): void {
    this.exercise = null;
  }

  /** The step with the exercise of the lesson that is open. */
  exerciseStep(): number {
    return Math.max(0, this.lesson?.steps.findIndex((s) => s.kind === "exercise") ?? 0);
  }

  /** After Build > Check Exercise: the result in the lesson, at its exercise. */
  async showCheck(c: Checked): Promise<void> {
    if (this.lesson?.id !== c.lesson) await this.open(c.lesson);
    else this.lesson = await api.learn.lesson(c.lesson);
    this.checked = c;
    ide.changeView({ lessons: true });
    await this.go(this.exerciseStep());
    if (c.badges.length) await dialogs.tell(t.badges, t.badgeEarned(c.badges.join(", ")));
  }

  async startReview(p: Proposal): Promise<void> {
    try {
      this.review = { proposal: p, files: await api.learn.proposal(p.id), index: 0 };
    } catch (e) {
      await dialogs.tell(t.review, e);
    }
  }

  async decide(accept: boolean): Promise<void> {
    const r = this.review;
    if (!r) return;
    try {
      await api.learn.decide(r.proposal.id, accept);
    } catch (e) {
      await dialogs.tell(accept ? t.accept : t.reject, e);
    }
    this.review = null;
    await this.refresh();
    if (this.lesson?.id === r.proposal.lesson) await this.open(r.proposal.lesson, this.step);
  }
}

export const learn = new Learn();
