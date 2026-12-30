export interface DebouncedCall<TPayload, TResult> {
  /** Calls of a group are merged as long as they share the same key. */
  key: string;
  payload: TPayload;
  merge: (previous: TPayload, next: TPayload) => TPayload;
  send: (payload: TPayload) => Promise<TResult>;
}

interface PendingCall {
  call: DebouncedCall<any, any>;
  timer: ReturnType<typeof setTimeout>;
  promise: Promise<any>;
  settle: (result: Promise<any>) => void;
}

/**
 * Delay calls and merge the successive ones.
 *
 * Each group has at most one pending call. A call with another key sends the
 * pending one first, so the calls of a group are sent in the order they were made.
 */
export class KeyedDebouncer {
  private readonly pendingCalls = new Map<string, PendingCall>();
  private readonly delay: number;

  constructor(delay: number) {
    this.delay = delay;
  }

  /**
   * All the callers merged into the same call share its result, or its error.
   */
  push<TPayload, TResult>(group: string, call: DebouncedCall<TPayload, TResult>): Promise<TResult> {
    const pending = this.pendingCalls.get(group);

    if (pending && pending.call.key === call.key) {
      pending.call = { ...call, payload: call.merge(pending.call.payload, call.payload) };
      clearTimeout(pending.timer);
      pending.timer = this.startTimer(group);
      return pending.promise;
    }

    this.flush(group);

    let settle!: PendingCall['settle']; // set synchronously by the promise
    const promise = new Promise<TResult>(resolve => { settle = resolve; });
    this.pendingCalls.set(group, { call, timer: this.startTimer(group), promise, settle });
    return promise;
  }

  /**
   * Send the pending call of the group now, if there is one.
   */
  flush(group: string) {
    const pending = this.pendingCalls.get(group);
    if (!pending) {
      return;
    }

    this.pendingCalls.delete(group);
    clearTimeout(pending.timer);

    const { send, payload } = pending.call;
    // async, so that a synchronous failure of send also rejects the callers
    pending.settle((async () => send(payload))());
  }

  private startTimer(group: string) {
    return setTimeout(() => this.flush(group), this.delay);
  }
}
