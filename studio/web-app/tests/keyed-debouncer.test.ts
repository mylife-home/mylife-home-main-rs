import assert from 'node:assert/strict';
import { beforeEach, mock, test } from 'node:test';
import { KeyedDebouncer } from '../src/app/store/common/keyed-debouncer.ts';

const DELAY = 3000;

type Payload = Record<string, number>;

let debouncer: KeyedDebouncer;
let sent: Payload[];

beforeEach(() => {
  mock.timers.reset();
  mock.timers.enable({ apis: ['setTimeout'] });
  debouncer = new KeyedDebouncer(DELAY);
  sent = [];
});

function push(group: string, key: string, payload: Payload, send = async (value: Payload): Promise<unknown> => { sent.push(value); return value; }) {
  return debouncer.push(group, { key, payload, merge: (previous, next) => ({ ...previous, ...next }), send });
}

test('sends after the delay', () => {
  push('tab', 'key', { a: 1 });
  mock.timers.tick(DELAY - 1);
  assert.deepEqual(sent, []);
  mock.timers.tick(1);
  assert.deepEqual(sent, [{ a: 1 }]);
});

test('merges calls with the same key, and restarts the delay', () => {
  push('tab', 'key', { a: 1, b: 1 });
  mock.timers.tick(DELAY - 1);
  push('tab', 'key', { b: 2 });
  mock.timers.tick(DELAY - 1);
  assert.deepEqual(sent, []);
  mock.timers.tick(1);
  assert.deepEqual(sent, [{ a: 1, b: 2 }]);
});

test('sends the pending call as soon as the key changes', () => {
  push('tab', 'key1', { a: 1 });
  push('tab', 'key2', { b: 1 });
  assert.deepEqual(sent, [{ a: 1 }]);
  mock.timers.tick(DELAY);
  assert.deepEqual(sent, [{ a: 1 }, { b: 1 }]);
});

test('keeps groups independent', () => {
  push('tab1', 'key', { a: 1 });
  push('tab2', 'key', { b: 1 });
  assert.deepEqual(sent, []);
  debouncer.flush('tab2');
  assert.deepEqual(sent, [{ b: 1 }]);
  mock.timers.tick(DELAY);
  assert.deepEqual(sent, [{ b: 1 }, { a: 1 }]);
});

test('flush sends synchronously, and only once', () => {
  push('tab', 'key', { a: 1 });
  debouncer.flush('tab');
  assert.deepEqual(sent, [{ a: 1 }]);
  debouncer.flush('tab');
  mock.timers.tick(DELAY);
  assert.deepEqual(sent, [{ a: 1 }]);
});

test('gives the result to every merged caller', async () => {
  const first = push('tab', 'key', { a: 1 });
  const second = push('tab', 'key', { b: 1 });
  debouncer.flush('tab');
  assert.deepEqual(await Promise.all([first, second]), [{ a: 1, b: 1 }, { a: 1, b: 1 }]);
});

test('gives the error to every merged caller', async () => {
  const fail = async () => { throw new Error('failed'); };
  const first = push('tab', 'key', { a: 1 }, fail);
  const second = push('tab', 'key', { b: 1 }, fail);
  debouncer.flush('tab');
  await assert.rejects(first, /failed/);
  await assert.rejects(second, /failed/);
});

test('rejects when send throws synchronously', async () => {
  const promise = push('tab', 'key', { a: 1 }, () => { throw new Error('failed'); });
  debouncer.flush('tab');
  await assert.rejects(promise, /failed/);
});
