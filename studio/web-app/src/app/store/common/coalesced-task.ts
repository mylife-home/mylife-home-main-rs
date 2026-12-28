/**
 * Make a task that never overlaps with itself.
 *
 * Requests made while it is running result in a single further run, so that the
 * last run always starts after the last request.
 */
export function createCoalescedTask(run: () => Promise<void>) {
  let running = false;
  let requested = false;

  return async () => {
    requested = true;

    if (running) {
      return;
    }

    running = true;
    try {
      while (requested) {
        requested = false;
        await run();
      }
    } finally {
      running = false;
    }
  };
}
