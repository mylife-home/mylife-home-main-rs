import type { Component } from '../../api/component-model';
import type { UiBreakingOperation, UiPluginData, UiElementPath, UiElementPathNode, UiWindowData, UiControlData, UiResourceData, UiStyleData, UiTemplateData, UiViewData, UiTemplateInstanceData, UiTemplateExport, UiTemplateInstanceBinding } from '../../api/project-manager';
import type { UiDefaultWindowData } from '../../api/ui-model';
import type { DesignerTabActionData, OpenedProjectBase } from '../common/designer-types';
import { Table } from '../common/types';

export { MemberType } from '../../api/component-model';
export type { DesignerTabActionData, UiTemplateExport, UiTemplateInstanceBinding };

export type DefaultWindow = UiDefaultWindowData;

export interface UiResource extends UiResourceData {
  id: string;
  resourceId: string; // id in project
}

export interface UiStyle extends UiStyleData {
  id: string;
  styleId: string; // id in project
}

export type UiViewType = 'window' | 'template';

export interface UiView extends Omit<UiViewData, 'controls' | 'templates'> {
  id: string;
  controls: string[];
  templates: string[];
}

export interface UiWindow extends UiView, Omit<UiWindowData, 'controls' | 'templates'> {
  windowId: string; // id in project
}

export interface UiTemplate extends UiView, Omit<UiTemplateData, 'controls' | 'templates'> {
  templateId: string; // id in project
}

export interface UiTemplateInstance extends UiTemplateInstanceData {
  id: string;
  templateInstanceId: string; // id in view
}

export interface UiControl extends UiControlData {
  id: string;
  controlId: string; // id in view
}

export type SelectionType = 'project' | 'windows' | 'window' | 'templates' | 'template' | 'resources' | 'styles' | 'components';

export interface Selection {
  type: SelectionType;
  id?: string;
}

export interface UiComponent extends Component {
  // plugin points to store plugin id: `projectId:instanceName:module.name`
  componentId: string; // id in project
}

export interface UiPlugin extends UiPluginData {
  id: string; // id: projectId:instanceName:module.name
}

export interface UiOpenedProject extends OpenedProjectBase {
  components: string[];
  plugins: string[];
  resources: string[];
  styles: string[];
  windows: string[];
  templates: string[];
  defaultWindow: DefaultWindow;
  selection: Selection;
}

export interface UiDesignerState {
  openedProjects: Table<UiOpenedProject>;
  components: Table<UiComponent>;
  plugins: Table<UiPlugin>;
  resources: Table<UiResource>;
  styles: Table<UiStyle>;
  windows: Table<UiWindow>;
  templates: Table<UiTemplate>;
  controls: Table<UiControl>;
  templateInstances: Table<UiTemplateInstance>;
}

export { UiElementPath, UiElementPathNode };
export type Usage = UiElementPath[];

export interface RefreshData {
  breakingOperations: UiBreakingOperation[];
  serverData: unknown;
}
