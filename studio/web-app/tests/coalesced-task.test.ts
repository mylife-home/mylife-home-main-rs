import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createCoalescedTask } from '../src/app/store/common/coalesced-task.ts';

function createControlledTask() {
  const runs: { resolve: () => void; reject: (error: Error) => void; }[] = [];
  const task = createCoalescedTask(() => new Promise<void>((resolve, reject) => runs.push({ resolve, reject })));
  return { runs, task };
}

test('starts immediately', () => {
  const { runs, task } = createControlledTask();
  task();
  assert.equal(runs.length, 1);
});

test('runs once more after requests made during a run', async () => {
  const { runs, task } = createControlledTask();
  const done = task();
  task();
  task();
  assert.equal(runs.length, 1);

  runs[0].resolve();
  await new Promise(setImmediate);
  assert.equal(runs.length, 2);

  runs[1].resolve();
  await done;
  assert.equal(runs.length, 2);
});

test('can run again after a failure', async () => {
  const { runs, task } = createControlledTask();
  const failed = task();
  runs[0].reject(new Error('failed'));
  await assert.rejects(failed, /failed/);

  task();
  assert.equal(runs.length, 2);
});
