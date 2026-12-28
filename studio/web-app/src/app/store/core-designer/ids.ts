import { extractIds } from '../common/ids';

export function extractIdsWithTemplate(fullId: string): { tabId: string, templateId: string; id: string; } {
  // first extract tab
  const { tabId, id: remaining } = extractIds(fullId);
  // then extract templateId
  const { tabId: templateId, id } = extractIds(remaining);

  return { tabId, templateId: templateId || null, id };
}

export function extractIdsListWithTemplate(fullIds: string[]): { tabId: string, templateId: string, ids: string[]; } {
  const ids: string[] = [];
  let finalTabId = null;
  let finalTemplateId = null;

  for (const fullId of fullIds) {
    const { tabId, templateId, id } = extractIdsWithTemplate(fullId);

    if (!finalTabId) {
      finalTabId = tabId;
      finalTemplateId = templateId;
    } else if (tabId !== finalTabId) {
      throw new Error(`Project id mismatch! ('${tabId}' !== '${finalTabId}')`);
    } else if (templateId !== finalTemplateId) {
      throw new Error(`Template id mismatch! ('${templateId}' !== '${finalTemplateId}')`);
    }

    ids.push(id);
  }

  return { tabId: finalTabId, templateId: finalTemplateId, ids };
}
