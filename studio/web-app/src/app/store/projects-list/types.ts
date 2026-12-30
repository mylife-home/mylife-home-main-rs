import { type CoreProjectInfo, type UiProjectInfo, type ProjectType } from '../../api/project-manager';
import { PluginUsage } from '../../api/component-model';
import { Table } from '../common/types';

export { ProjectType, PluginUsage };

export interface BaseProjectItem {
  id: string; // = name
}

export interface CoreProjectItem extends BaseProjectItem, CoreProjectInfo {
}

export interface UiProjectItem extends BaseProjectItem, UiProjectInfo {
}

export interface ProjectsListState {
  notifierId: string | null;
  coreProjects: Table<CoreProjectItem>;
  uiProjects: Table<UiProjectItem>;
}

export interface Update {
  operation: 'set' | 'clear' | 'rename';
  type: ProjectType;
}

export interface SetProject extends Update {
  operation: 'set';
  item: BaseProjectItem;
}

export interface ClearProject extends Update {
  operation: 'clear';
  id: string;
}

export interface RenameProject extends Update {
  operation: 'rename';
  oldId: string;
  newId: string;
}
