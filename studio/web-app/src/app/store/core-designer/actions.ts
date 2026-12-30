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
import { componentsMoved, componentConfigured } from './slice';
import { ComponentDefinition, Position, BulkUpdatesData, DeployData, ImportFromOnlineConfig, ImportFromProjectConfig, BulkUpdatesStats } from './types';

const createProjectCall = createProjectCallFactory(getOpenedProject);

export const prepareImportFromProject = createProjectCall('core-designer/prepareImportFromProject', {
  mapper({ tabId, config }: { tabId: string; config: ImportFromProjectConfig }) {
    const callData: CoreProjectCall = { operation: 'prepare-import-from-project', config };
    return { tabId, callData };
  },
  resultMapper(serviceResult: PrepareBulkUpdatesCoreProjectCallResult): BulkUpdatesData {
    return { changes: serviceResult.changes, serverData: serviceResult.serverData };
  }
});

export const prepareImportFromOnline = createProjectCall('core-designer/prepareImportFromOnline', {
  mapper({ tabId, config }: { tabId: string; config: ImportFromOnlineConfig }) {
    const callData: CoreProjectCall = { operation: 'prepare-import-from-online', config };
    return { tabId, callData };
  },
  resultMapper(serviceResult: PrepareBulkUpdatesCoreProjectCallResult): BulkUpdatesData {
    return { changes: serviceResult.changes, serverData: serviceResult.serverData };
  }
});

export const applyBulkUpdates = createProjectCall('core-designer/applyBulkUpdates', {
  mapper({ tabId, serverData, selection }: { tabId: string; selection: string[]; serverData: unknown; }) {
    const callData: CoreProjectCall = { operation: 'apply-bulk-updates', selection, serverData };
    return { tabId, callData };
  },
  resultMapper(serviceResult: ApplyBulkUpdatesCoreProjectCallResult): BulkUpdatesStats {
    return serviceResult.stats;
  }
});

export const validateProject = createProjectCall('core-designer/validateProject', {
  mapper({ tabId }: { tabId: string; }) {
    const callData: CoreProjectCall = { operation: 'validate' };
    return { tabId, callData };
  },
  resultMapper(serviceResult: ValidateCoreProjectCallResult) {
    return serviceResult.validation;
  }
});

export const prepareDeploy = createProjectCall('core-designer/prepareDeploy', {
  mapper({ tabId }: { tabId: string }) {
    const callData: CoreProjectCall = { operation: 'prepare-deploy' };
    return { tabId, callData };
  },
  resultMapper(serviceResult: PrepareDeployCoreProjectCallResult): DeployData {
    const { validation, changes, serverData } = serviceResult;
    return { validation, changes, serverData };
  }
});

export const applyDeploy = createProjectCall('core-designer/applyDeploy', {
  mapper({ tabId, serverData }: { tabId: string; serverData: unknown; }) {
    const callData: CoreProjectCall = { operation: 'apply-deploy', serverData };
    return { tabId, callData };
  }
});

export const setComponent = createProjectCall('core-designer/setComponent', {
  mapper({ templateId: fullTemplateId, componentId, definition: fullDefinition, position }: { templateId: string | null; componentId: string; definition: ComponentDefinition; position: Position; }) {
    const { tabId, id } = extractIds(fullDefinition.id);
    const templateId = fullTemplateId && extractIds(fullTemplateId).id;
    const definition: ComponentDefinition = { type: fullDefinition.type, id };
    const callData: CoreProjectCall = { operation: 'set-component', templateId, componentId, definition, x: position.x, y: position.y };
    return { tabId, callData };
  },
});

export const moveComponents = createProjectCall(componentsMoved, {
  mapper({ componentsIds, delta }) {
    const { tabId, templateId, ids } = extractIdsListWithTemplate(componentsIds);
    const callData: CoreProjectCall = { operation: 'move-components', templateId, componentsIds: ids, delta };
    return { tabId, callData };
  },
});

export const configureComponent = createProjectCall(componentConfigured, {
  mapper({ componentId, configId, configValue }) {
    const { tabId, templateId, id } = extractIdsWithTemplate(componentId);
    const callData: CoreProjectCall = { operation: 'configure-component', templateId, componentId: id, configId, configValue };
    return { tabId, callData };
  },
  debounce: {
    keyBuilder({ componentId, configId }) {
      return `${componentId}:${configId}`;
    },
    valueMerger(prevValue, newValue) {
      return newValue;
    }
  }
});

// newId is new componentId only, not full id
export const renameComponent = createProjectCall('core-designer/renameComponent', {
  mapper({ componentId, newId }: { componentId: string; newId: string }) {
    const { tabId, templateId, id } = extractIdsWithTemplate(componentId);
    const callData: CoreProjectCall = { operation: 'rename-component', templateId, componentId: id, newId };
    return { tabId, callData };
  },
});

export const clearComponents = createProjectCall('core-designer/clearComponents', {
  mapper({ componentsIds }: { componentsIds: string[]; }) {
    const { tabId, templateId, ids } = extractIdsListWithTemplate(componentsIds);
    const callData: CoreProjectCall = { operation: 'clear-components', templateId, componentsIds: ids };
    return { tabId, callData };
  },
});

export const copyComponentsToTemplate = createProjectCall('core-designer/copyComponentsToTemplate', {
  mapper({ componentsIds, templateId: fullTemplateId }: { componentsIds: string[]; templateId: string; }) {
    const { tabId, templateId, ids } = extractIdsListWithTemplate(componentsIds);
    const targetTemplateId = extractIds(fullTemplateId).id;
    const callData: CoreProjectCall = { operation: 'copy-components-to-template', templateId, componentsIds: ids, targetTemplateId };
    return { tabId, callData };
  },
  resultMapper(serviceResult: CopyComponentsCoreProjectCallResult): CopyComponentsStats {
    return serviceResult.stats;
  },
});

export const setTemplate = createProjectCall('core-designer/setTemplate', {
  mapper({ tabId, templateId }: { tabId: string; templateId: string; }) {
    const callData: CoreProjectCall = { operation: 'set-template', templateId };
    return { tabId, callData };
  },
});

// newId is new templateId only, not full id
export const renameTemplate = createProjectCall('core-designer/renameTemplate', {
  mapper({ templateId, newId }: { templateId: string; newId: string }) {
    const { tabId, id } = extractIds(templateId);
    const callData: CoreProjectCall = { operation: 'rename-template', templateId: id, newId };
    return { tabId, callData };
  },
});

export const clearTemplate = createProjectCall('core-designer/clearTemplate', {
  mapper({ templateId }: { templateId: string; }) {
    const { tabId, id } = extractIds(templateId);
    const callData: CoreProjectCall = { operation: 'clear-template', templateId: id };
    return { tabId, callData };
  },
});

export const setTemplateExport = createProjectCall('core-designer/setTemplateExport', {
  mapper({ exportType, exportId, componentId: fullComponentId, propertyName }: { exportType: 'config' | 'member'; exportId: string; componentId: string; propertyName: string; }) {
    const { tabId, templateId, id: componentId } = extractIdsWithTemplate(fullComponentId);
    const callData: CoreProjectCall = { operation: 'set-template-export', templateId, exportType, exportId, componentId, propertyName };
    return { tabId, callData };
  },
});

export const clearTemplateExport = createProjectCall('core-designer/clearTemplateExport', {
  mapper({ templateId, exportType, exportId }: { templateId: string; exportType: 'config' | 'member'; exportId: string }) {
    const { tabId, id } = extractIds(templateId);
    const callData: CoreProjectCall = { operation: 'clear-template-export', templateId: id, exportType, exportId };
    return { tabId, callData };
  },
  resultMapper(serviceResult: PrepareBulkUpdatesCoreProjectCallResult): BulkUpdatesData {
    return { changes: serviceResult.changes, serverData: serviceResult.serverData };
  },
});

export const setBinding = createProjectCall('core-designer/setBinding', {
  mapper({ binding }: { binding: CoreBindingData; }) {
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

export const clearBinding = createProjectCall('core-designer/clearBinding', {
  mapper({ bindingId }: { bindingId: string; }) {
    const { tabId, templateId, id } = extractIdsWithTemplate(bindingId);
    const callData: CoreProjectCall = { operation: 'clear-binding', templateId, bindingId: id };
    return { tabId, callData };
  },
});

export const updateToolbox = createProjectCall('core-designer/updateToolbox', {
  mapper({ itemType, itemId, action }: { itemType: 'instance' | 'plugin'; itemId: string; action: 'show' | 'hide' | 'delete' }) {
    const { tabId, id } = extractIds(itemId);
    const callData: CoreProjectCall = { operation: 'update-toolbox', itemType, itemId: id, action };
    return { tabId, callData };
  },
});
