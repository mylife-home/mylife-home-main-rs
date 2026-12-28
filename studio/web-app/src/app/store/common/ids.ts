/**
 * Split a store id, which is made of the tab id followed by the id in the project.
 */
export function extractIds(fullId: string): { tabId: string; id: string; } {
  const sepPos = fullId.indexOf(':');
  if (sepPos < 0) {
    throw new Error(`Bad id: '${fullId}'`);
  }

  return {
    tabId: fullId.substring(0, sepPos),
    id: fullId.substring(sepPos + 1),
  };
}
