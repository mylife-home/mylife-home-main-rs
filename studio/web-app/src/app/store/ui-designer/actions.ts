import type {
  UiProjectCall,
  ValidateUiProjectCallResult,
  RefreshComponentsUiProjectCallResult,
  DeployUiProjectCallResult,
} from '../../api/project-manager';
import { extractIds } from '../common/ids';
import { createProjectCallFactory } from '../common/project-call';
import { extractNullableId, extractControlIds, adaptControlLinks, extractTemplateInstanceIds } from './ids';
import { getOpenedProject } from './selectors';
import { windowPropertiesSet, templatePropertiesSet, controlPropertiesSet, templateInstanceMoved } from './slice';
import { UiResource, UiStyle, UiViewType, MemberType, DefaultWindow, UiTemplateInstanceBinding } from './types';

const createProjectCall = createProjectCallFactory(getOpenedProject);

export const validateProject = createProjectCall('ui-designer/validateProject', {
  mapper({ tabId }: { tabId: string; }) {
    const callData: UiProjectCall = { operation: 'validate' };
    return { tabId, callData };
  },
  resultMapper(serviceResult: ValidateUiProjectCallResult) {
    return serviceResult.errors;
  }
});

export const refreshComponentsFromOnline = createProjectCall('ui-designer/refreshComponentsFromOnline', {
  mapper({ tabId }: { tabId: string; }) {
    const callData: UiProjectCall = { operation: 'refresh-components-from-online' };
    return { tabId, callData };
  },
  resultMapper(serviceResult: RefreshComponentsUiProjectCallResult) {
    return { breakingOperations: serviceResult.breakingOperations, serverData: serviceResult.serverData };
  }
});

export const refreshComponentsFromProject = createProjectCall('ui-designer/refreshComponentsFromProject', {
  mapper({ tabId, projectId }: { tabId: string; projectId: string; }) {
    const callData: UiProjectCall = { operation: 'refresh-components-from-project', projectId };
    return { tabId, callData };
  },
  resultMapper(serviceResult: RefreshComponentsUiProjectCallResult) {
    return { breakingOperations: serviceResult.breakingOperations, serverData: serviceResult.serverData };
  }
});

export const applyRefreshComponents = createProjectCall('ui-designer/applyRefreshComponents', {
  mapper({ tabId, serverData }: { tabId: string; serverData: unknown; }) {
    const callData: UiProjectCall = { operation: 'apply-refresh-components', serverData };
    return { tabId, callData };
  }
});

export const deployProject = createProjectCall('ui-designer/deployProject', {
  mapper({ tabId }: { tabId: string; }) {
    const callData: UiProjectCall = { operation: 'deploy' };
    return { tabId, callData };
  },
  resultMapper(serviceResult: DeployUiProjectCallResult) {
    return { validationErrors: serviceResult.validationErrors, deployError: serviceResult.deployError };
  }
});

export const setDefaultWindow = createProjectCall('ui-designer/setDefaultWindow', {
  mapper({ tabId, defaultWindow }: { tabId: string; defaultWindow: DefaultWindow; }) {
    const desktop = extractNullableId(defaultWindow.desktop, tabId);
    const mobile = extractNullableId(defaultWindow.mobile, tabId);
    const callData: UiProjectCall = { operation: 'set-default-window', defaultWindow: { desktop, mobile } };
    return { tabId, callData };
  },
});

export const setResource = createProjectCall('ui-designer/setResource', {
  mapper({ tabId, resource }: { tabId: string; resource: Omit<UiResource, 'id'>; }) {
    const { resourceId, mime, data } = resource;
    const callData: UiProjectCall = { operation: 'set-resource', id: resourceId, resource: { mime, data } };
    return { tabId, callData };
  },
});

export const clearResource = createProjectCall('ui-designer/clearResource', {
  mapper({ resourceId }: { resourceId: string; }) {
    const { tabId, id } = extractIds(resourceId);
    const callData: UiProjectCall = { operation: 'clear-resource', id };
    return { tabId, callData };
  },
});

export const renameResource = createProjectCall('ui-designer/renameResource', {
  mapper({ resourceId, newId }: { resourceId: string; newId: string; }) {
    const { tabId, id } = extractIds(resourceId);
    const callData: UiProjectCall = { operation: 'rename-resource', id, newId };
    return { tabId, callData };
  },
});

export const setStyle = createProjectCall('ui-designer/setStyle', {
  mapper({ tabId, style }: { tabId: string; style: Omit<UiStyle, 'id'>; }) {
    const { styleId, properties } = style;
    const callData: UiProjectCall = { operation: 'set-style', id: styleId, style: { properties } };
    return { tabId, callData };
  },
});

export const clearStyle = createProjectCall('ui-designer/clearStyle', {
  mapper({ styleId }: { styleId: string; }) {
    const { tabId, id } = extractIds(styleId);
    const callData: UiProjectCall = { operation: 'clear-style', id };
    return { tabId, callData };
  },
});

export const renameStyle = createProjectCall('ui-designer/renameStyle', {
  mapper({ styleId, newId }: { styleId: string; newId: string; }) {
    const { tabId, id } = extractIds(styleId);
    const callData: UiProjectCall = { operation: 'rename-style', id, newId };
    return { tabId, callData };
  },
});

export const newWindow = createProjectCall('ui-designer/newWindow', {
  mapper({ tabId, newId }: { tabId: string; newId: string; }) {
    const callData: UiProjectCall = { operation: 'new-window', id: newId };
    return { tabId, callData };
  },
});

export const clearWindow = createProjectCall('ui-designer/clearWindow', {
  mapper({ windowId }: { windowId: string; }) {
    const { tabId, id } = extractIds(windowId);
    const callData: UiProjectCall = { operation: 'clear-window', id };
    return { tabId, callData };
  },
});

export const renameWindow = createProjectCall('ui-designer/renameWindow', {
  mapper({ windowId, newId }: { windowId: string; newId: string; }) {
    const { tabId, id } = extractIds(windowId);
    const callData: UiProjectCall = { operation: 'rename-window', id, newId };
    return { tabId, callData };
  },
});

export const cloneWindow = createProjectCall('ui-designer/cloneWindow', {
  mapper({ windowId, newId }: { windowId: string; newId: string }) {
    const { tabId, id } = extractIds(windowId);
    const callData: UiProjectCall = { operation: 'clone-window', id, newId };
    return { tabId, callData };
  },
});

export const setWindowProperties = createProjectCall(windowPropertiesSet, {
  mapper({ windowId, properties }) {
    const { tabId, id } = extractIds(windowId);

    const fixedProps = { ... properties };
    if (fixedProps.backgroundResource) {
      fixedProps.backgroundResource = extractNullableId(fixedProps.backgroundResource, tabId);
    }

    if (fixedProps.style) {
      fixedProps.style = fixedProps.style.map(id => extractNullableId(id, tabId));
    }

    const callData: UiProjectCall = { operation: 'set-window-properties', id, properties: fixedProps };
    return { tabId, callData };
  },
  debounce: {
    keyBuilder({ windowId }) {
      return windowId;
    },
    valueMerger(prevValue, newValue) {
      const properties = { ...prevValue.properties, ...newValue.properties };
      return { ...newValue, properties };
    }
  },
});

export const newTemplate = createProjectCall('ui-designer/newTemplate', {
  mapper({ tabId, newId }: { tabId: string; newId: string; }) {
    const callData: UiProjectCall = { operation: 'new-template', id: newId };
    return { tabId, callData };
  },
});

export const clearTemplate = createProjectCall('ui-designer/clearTemplate', {
  mapper({ templateId }: { templateId: string; }) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'clear-template', id };
    return { tabId, callData };
  },
});

export const renameTemplate = createProjectCall('ui-designer/renameTemplate', {
  mapper({ templateId, newId }: { templateId: string; newId: string; }) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'rename-template', id, newId };
    return { tabId, callData };
  },
});

export const cloneTemplate = createProjectCall('ui-designer/cloneTemplate', {
  mapper({ templateId, newId }: { templateId: string; newId: string }) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'clone-template', id, newId };
    return { tabId, callData };
  },
});

export const setTemplateProperties = createProjectCall(templatePropertiesSet, {
  mapper({ templateId, properties }) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'set-template-properties', id, properties };
    return { tabId, callData };
  },
  debounce: {
    keyBuilder({ templateId }) {
      return templateId;
    },
    valueMerger(prevValue, newValue) {
      const properties = { ...prevValue.properties, ...newValue.properties };
      return { ...newValue, properties };
    }
  },
});

export const setTemplateExport = createProjectCall('ui-designer/setTemplateExport', {
  mapper({ templateId, exportId, memberType, valueType }: { templateId: string; exportId: string; memberType: MemberType; valueType: string; }) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'set-template-export', id, exportId, memberType, valueType };
    return { tabId, callData };
  },
});

export const clearTemplateExport = createProjectCall('ui-designer/clearTemplateExport', {
  mapper({ templateId, exportId }: { templateId: string; exportId: string; }) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'clear-template-export', id, exportId };
    return { tabId, callData };
  },
});

export const setTemplateBulkPatterns = createProjectCall('ui-designer/setTemplateBulkPatterns', {
  mapper({ templateId, patterns }: { templateId: string; patterns: { [exportId: string]: string }; }) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'set-template-bulk-patterns', id, patterns };
    return { tabId, callData };
  },
});

export const newControl = createProjectCall('ui-designer/newControl', {
  mapper({ viewType, viewId, newId, x, y, type }: { viewType: UiViewType; viewId: string; newId: string; x: number; y: number; type: 'display' | 'text' }) {
    const { tabId, id } = extractIds(viewId);
    const callData: UiProjectCall = { operation: 'new-control', viewType, viewId: id, id: newId, x, y, type };
    return { tabId, callData };
  },
});

export const clearControl = createProjectCall('ui-designer/clearControl', {
  mapper({ controlId }: { controlId: string; }) {
    const { tabId, viewType, viewId, id } = extractControlIds(controlId);
    const callData: UiProjectCall = { operation: 'clear-control', viewType, viewId, id };
    return { tabId, callData };
  },
});

export const renameControl = createProjectCall('ui-designer/renameControl', {
  mapper({ controlId, newId }: { controlId: string; newId: string; }) {
    const { tabId, viewType, viewId, id } = extractControlIds(controlId);
    const callData: UiProjectCall = { operation: 'rename-control', viewType, viewId, id, newId };
    return { tabId, callData };
  },
});

export const cloneControl = createProjectCall('ui-designer/cloneControl', {
  mapper({ controlId, newId, targetViewType, targetViewId: fullTargetViewId }: { controlId: string; newId: string; targetViewType: UiViewType; targetViewId: string; }) {
    const { tabId, viewType, viewId, id } = extractControlIds(controlId);
    const targetViewId = extractNullableId(fullTargetViewId, tabId);
    const callData: UiProjectCall = { operation: 'clone-control', viewType, viewId, id, newId, targetViewType, targetViewId };
    return { tabId, callData };
  },
});

export const setControlProperties = createProjectCall(controlPropertiesSet, {
  mapper({ controlId, properties }) {
    const { tabId, viewType, viewId, id } = extractControlIds(controlId);

    const fixedProps = adaptControlLinks(properties, tabId);

    if (fixedProps.style) {
      fixedProps.style = fixedProps.style.map(id => extractNullableId(id, tabId));
    }

    const callData: UiProjectCall = { operation: 'set-control-properties', viewType, viewId, id, properties: fixedProps };
    return { tabId, callData };
  },
  debounce: {
    keyBuilder({ controlId }) {
      return controlId;
    },
    valueMerger(prevValue, newValue) {
      const properties = { ...prevValue.properties, ...newValue.properties };
      return { ...newValue, properties };
    }
  },
});

export const newTemplateInstance = createProjectCall('ui-designer/newTemplateInstance', {
  mapper({ viewType, viewId, newId, templateId: fullTemplateId, x, y }: { viewType: UiViewType; viewId: string; newId: string; templateId: string; x: number; y: number; }) {
    const { tabId, id } = extractIds(viewId);
    const templateId = extractNullableId(fullTemplateId, tabId);
    const callData: UiProjectCall = { operation: 'new-template-instance', viewType, viewId: id, id: newId, templateId, x, y };
    return { tabId, callData };
  },
});

export const clearTemplateInstance = createProjectCall('ui-designer/clearTemplateInstance', {
  mapper({ templateInstanceId }: { templateInstanceId: string; }) {
    const { tabId, viewType, viewId, id } = extractTemplateInstanceIds(templateInstanceId);
    const callData: UiProjectCall = { operation: 'clear-template-instance', viewType, viewId, id };
    return { tabId, callData };
  },
});

export const renameTemplateInstance = createProjectCall('ui-designer/renameTemplateInstance', {
  mapper({ templateInstanceId, newId }: { templateInstanceId: string; newId: string; }) {
    const { tabId, viewType, viewId, id } = extractTemplateInstanceIds(templateInstanceId);
    const callData: UiProjectCall = { operation: 'rename-template-instance', viewType, viewId, id, newId };
    return { tabId, callData };
  },
});

export const cloneTemplateInstance = createProjectCall('ui-designer/cloneTemplateInstance', {
  mapper({ templateInstanceId, newId }: { templateInstanceId: string; newId: string; }) {
    const { tabId, viewType, viewId, id } = extractTemplateInstanceIds(templateInstanceId);
    const callData: UiProjectCall = { operation: 'clone-template-instance', viewType, viewId, id, newId };
    return { tabId, callData };
  },
});

export const moveTemplateInstance = createProjectCall(templateInstanceMoved, {
  mapper({ templateInstanceId, x, y }) {
    const { tabId, viewType, viewId, id } = extractTemplateInstanceIds(templateInstanceId);
    const callData: UiProjectCall = { operation: 'move-template-instance', viewType, viewId, id, x, y };
    return { tabId, callData };
  },
  debounce: {
    keyBuilder({ templateInstanceId }) {
      return templateInstanceId;
    },
    valueMerger(prevValue, newValue) {
      // null = axis not changed
      return { ...newValue, x: newValue.x ?? prevValue.x, y: newValue.y ?? prevValue.y };
    }
  },
});

export const setTemplateInstanceTemplate = createProjectCall('ui-designer/setTemplateInstanceTemplate', {
  mapper({ templateInstanceId, templateId: fullTemplateId }: { templateInstanceId: string; templateId: string; }) {
    const { tabId, viewType, viewId, id } = extractTemplateInstanceIds(templateInstanceId);
    const templateId = extractNullableId(fullTemplateId, tabId);

    const callData: UiProjectCall = { operation: 'set-template-instance-template', viewType, viewId, id, templateId };
    return { tabId, callData };
  }
});

export const setTemplateInstanceBindings = createProjectCall('ui-designer/setTemplateInstanceBindings', {
  mapper({ templateInstanceId, bindings }: { templateInstanceId: string; bindings: { [exportId: string]: UiTemplateInstanceBinding }; }) {
    const { tabId, viewType, viewId, id } = extractTemplateInstanceIds(templateInstanceId);

    const newBindings: typeof bindings = {};
    for (const [key, bindingData] of Object.entries(bindings)) {
      const componentId = extractNullableId(bindingData.componentId, tabId);
      newBindings[key] = { componentId, memberName: bindingData.memberName };
    }
    
    const callData: UiProjectCall = { operation: 'set-template-instance-bindings', viewType, viewId, id, bindings: newBindings };
    return { tabId, callData };
  }
});
