export type SelectionType = 'instance' | 'plugin' | 'component';

/** What the detail panel shows. It can go offline while it is selected */
export interface Selection {
  type: SelectionType;
  id: string;
  display: string;
}

/** What a link can show */
export interface LinkTarget extends Selection {
  type: 'instance' | 'plugin';
}
