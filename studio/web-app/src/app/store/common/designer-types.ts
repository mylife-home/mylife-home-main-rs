import { TabActionData } from '../tabs/types';

export interface DesignerTabActionData extends TabActionData {
  projectId: string;
}

export interface OpenedProjectBase {
  id: string; // = tabId
  projectId: string; // TODO: can change, need to update tab title on change
  notifierId: string;
}
