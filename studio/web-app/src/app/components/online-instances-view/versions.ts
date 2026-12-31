import type { NamedInstanceInfo } from '../../store/online-instances-view/types';

const BUILD = 'build'; // build time of the ESPHome instances: 2026-12-31 14:10:12 +0100
const MAIN_VERSIONS = ['esphome', 'mylife', BUILD, 'core', 'ui', 'studio', 'common']; // shown first

/** Instances on the same version, or built on the same day */
export interface VersionGroup {
  key: string;
  count: number;
  upToDate: boolean | null; // null if it has no meaning
}

const collator = new Intl.Collator('fr', { numeric: true }); // 2026.9 is before 2026.11

export function compareText(a: string, b: string) {
  return collator.compare(a, b);
}

export function sortVersionNames(names: Iterable<string>) {
  const rank = (name: string) => {
    const index = MAIN_VERSIONS.indexOf(name);
    return index === -1 ? MAIN_VERSIONS.length : index;
  };

  return Array.from(new Set(names)).sort((a, b) => rank(a) - rank(b) || compareText(a, b));
}

export function formatVersion(name: string, value: string) {
  const [, year, month, day, time] = name === BUILD && value.match(/^(\d{4})-(\d{2})-(\d{2}) (\d{2}:\d{2})/) || [];
  return year ? `${day}/${month}/${year} ${time}` : value;
}

export function getVersionGroupKey(name: string, value: string) {
  return name === BUILD ? formatVersion(name, value).split(' ')[0] : value;
}

/** Highest version found, null if it has no meaning */
export function findNewestVersion(instances: NamedInstanceInfo[], name: string) {
  if (name === BUILD) {
    return null;
  }

  return instances
    .map(instance => instance.versions[name])
    .filter(version => version)
    .reduce<string | null>((newest, version) => newest === null || compareText(version, newest) > 0 ? version : newest, null);
}

/** From the newest to the oldest. All the instances must have the version */
export function groupByVersion(instances: NamedInstanceInfo[], name: string, newest: string | null): VersionGroup[] {
  const groups = new Map<string, VersionGroup>();
  const versions = instances.map(instance => instance.versions[name]).sort((a, b) => compareText(b, a));

  for (const version of versions) {
    const key = getVersionGroupKey(name, version);
    const group = groups.get(key);
    if (group) {
      ++group.count;
    } else {
      groups.set(key, { key, count: 1, upToDate: newest === null ? null : version === newest });
    }
  }

  return Array.from(groups.values());
}
