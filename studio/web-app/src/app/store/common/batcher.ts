/**
 * Group items, and emit them together once the delay since the first one has elapsed.
 */
export class Batcher<T> {
  private items: T[] = [];
  private timer: ReturnType<typeof setTimeout> | undefined;
  private readonly delay: number;
  private readonly emit: (items: T[]) => void;

  constructor(delay: number, emit: (items: T[]) => void) {
    this.delay = delay;
    this.emit = emit;
  }

  add(item: T) {
    this.items.push(item);

    if (this.items.length === 1) {
      this.timer = setTimeout(() => this.flush(), this.delay);
    }
  }

  /** Drop the items which are not emitted yet. */
  clear() {
    clearTimeout(this.timer);
    this.items = [];
  }

  private flush() {
    const { items } = this;
    this.items = [];
    this.emit(items);
  }
}
