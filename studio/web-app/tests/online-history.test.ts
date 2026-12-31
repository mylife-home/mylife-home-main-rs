import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addRecords, EMPTY_HISTORY, isUnchanged } from '../src/app/store/online-history/history.ts';

type Records = Parameters<typeof addRecords>[1];

const MAX_ITEMS = 100;
const START = 1_000_000;

const target = { instanceName: 'inst', componentId: 'clim' };
const arrival = (time: number) => ({ type: 'component-set' as const, timestamp: START + time, ...target, states: { mode: null, temp: null } });
const departure = (time: number) => ({ type: 'component-clear' as const, timestamp: START + time, ...target });
const change = (time: number, stateName: string, stateValue: any) => ({ type: 'state-set' as const, timestamp: START + time, ...target, stateName, stateValue });

const add = (...records: Records) => addRecords(EMPTY_HISTORY, records, MAX_ITEMS);

test('the first values are put on the arrival', () => {
  const { items } = add(arrival(0), change(100, 'temp', 20), change(200, 'mode', 'heat'));

  assert.equal(items.length, 1);
  assert.deepEqual(items[0].type === 'component-set' && items[0].values, [{ name: 'mode', value: 'heat' }, { name: 'temp', value: 20 }]);
});

test('the first values are also put on an arrival added before', () => {
  const before = add(arrival(0));
  const { items } = addRecords(before, [change(100, 'temp', 20)], MAX_ITEMS);

  assert.deepEqual(items.map(item => item.type === 'component-set' && item.values), [[{ name: 'temp', value: 20 }]]);
  assert.deepEqual(before.items.map(item => item.type === 'component-set' && item.values), [[]]);
});

test('a late first value has its own item, without a previous value', () => {
  const { items } = add(arrival(0), change(6000, 'temp', 20));

  assert.equal(items.length, 2);
  assert.equal(items[1].type === 'state-set' && items[1].previous, null);
});

test('a change is linked to the previous value', () => {
  const { items } = add(arrival(0), change(100, 'temp', 20), change(300, 'temp', 21));

  assert.deepEqual(items[1].type === 'state-set' && items[1].previous, { value: 20, changedAt: START + 100, receivedAt: START + 100 });
});

test('the same value received again does not change the time of the last change', () => {
  const { items } = add(change(0, 'temp', 20), change(1000, 'temp', 20), change(3000, 'temp', 21));
  const states = items.filter(item => item.type === 'state-set');

  assert.deepEqual(states.map(isUnchanged), [false, true, false]);
  assert.deepEqual(states[2].previous, { value: 20, changedAt: START, receivedAt: START + 1000 });
});

test('the values before a departure are forgotten', () => {
  const { items } = add(change(0, 'temp', 20), departure(1000), arrival(2000), change(9000, 'temp', 21));

  assert.equal(items[3].type === 'state-set' && items[3].previous, null);
});

test('the previous value is kept when its item is removed', () => {
  const full = addRecords(EMPTY_HISTORY, [change(0, 'temp', 20), change(1, 'mode', 'heat'), change(2, 'mode', 'off')], 2);
  const { items } = addRecords(full, [change(1000, 'temp', 21)], 2);

  assert.equal(full.items.length, 2);
  assert.equal(items.length, 2);
  assert.equal(items[1].type === 'state-set' && items[1].previous?.value, 20);
});
