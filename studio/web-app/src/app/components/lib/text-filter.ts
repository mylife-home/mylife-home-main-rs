import { isMatch } from 'matcher';

/** Finds the filter anywhere in the value, or matches the whole value if the filter contains '*' */
export function matchTextFilter(value: string, filter: string) {
  return isMatch(value, filter.includes('*') ? filter : `*${filter}*`);
}
