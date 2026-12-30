import type { Member, ConfigItem } from '../../api/component-model';
import type { 
  CoreBindingData, CoreComponentData, coreImportData, CorePluginData, ImportFromOnlineConfig, ImportFromProjectConfig, BulkUpdatesStats, coreValidation, DeployChanges, 
  CoreTemplateExports, CoreTemplateConfigExport, CoreTemplateMemberExport, UpdateProjectNotification, CoreComponentDefinition, CoreComponentDefinitionType, CoreComponentConfiguration, CopyComponentsStats
} from '../../api/project-manager';
import type { DesignerTabActionData, OpenedProjectBase } from '../common/designer-types';
import { Table } from '../common/types';

export type { CoreToolboxDisplay, SetNameProjectNotification } from '../../api/project-manager';

export type TemplateExports = CoreTemplateExports;
export type TemplateConfigExport = CoreTemplateConfigExport;
export type TemplateMemberExport = CoreTemplateMemberExport;

export type ComponentConfiguration = CoreComponentConfiguration;

export { PluginUsage, MemberType, ConfigType } from '../../api/component-model';
export type { DesignerTabActionData, Member, ConfigItem, CoreBindingData, ImportFromOnlineConfig, ImportFromProjectConfig, BulkUpdatesStats, coreValidation, coreImportData, DeployChanges, UpdateProjectNotification, CopyComponentsStats };

export type Use = 'unused' | 'external' | 'used';

export interface ComponentDefinitionStats {
  use: Use;
  components: 0;
  externalComponents: 0;
}

export interface InstanceStats extends ComponentDefinitionStats {
  plugins: number;
  hasHidden: boolean;
  hasShown: boolean;
}

export type ComponentDefinitionType = CoreComponentDefinitionType;
export type ComponentDefinition = CoreComponentDefinition;

export interface Instance {
  id: string;
  instanceName: string;
  plugins: string[];
}

export interface Plugin extends Omit<CorePluginData, 'instanceName'> {
  id: string;
  instance: string; // instance ID
  usageComponents: string[]; // components using this plugin
}

export interface Binding extends CoreBindingData {
  id: string;
}

export interface Position {
  x: number;
  y: number;
}

export interface Component extends CoreComponentData {
  // plugin points to store plugin id: `projectId:instanceName:module.name`
  id: string;
  templateId: string | null; // null if main view
  componentId: string;
  bindings: { [memberName: string]: string[]; };
}

export type SelectionType = 'components' | 'binding';

export interface Selection {
  type: SelectionType;
}

export interface BindingSelection extends Selection {
  type: 'binding';
  id: string;
}

export type MultiSelectionIds = { [id: string]: true };

export interface ComponentsSelection extends Selection {
  type: 'components';
  ids: MultiSelectionIds;
}

export interface CoreOpenedProject extends OpenedProjectBase, View {
  instances: string[];
  plugins: string[];
  templates: string[];

  activeTemplate: string | null; // null if main view is active
  viewSelection: Selection | null; // selection on the view
}

export interface Template extends View {
  id: string;
  templateId: string;
  exports: TemplateExports;

  usageComponents: string[]; // components using this template
}

export interface CoreDesignerState {
  openedProjects: Table<CoreOpenedProject>;
  instances: Table<Instance>;
  plugins: Table<Plugin>;
  templates: Table<Template>;
  components: Table<Component>;
  bindings: Table<Binding>;
}

export interface View {
  components: string[];
  bindings: string[];
}

export interface ComponentDefinitionProperties {
  readonly stateIds: string[];
  readonly actionIds: string[];
  readonly configIds: string[];

  readonly members: { [name: string]: Member };
  readonly config: { [name: string]: ConfigItem; };
}

export interface BulkUpdatesData {
  changes: coreImportData.ObjectChange[];
  serverData: unknown;
}

export interface DeployData {
  validation: coreValidation.Item[];
  changes: DeployChanges;
  serverData: unknown;
}
