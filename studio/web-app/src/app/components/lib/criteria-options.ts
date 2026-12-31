import { compareText } from './compare-text';

/** Values to choose from, without the empty ones */
export function listOptions(values: string[]) {
  return Array.from(new Set(values.filter(value => value))).sort(compareText);
}

/** The chosen value, null if it is not in the options anymore */
export function findOption(options: string[], value: string | null) {
  return value !== null && options.includes(value) ? value : null;
}
