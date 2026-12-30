import { extractIds } from '../common/ids';
import { UiControl, UiViewType } from './types';

export type ControlProperties = Partial<Omit<UiControl, 'id' | 'controlId'>>;

export function extractNullableId(fullId: string, expectedTabId: string): string;
export function extractNullableId(fullId: string | null, expectedTabId: string): string | null;
export function extractNullableId(fullId: string | null, expectedTabId: string) {
  if (!fullId) {
    return fullId;
  }

  const { tabId, id } = extractIds(fullId);
  if (tabId !== expectedTabId) {
    throw new Error(`Project id mismatch! ('${tabId}' !== '${expectedTabId}')`);
  }

  return id;
}

export function extractControlIds(fullId: string): { tabId: string; viewType: UiViewType; viewId: string; id: string; } {
  // first extract tab
  const { tabId, id: remaining1 } = extractIds(fullId);
  // then extract viewId
  const { tabId: viewId, id: remaining2 } = extractIds(remaining1);
  // then extract viewType
  const { tabId: viewType, id } = extractIds(remaining2);

  return { tabId, viewType: viewType as UiViewType, viewId, id };
}

export function adaptControlLinks(input: ControlProperties, tabId: string): ControlProperties {
  const control = { ... input };

  for (const aid of ['primaryAction', 'secondaryAction'] as ('primaryAction' | 'secondaryAction')[]) {
    if (!control[aid]) {
      continue;
    }

    if (control[aid].window) {
      control[aid] = { 
        ... control[aid],
        window: {
          ... control[aid].window,
          id: extractNullableId(control[aid].window.id, tabId)
        },
      };
    }
    
    if (control[aid].component) {
      control[aid] = { 
        ... control[aid],
        component: {
          ... control[aid].component,
          id: extractNullableId(control[aid].component.id, tabId)
        },
      };
    }
  }

  if (control.display) {
    control.display = {
      ...control.display,
      componentId: extractNullableId(control.display.componentId, tabId),
      defaultResource: extractNullableId(control.display.defaultResource, tabId),
      map: control.display.map.map(({ resource, ...item }) => ({ ...item, resource: extractNullableId(resource, tabId) }))
    };
  }

  if (control.text) {
    control.text = {
      ...control.text,
      context: control.text.context.map(({ componentId, ...item }) => ({ ...item, componentId: extractNullableId(componentId, tabId) }))
    };
  }

  return control;
}

export function extractTemplateInstanceIds(fullId: string) {
  return extractControlIds(fullId);
}
