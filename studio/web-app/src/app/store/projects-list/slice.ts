import { createSlice, PayloadAction } from '@reduxjs/toolkit';
import { createTable, tableSet, tableRemove } from '../common/reducer-tools';
import { Table } from '../common/types';
import { createSocketCall } from '../common/socket-call';
import { newCoreDesignerTab, newUiDesignerTab } from '../tabs/slice';
import { ProjectType, ProjectsListState, CoreProjectItem, UiProjectItem, Update, BaseProjectItem, SetProject, ClearProject, RenameProject } from './types';

const initialState: ProjectsListState = {
  notifierId: null,
  coreProjects: createTable<CoreProjectItem>(),
  uiProjects: createTable<UiProjectItem>(),
};

const slice = createSlice({
  name: 'projects-list',
  initialState,
  reducers: {
    setNotification(state, action: PayloadAction<string>) {
      state.notifierId = action.payload;
    },

    clearNotification(state) {
      state.notifierId = null;
      state.coreProjects = createTable<CoreProjectItem>();
      state.uiProjects = createTable<UiProjectItem>();
    },

    pushUpdates(state, action: PayloadAction<Update[]>) {
      for (const update of action.payload) {
        switch (update.type) {
          case 'core':
            applyUpdate(state.coreProjects, update);
            break;

          case 'ui':
            applyUpdate(state.uiProjects, update);
            break;
        }
      }
    },
  },
});

export const { setNotification, clearNotification, pushUpdates } = slice.actions;
export default slice.reducer;

function applyUpdate<TProjectItem extends BaseProjectItem>(table: Table<TProjectItem>, update: Update) {
  switch(update.operation) {
    case 'set': {
      const typedUpdate = update as SetProject;
      const item = typedUpdate.item as TProjectItem;
      tableSet(table, item, true);
      break;
    }

    case 'clear': {
      const typedUpdate = update as ClearProject;
      tableRemove(table, typedUpdate.id);
      break;
    }

    case 'rename': {
      const { oldId, newId } = update as RenameProject;
      // for now apply it as a clear/set
      const item = table.byId[oldId];
      item.id = newId;
      tableRemove(table, oldId);
      tableSet(table, item, true);
      break;
    }
  }
}

interface CreatedProject {
  type: ProjectType;
  createdId: string;
}

export const createNewProject = createSocketCall<{ type: ProjectType; id: string; }, CreatedProject>('projects-list/createNewProject', 'project-manager/create-new', { resultAction: openCreatedProject });
export const duplicateProject = createSocketCall<{ type: ProjectType; id: string; newId: string; }, CreatedProject>('projects-list/duplicateProject', 'project-manager/duplicate', { resultAction: openCreatedProject });
export const renameProject = createSocketCall<{ type: ProjectType; id: string; newId: string; }>('projects-list/renameProject', 'project-manager/rename');
export const deleteProject = createSocketCall<{ type: ProjectType; id: string; }>('projects-list/deleteProject', 'project-manager/delete');

function openCreatedProject({ type, createdId: projectId }: CreatedProject) {
  switch (type) {
    case 'core':
      return newCoreDesignerTab({ projectId });
    case 'ui':
      return newUiDesignerTab({ projectId });
  }
}
