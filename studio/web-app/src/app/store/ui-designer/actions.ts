import { createAction } from '@reduxjs/toolkit';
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
import { ActionTypes, ActionPayloads } from './types';

export const setNotifier = createAction<ActionPayloads.SetNotifier>(ActionTypes.SET_NOTIFIER);
export const clearAllNotifiers = createAction(ActionTypes.CLEAR_ALL_NOTIFIERS);
export const removeOpenedProject = createAction<ActionPayloads.RemoveOpenedProject>(ActionTypes.REMOVE_OPENED_PROJECT);
export const updateProject = createAction<ActionPayloads.UpdateProject>(ActionTypes.UPDATE_PROJECT);
export const select = createAction<ActionPayloads.Select>(ActionTypes.SELECT);

const createProjectCall = createProjectCallFactory(getOpenedProject);

export const validateProject = createProjectCall(ActionTypes.VALIDATE_PROJECT, {
  mapper({ tabId }: ActionPayloads.ValidateProject) {
    const callData: UiProjectCall = { operation: 'validate' };
    return { tabId, callData };
  },
  resultMapper(serviceResult: ValidateUiProjectCallResult) {
    return serviceResult.errors;
  }
});

export const refreshComponentsFromOnline = createProjectCall(ActionTypes.REFRESH_COMPONENTS_FROM_ONLINE, {
  mapper({ tabId }: ActionPayloads.RefreshComponentsFromOnline) {
    const callData: UiProjectCall = { operation: 'refresh-components-from-online' };
    return { tabId, callData };
  },
  resultMapper(serviceResult: RefreshComponentsUiProjectCallResult) {
    return { breakingOperations: serviceResult.breakingOperations, serverData: serviceResult.serverData };
  }
});

export const refreshComponentsFromProject = createProjectCall(ActionTypes.REFRESH_COMPONENTS_FROM_PROJECT, {
  mapper({ tabId, projectId }: ActionPayloads.RefreshComponentsFromProject) {
    const callData: UiProjectCall = { operation: 'refresh-components-from-project', projectId };
    return { tabId, callData };
  },
  resultMapper(serviceResult: RefreshComponentsUiProjectCallResult) {
    return { breakingOperations: serviceResult.breakingOperations, serverData: serviceResult.serverData };
  }
});

export const applyRefreshComponents = createProjectCall(ActionTypes.APPLY_REFRESH_COMPONENTS, {
  mapper({ tabId, serverData }: ActionPayloads.ApplyRefreshComponents) {
    const callData: UiProjectCall = { operation: 'apply-refresh-components', serverData };
    return { tabId, callData };
  }
});

export const deployProject = createProjectCall(ActionTypes.DEPLOY_PROJECT, {
  mapper({ tabId }: ActionPayloads.DeployProject) {
    const callData: UiProjectCall = { operation: 'deploy' };
    return { tabId, callData };
  },
  resultMapper(serviceResult: DeployUiProjectCallResult) {
    return { validationErrors: serviceResult.validationErrors, deployError: serviceResult.deployError };
  }
});

export const setDefaultWindow = createProjectCall(ActionTypes.SET_DEFAULT_WINDOW, {
  mapper({ tabId, defaultWindow }: ActionPayloads.SetDefaultWindow) {
    const desktop = extractNullableId(defaultWindow.desktop, tabId);
    const mobile = extractNullableId(defaultWindow.mobile, tabId);
    const callData: UiProjectCall = { operation: 'set-default-window', defaultWindow: { desktop, mobile } };
    return { tabId, callData };
  },
});

export const setResource = createProjectCall(ActionTypes.SET_RESOURCE, {
  mapper({ tabId, resource }: ActionPayloads.SetResource) {
    const { id, resourceId, ...resourceData } = resource;
    const callData: UiProjectCall = { operation: 'set-resource', id: resourceId, resource: resourceData };
    return { tabId, callData };
  },
});

export const clearResource = createProjectCall(ActionTypes.CLEAR_RESOURCE, {
  mapper({ resourceId }: ActionPayloads.ClearResource) {
    const { tabId, id } = extractIds(resourceId);
    const callData: UiProjectCall = { operation: 'clear-resource', id };
    return { tabId, callData };
  },
});

export const renameResource = createProjectCall(ActionTypes.RENAME_RESOURCE, {
  mapper({ resourceId, newId }: ActionPayloads.RenameResource) {
    const { tabId, id } = extractIds(resourceId);
    const callData: UiProjectCall = { operation: 'rename-resource', id, newId };
    return { tabId, callData };
  },
});

export const setStyle = createProjectCall(ActionTypes.SET_STYLE, {
  mapper({ tabId, style }: ActionPayloads.SetStyle) {
    const { id, styleId, ...styleData } = style;
    const callData: UiProjectCall = { operation: 'set-style', id: styleId, style: styleData };
    return { tabId, callData };
  },
});

export const clearStyle = createProjectCall(ActionTypes.CLEAR_STYLE, {
  mapper({ styleId }: ActionPayloads.ClearStyle) {
    const { tabId, id } = extractIds(styleId);
    const callData: UiProjectCall = { operation: 'clear-style', id };
    return { tabId, callData };
  },
});

export const renameStyle = createProjectCall(ActionTypes.RENAME_STYLE, {
  mapper({ styleId, newId }: ActionPayloads.RenameStyle) {
    const { tabId, id } = extractIds(styleId);
    const callData: UiProjectCall = { operation: 'rename-style', id, newId };
    return { tabId, callData };
  },
});

export const newWindow = createProjectCall(ActionTypes.NEW_WINDOW, {
  mapper({ tabId, newId }: ActionPayloads.NewWindow) {
    const callData: UiProjectCall = { operation: 'new-window', id: newId };
    return { tabId, callData };
  },
});

export const clearWindow = createProjectCall(ActionTypes.CLEAR_WINDOW, {
  mapper({ windowId }: ActionPayloads.ClearWindow) {
    const { tabId, id } = extractIds(windowId);
    const callData: UiProjectCall = { operation: 'clear-window', id };
    return { tabId, callData };
  },
});

export const renameWindow = createProjectCall(ActionTypes.RENAME_WINDOW, {
  mapper({ windowId, newId }: ActionPayloads.RenameWindow) {
    const { tabId, id } = extractIds(windowId);
    const callData: UiProjectCall = { operation: 'rename-window', id, newId };
    return { tabId, callData };
  },
});

export const cloneWindow = createProjectCall(ActionTypes.CLONE_WINDOW, {
  mapper({ windowId, newId }: { windowId: string; newId: string }) {
    const { tabId, id } = extractIds(windowId);
    const callData: UiProjectCall = { operation: 'clone-window', id, newId };
    return { tabId, callData };
  },
});

export const setWindowProperties = createProjectCall(ActionTypes.SET_WINDOW_PROPERTIES, {
  optimistic: true,
  mapper({ windowId, properties }: ActionPayloads.SetWindowProperties) {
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
    keyBuilder({ windowId }: ActionPayloads.SetWindowProperties) {
      return windowId;
    },
    valueMerger(prevValue: ActionPayloads.SetWindowProperties, newValue: ActionPayloads.SetWindowProperties): ActionPayloads.SetWindowProperties {
      const properties = { ...prevValue.properties, ...newValue.properties };
      return { ...newValue, properties };
    }
  },
});

export const newTemplate = createProjectCall(ActionTypes.NEW_TEMPLATE, {
  mapper({ tabId, newId }: ActionPayloads.NewTemplate) {
    const callData: UiProjectCall = { operation: 'new-template', id: newId };
    return { tabId, callData };
  },
});

export const clearTemplate = createProjectCall(ActionTypes.CLEAR_TEMPLATE, {
  mapper({ templateId }: ActionPayloads.ClearTemplate) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'clear-template', id };
    return { tabId, callData };
  },
});

export const renameTemplate = createProjectCall(ActionTypes.RENAME_TEMPLATE, {
  mapper({ templateId, newId }: ActionPayloads.RenameTemplate) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'rename-template', id, newId };
    return { tabId, callData };
  },
});

export const cloneTemplate = createProjectCall(ActionTypes.CLONE_TEMPLATE, {
  mapper({ templateId, newId }: { templateId: string; newId: string }) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'clone-template', id, newId };
    return { tabId, callData };
  },
});

export const setTemplateProperties = createProjectCall(ActionTypes.SET_TEMPLATE_PROPERTIES, {
  optimistic: true,
  mapper({ templateId, properties }: ActionPayloads.SetTemplateProperties) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'set-template-properties', id, properties };
    return { tabId, callData };
  },
  debounce: {
    keyBuilder({ templateId }: ActionPayloads.SetTemplateProperties) {
      return templateId;
    },
    valueMerger(prevValue: ActionPayloads.SetTemplateProperties, newValue: ActionPayloads.SetTemplateProperties): ActionPayloads.SetTemplateProperties {
      const properties = { ...prevValue.properties, ...newValue.properties };
      return { ...newValue, properties };
    }
  },
});

export const setTemplateExport = createProjectCall(ActionTypes.SET_TEMPLATE_EXPORT, {
  mapper({ templateId, exportId, memberType, valueType }: ActionPayloads.SetTemplateExport) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'set-template-export', id, exportId, memberType, valueType };
    return { tabId, callData };
  },
});

export const clearTemplateExport = createProjectCall(ActionTypes.CLEAR_TEMPLATE_EXPORT, {
  mapper({ templateId, exportId }: ActionPayloads.ClearTemplateExport) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'clear-template-export', id, exportId };
    return { tabId, callData };
  },
});

export const setTemplateBulkPatterns = createProjectCall(ActionTypes.SET_TEMPLATE_BULK_PATTERNS, {
  mapper({ templateId, patterns }: ActionPayloads.SetTemplateBulkPatterns) {
    const { tabId, id } = extractIds(templateId);
    const callData: UiProjectCall = { operation: 'set-template-bulk-patterns', id, patterns };
    return { tabId, callData };
  },
});

export const newControl = createProjectCall(ActionTypes.NEW_CONTROL, {
  mapper({ viewType, viewId, newId, x, y, type }: ActionPayloads.NewControl) {
    const { tabId, id } = extractIds(viewId);
    const callData: UiProjectCall = { operation: 'new-control', viewType, viewId: id, id: newId, x, y, type };
    return { tabId, callData };
  },
});

export const clearControl = createProjectCall(ActionTypes.CLEAR_CONTROL, {
  mapper({ controlId }: ActionPayloads.ClearControl) {
    const { tabId, viewType, viewId, id } = extractControlIds(controlId);
    const callData: UiProjectCall = { operation: 'clear-control', viewType, viewId, id };
    return { tabId, callData };
  },
});

export const renameControl = createProjectCall(ActionTypes.RENAME_CONTROL, {
  mapper({ controlId, newId }: ActionPayloads.RenameControl) {
    const { tabId, viewType, viewId, id } = extractControlIds(controlId);
    const callData: UiProjectCall = { operation: 'rename-control', viewType, viewId, id, newId };
    return { tabId, callData };
  },
});

export const cloneControl = createProjectCall(ActionTypes.CLONE_CONTROL, {
  mapper({ controlId, newId, targetViewType, targetViewId: fullTargetViewId }: ActionPayloads.CloneControl) {
    const { tabId, viewType, viewId, id } = extractControlIds(controlId);
    const targetViewId = extractNullableId(fullTargetViewId, tabId);
    const callData: UiProjectCall = { operation: 'clone-control', viewType, viewId, id, newId, targetViewType, targetViewId };
    return { tabId, callData };
  },
});

export const setControlProperties = createProjectCall(ActionTypes.SET_CONTROL_PROPERTIES, {
  optimistic: true,
  mapper({ controlId, properties }: ActionPayloads.SetControlProperties) {
    const { tabId, viewType, viewId, id } = extractControlIds(controlId);

    const fixedProps = adaptControlLinks(properties, tabId);

    if (fixedProps.style) {
      fixedProps.style = fixedProps.style.map(id => extractNullableId(id, tabId));
    }

    const callData: UiProjectCall = { operation: 'set-control-properties', viewType, viewId, id, properties: fixedProps };
    return { tabId, callData };
  },
  debounce: {
    keyBuilder({ controlId }: ActionPayloads.SetControlProperties) {
      return controlId;
    },
    valueMerger(prevValue: ActionPayloads.SetControlProperties, newValue: ActionPayloads.SetControlProperties): ActionPayloads.SetControlProperties {
      const properties = { ...prevValue.properties, ...newValue.properties };
      return { ...newValue, properties };
    }
  },
});

export const newTemplateInstance = createProjectCall(ActionTypes.NEW_TEMPLATE_INSTANCE, {
  mapper({ viewType, viewId, newId, templateId: fullTemplateId, x, y }: ActionPayloads.NewTemplateInstance) {
    const { tabId, id } = extractIds(viewId);
    const templateId = extractNullableId(fullTemplateId, tabId);
    const callData: UiProjectCall = { operation: 'new-template-instance', viewType, viewId: id, id: newId, templateId, x, y };
    return { tabId, callData };
  },
});

export const clearTemplateInstance = createProjectCall(ActionTypes.CLEAR_TEMPLATE_INSTANCE, {
  mapper({ templateInstanceId }: ActionPayloads.ClearTemplateInstance) {
    const { tabId, viewType, viewId, id } = extractTemplateInstanceIds(templateInstanceId);
    const callData: UiProjectCall = { operation: 'clear-template-instance', viewType, viewId, id };
    return { tabId, callData };
  },
});

export const renameTemplateInstance = createProjectCall(ActionTypes.RENAME_TEMPLATE_INSTANCE, {
  mapper({ templateInstanceId, newId }: ActionPayloads.RenameTemplateInstance) {
    const { tabId, viewType, viewId, id } = extractTemplateInstanceIds(templateInstanceId);
    const callData: UiProjectCall = { operation: 'rename-template-instance', viewType, viewId, id, newId };
    return { tabId, callData };
  },
});

export const cloneTemplateInstance = createProjectCall(ActionTypes.CLONE_TEMPLATE_INSTANCE, {
  mapper({ templateInstanceId, newId }: ActionPayloads.CloneTemplateInstance) {
    const { tabId, viewType, viewId, id } = extractTemplateInstanceIds(templateInstanceId);
    const callData: UiProjectCall = { operation: 'clone-template-instance', viewType, viewId, id, newId };
    return { tabId, callData };
  },
});

export const moveTemplateInstance = createProjectCall(ActionTypes.MOVE_TEMPLATE_INSTANCE, {
  optimistic: true,
  mapper({ templateInstanceId, x, y }: ActionPayloads.MoveTemplateInstance) {
    const { tabId, viewType, viewId, id } = extractTemplateInstanceIds(templateInstanceId);
    const callData: UiProjectCall = { operation: 'move-template-instance', viewType, viewId, id, x, y };
    return { tabId, callData };
  },
  debounce: {
    keyBuilder({ templateInstanceId }: ActionPayloads.MoveTemplateInstance) {
      return templateInstanceId;
    },
    valueMerger(prevValue: ActionPayloads.MoveTemplateInstance, newValue: ActionPayloads.MoveTemplateInstance): ActionPayloads.MoveTemplateInstance {
      return { ...prevValue, ...newValue };
    }
  },
});

export const setTemplateInstanceTemplate = createProjectCall(ActionTypes.SET_TEMPLATE_INSTANCE_TEMPLATE, {
  mapper({ templateInstanceId, templateId: fullTemplateId }: ActionPayloads.SetTemplateInstanceTemplate) {
    const { tabId, viewType, viewId, id } = extractTemplateInstanceIds(templateInstanceId);
    const templateId = extractNullableId(fullTemplateId, tabId);

    const callData: UiProjectCall = { operation: 'set-template-instance-template', viewType, viewId, id, templateId };
    return { tabId, callData };
  }
});

export const setTemplateInstanceBindings = createProjectCall(ActionTypes.SET_TEMPLATE_INSTANCE_BINDINGS, {
  mapper({ templateInstanceId, bindings }: ActionPayloads.SetTemplateInstanceBindings) {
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
