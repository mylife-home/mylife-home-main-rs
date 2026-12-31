import assert from 'node:assert/strict';
import { beforeEach, mock, test } from 'node:test';
import { Batcher } from '../src/app/store/common/batcher.ts';

const DELAY = 100;

let batches: number[][];
let batcher: Batcher<number>;

beforeEach(() => {
  mock.timers.reset();
  mock.timers.enable({ apis: ['setTimeout'] });
  batches = [];
  batcher = new Batcher(DELAY, items => batches.push(items));
});

test('emits the items together', () => {
  batcher.add(1);
  batcher.add(2);
  assert.deepEqual(batches, []);
  mock.timers.tick(DELAY);
  assert.deepEqual(batches, [[1, 2]]);
});

test('is not held back by a steady flow of items', () => {
  for (let item = 0; item < 4; item++) {
    batcher.add(item);
    mock.timers.tick(DELAY / 2);
  }

  assert.deepEqual(batches, [[0, 1], [2, 3]]);
});

test('emits nothing when there is no item', () => {
  batcher.add(1);
  mock.timers.tick(DELAY * 3);
  assert.deepEqual(batches, [[1]]);
});

test('does not emit the items dropped, and restarts the delay', () => {
  batcher.add(1);
  mock.timers.tick(DELAY / 2);
  batcher.clear();
  batcher.add(2);
  mock.timers.tick(DELAY / 2);
  assert.deepEqual(batches, []);
  mock.timers.tick(DELAY / 2);
  assert.deepEqual(batches, [[2]]);
});
