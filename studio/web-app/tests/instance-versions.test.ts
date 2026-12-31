import assert from 'node:assert/strict';
import { test } from 'node:test';
import { findNewestVersion, formatVersion, groupByVersion, sortVersionNames } from '../src/app/components/online-instances-view/versions.ts';

const instances = [
  { versions: { esphome: '2026.9.2', build: '2026-10-02 20:14:12 +0100' } },
  { versions: { esphome: '2026.11.1', build: '2026-12-31 14:10:12 +0100' } },
  { versions: { esphome: '2026.11.1', build: '2026-12-31 09:05:00 +0100' } },
  { versions: { core: '1.2.0' } },
] as any[];

const espHome = instances.slice(0, 3);

test('compares the versions as numbers', () => {
  assert.equal(findNewestVersion(instances, 'esphome'), '2026.11.1');
});

test('groups the instances from the newest version', () => {
  assert.deepEqual(groupByVersion(espHome, 'esphome', '2026.11.1'), [
    { key: '2026.11.1', count: 2, upToDate: true },
    { key: '2026.9.2', count: 1, upToDate: false },
  ]);
});

test('groups the builds by day, none is up to date', () => {
  const newest = findNewestVersion(espHome, 'build');
  assert.equal(newest, null);
  assert.deepEqual(groupByVersion(espHome, 'build', newest), [
    { key: '31/12/2026', count: 2, upToDate: null },
    { key: '02/10/2026', count: 1, upToDate: null },
  ]);
});

test('formats only the known build times', () => {
  assert.equal(formatVersion('build', '2026-12-31 14:10:12 +0100'), '31/12/2026 14:10');
  assert.equal(formatVersion('build', 'unknown'), 'unknown');
  assert.equal(formatVersion('os', '2026-12-31 14:10'), '2026-12-31 14:10');
});

test('puts the main versions first', () => {
  assert.deepEqual(sortVersionNames(['rust', 'common', 'kernel', 'core', 'core']), ['core', 'common', 'kernel', 'rust']);
});
