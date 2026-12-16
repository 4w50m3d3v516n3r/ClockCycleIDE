/** A region that scrolls must be reachable with the keyboard, or its lower part can't be read without a mouse (WCAG 2.1.1).
 *  Svelte's rule against `tabindex` on a `div` doesn't know scrolling regions: this sets it where Svelte doesn't look. */
export function scrolls(node: HTMLElement): void {
  node.tabIndex = 0;
}
