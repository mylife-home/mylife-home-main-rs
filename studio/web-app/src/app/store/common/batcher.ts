/**
 * Group items, and emit them together once the delay since the first one has elapsed.
 */
export class Batcher<T> {
  private items: T[] = [];
  private readonly delay: number;
  private readonly emit: (items: T[]) => void;

  constructor(delay: number, emit: (items: T[]) => void) {
    this.delay = delay;
    this.emit = emit;
  }

  add(item: T) {
    this.items.push(item);

    if (this.items.length === 1) {
      setTimeout(() => this.flush(), this.delay);
    }
  }

  private flush() {
    const { items } = this;
    this.items = [];
    this.emit(items);
  }
}
