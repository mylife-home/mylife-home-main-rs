import { createAction } from '@reduxjs/toolkit';
import { createSocketCall } from '../common/socket-call';
import { newCoreDesignerTab, newUiDesignerTab } from '../tabs/actions';
import { ActionTypes, Update, ProjectType } from './types';

export const setNotification = createAction<string>(ActionTypes.SET_NOTIFICATION);
export const clearNotification = createAction(ActionTypes.CLEAR_NOTIFICATION);
export const pushUpdates = createAction<Update[]>(ActionTypes.PUSH_UPDATES);

interface CreatedProject {
  type: ProjectType;
  createdId: string;
}

export const createNewProject = createSocketCall<{ type: ProjectType; id: string; }, CreatedProject>(ActionTypes.CREATE_NEW, 'project-manager/create-new', { resultAction: openCreatedProject });
export const duplicateProject = createSocketCall<{ type: ProjectType; id: string; newId: string; }, CreatedProject>(ActionTypes.DUPLICATE, 'project-manager/duplicate', { resultAction: openCreatedProject });
export const renameProject = createSocketCall<{ type: ProjectType; id: string; newId: string; }>(ActionTypes.RENAME, 'project-manager/rename');
export const deleteProject = createSocketCall<{ type: ProjectType; id: string; }>(ActionTypes.DELETE, 'project-manager/delete');

function openCreatedProject({ type, createdId: projectId }: CreatedProject) {
  switch (type) {
    case 'core':
      return newCoreDesignerTab({ projectId });
    case 'ui':
      return newUiDesignerTab({ projectId });
  }
}
