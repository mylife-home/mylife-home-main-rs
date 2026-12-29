import { createAction } from '@reduxjs/toolkit';
import type {
  CoreBindingData,
  PrepareDeployCoreProjectCallResult,
  CoreProjectCall,
  PrepareBulkUpdatesCoreProjectCallResult,
  ApplyBulkUpdatesCoreProjectCallResult,
  ValidateCoreProjectCallResult,
  CopyComponentsCoreProjectCallResult,
  CopyComponentsStats,
} from '../../api/project-manager';
import { extractIds } from '../common/ids';
import { createProjectCallFactory } from '../common/project-call';
import { extractIdsWithTemplate, extractIdsListWithTemplate } from './ids';
import { getOpenedProject } from './selectors';
import { ActionTypes, ActionPayloads, BulkUpdatesData, BulkUpdatesStats, DeployData, ComponentDefinition } from './types';

export const setNotifier = createAction<ActionPayloads.SetNotifier>(ActionTypes.SET_NOTIFIER);
export const clearAllNotifiers = createAction<ActionPayloads.ClearAllNotifiers>(ActionTypes.CLEAR_ALL_NOTIFIERS);
export const removeOpenedProject = createAction<ActionPayloads.RemoveOpenedProject>(ActionTypes.REMOVE_OPENED_PROJECT);
export const updateProject = createAction<ActionPayloads.UpdateProject>(ActionTypes.UPDATE_PROJECT);
export const activateView = createAction<ActionPayloads.ActivateView>(ActionTypes.ACTIVATE_VIEW);
export const select = createAction<ActionPayloads.Select>(ActionTypes.SELECT);
export const selectComponent = createAction<ActionPayloads.SelectComponent>(ActionTypes.SELECT_COMPONENT);
export const toggleComponentSelection = createAction<ActionPayloads.ToggleComponentSelection>(ActionTypes.TOGGLE_COMPONENT_SELECTION);

const createProjectCall = createProjectCallFactory(getOpenedProject);

export const prepareImportFromProject = createProjectCall(ActionTypes.PREPARE_IMPORT_FROM_PROJECT, {
  mapper({ tabId, config }: ActionPayloads.PrepareImportFromProject) {
    const callData: CoreProjectCall = { operation: 'prepare-import-from-project', config };
    return { tabId, callData };
  },
  resultMapper(serviceResult: PrepareBulkUpdatesCoreProjectCallResult): BulkUpdatesData {
    return { changes: serviceResult.changes, serverData: serviceResult.serverData };
  }
});

export const prepareImportFromOnline = createProjectCall(ActionTypes.PREPARE_IMPORT_FROM_ONLINE, {
  mapper({ tabId, config }: ActionPayloads.PrepareImportFromOnline) {
    const callData: CoreProjectCall = { operation: 'prepare-import-from-online', config };
    return { tabId, callData };
  },
  resultMapper(serviceResult: PrepareBulkUpdatesCoreProjectCallResult): BulkUpdatesData {
    return { changes: serviceResult.changes, serverData: serviceResult.serverData };
  }
});

export const applyBulkUpdates = createProjectCall(ActionTypes.APPLY_BULK_UPDATES, {
  mapper({ tabId, serverData, selection }: ActionPayloads.ApplyBulkUpdates) {
    const callData: CoreProjectCall = { operation: 'apply-bulk-updates', selection, serverData };
    return { tabId, callData };
  },
  resultMapper(serviceResult: ApplyBulkUpdatesCoreProjectCallResult): BulkUpdatesStats {
    return serviceResult.stats;
  }
});

export const validateProject = createProjectCall(ActionTypes.VALIDATE_PROJECT, {
  mapper({ tabId }: ActionPayloads.ValidateProject) {
    const callData: CoreProjectCall = { operation: 'validate' };
    return { tabId, callData };
  },
  resultMapper(serviceResult: ValidateCoreProjectCallResult) {
    return serviceResult.validation;
  }
});

export const prepareDeploy = createProjectCall(ActionTypes.PREPARE_DEPLOY, {
  mapper({ tabId }: { tabId: string }) {
    const callData: CoreProjectCall = { operation: 'prepare-deploy' };
    return { tabId, callData };
  },
  resultMapper(serviceResult: PrepareDeployCoreProjectCallResult): DeployData {
    const { validation, changes, serverData } = serviceResult;
    return { validation, changes, serverData };
  }
});

export const applyDeploy = createProjectCall(ActionTypes.APPLY_DEPLOY, {
  mapper({ tabId, serverData }: ActionPayloads.ApplyDeploy) {
    const callData: CoreProjectCall = { operation: 'apply-deploy', serverData };
    return { tabId, callData };
  }
});

export const setComponent = createProjectCall(ActionTypes.SET_COMPONENT, {
  mapper({ templateId: fullTemplateId, componentId, definition: fullDefinition, position }: ActionPayloads.SetComponent) {
    const { tabId, id } = extractIds(fullDefinition.id);
    const templateId = fullTemplateId && extractIds(fullTemplateId).id;
    const definition: ComponentDefinition = { type: fullDefinition.type, id };
    const callData: CoreProjectCall = { operation: 'set-component', templateId, componentId, definition, x: position.x, y: position.y };
    return { tabId, callData };
  },
});

export const moveComponents = createProjectCall(ActionTypes.MOVE_COMPONENTS, {
  optimistic: true,
  mapper({ componentsIds, delta }: ActionPayloads.MoveComponents) {
    const { tabId, templateId, ids } = extractIdsListWithTemplate(componentsIds);
    const callData: CoreProjectCall = { operation: 'move-components', templateId, componentsIds: ids, delta };
    return { tabId, callData };
  },
});

export const configureComponent = createProjectCall(ActionTypes.CONFIGURE_COMPONENT, {
  optimistic: true,
  mapper({ componentId, configId, configValue }: ActionPayloads.ConfigureComponent) {
    const { tabId, templateId, id } = extractIdsWithTemplate(componentId);
    const callData: CoreProjectCall = { operation: 'configure-component', templateId, componentId: id, configId, configValue };
    return { tabId, callData };
  },
  debounce: {
    keyBuilder({ componentId, configId }: ActionPayloads.ConfigureComponent) {
      return `${componentId}:${configId}`;
    },
    valueMerger(prevValue: ActionPayloads.ConfigureComponent, newValue: ActionPayloads.ConfigureComponent) {
      return newValue;
    }
  }
});

// newId is new componentId only, not full id
export const renameComponent = createProjectCall(ActionTypes.RENAME_COMPONENT, {
  mapper({ componentId, newId }: ActionPayloads.RenameComponent) {
    const { tabId, templateId, id } = extractIdsWithTemplate(componentId);
    const callData: CoreProjectCall = { operation: 'rename-component', templateId, componentId: id, newId };
    return { tabId, callData };
  },
});

export const clearComponents = createProjectCall(ActionTypes.CLEAR_COMPONENTS, {
  mapper({ componentsIds }: ActionPayloads.ClearComponents) {
    const { tabId, templateId, ids } = extractIdsListWithTemplate(componentsIds);
    const callData: CoreProjectCall = { operation: 'clear-components', templateId, componentsIds: ids };
    return { tabId, callData };
  },
});

export const copyComponentsToTemplate = createProjectCall(ActionTypes.COPY_COMPONENTS_TO_TEMPLATE, {
  mapper({ componentsIds, templateId: fullTemplateId }: ActionPayloads.CopyComponentsToTemplate) {
    const { tabId, templateId, ids } = extractIdsListWithTemplate(componentsIds);
    const targetTemplateId = extractIds(fullTemplateId).id;
    const callData: CoreProjectCall = { operation: 'copy-components-to-template', templateId, componentsIds: ids, targetTemplateId };
    return { tabId, callData };
  },
  resultMapper(serviceResult: CopyComponentsCoreProjectCallResult): CopyComponentsStats {
    return serviceResult.stats;
  },
});

export const setTemplate = createProjectCall(ActionTypes.SET_TEMPLATE, {
  mapper({ tabId, templateId }: ActionPayloads.SetTemplate) {
    const callData: CoreProjectCall = { operation: 'set-template', templateId };
    return { tabId, callData };
  },
});

// newId is new templateId only, not full id
export const renameTemplate = createProjectCall(ActionTypes.RENAME_TEMPLATE, {
  mapper({ templateId, newId }: ActionPayloads.RenameTemplate) {
    const { tabId, id } = extractIds(templateId);
    const callData: CoreProjectCall = { operation: 'rename-template', templateId: id, newId };
    return { tabId, callData };
  },
});

export const clearTemplate = createProjectCall(ActionTypes.CLEAR_TEMPLATE, {
  mapper({ templateId }: ActionPayloads.ClearTemplate) {
    const { tabId, id } = extractIds(templateId);
    const callData: CoreProjectCall = { operation: 'clear-template', templateId: id };
    return { tabId, callData };
  },
});

export const setTemplateExport = createProjectCall(ActionTypes.SET_TEMPLATE_EXPORT, {
  mapper({ exportType, exportId, componentId: fullComponentId, propertyName }: ActionPayloads.SetTemplateExport) {
    const { tabId, templateId, id: componentId } = extractIdsWithTemplate(fullComponentId);
    const callData: CoreProjectCall = { operation: 'set-template-export', templateId, exportType, exportId, componentId, propertyName };
    return { tabId, callData };
  },
});

export const clearTemplateExport = createProjectCall(ActionTypes.CLEAR_TEMPLATE_EXPORT, {
  mapper({ templateId, exportType, exportId }: ActionPayloads.ClearTemplateExport) {
    const { tabId, id } = extractIds(templateId);
    const callData: CoreProjectCall = { operation: 'clear-template-export', templateId: id, exportType, exportId };
    return { tabId, callData };
  },
  resultMapper(serviceResult: PrepareBulkUpdatesCoreProjectCallResult): BulkUpdatesData {
    return { changes: serviceResult.changes, serverData: serviceResult.serverData };
  },
});

export const setBinding = createProjectCall(ActionTypes.SET_BINDING, {
  mapper({ binding }: ActionPayloads.SetBinding) {
    const { tabId, templateId, ids } = extractIdsListWithTemplate([binding.sourceComponent, binding.targetComponent]);
    const [sourceComponent, targetComponent] = ids;

    const bindingData: CoreBindingData = {
      ...binding,
      sourceComponent,
      targetComponent,
    };
    
    const callData: CoreProjectCall = { operation: 'set-binding', templateId, binding: bindingData };
    return { tabId, callData };
  },
});

export const clearBinding = createProjectCall(ActionTypes.CLEAR_BINDING, {
  mapper({ bindingId }: ActionPayloads.ClearBinding) {
    const { tabId, templateId, id } = extractIdsWithTemplate(bindingId);
    const callData: CoreProjectCall = { operation: 'clear-binding', templateId, bindingId: id };
    return { tabId, callData };
  },
});

export const updateToolbox = createProjectCall(ActionTypes.UPDATE_TOOLBOX, {
  mapper({ itemType, itemId, action }: ActionPayloads.UpdateToolbox) {
    const { tabId, id } = extractIds(itemId);
    const callData: CoreProjectCall = { operation: 'update-toolbox', itemType, itemId: id, action };
    return { tabId, callData };
  },
});
