const collator = new Intl.Collator('fr', { numeric: true }); // 2026.9 is before 2026.11

export function compareText(a: string, b: string) {
  return collator.compare(a, b);
}
