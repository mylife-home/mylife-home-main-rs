import { UnknownAction } from '@reduxjs/toolkit';
import type { Notification } from '../../api/protocol';
import type { SetNameProjectNotification, UpdateProjectNotification } from '../../api/project-manager';
import { AppState, AppStore } from '../types';
import { closeTab, newTab } from '../tabs/slice';
import { getTab } from '../tabs/selectors';
import { TabType } from '../tabs/types';
import { online } from '../status/slice';
import { ProjectType } from '../projects-list/types';
import { Batcher } from './batcher';
import { DesignerTabActionData, OpenedProjectBase } from './designer-types';
import { listenerMiddleware } from './listeners';
import { flushProjectCalls, optimisticEditFailed } from './project-call';
import { socket } from './socket';
import { reportFailure } from './socket-call';

const BATCH_DELAY = 100;

interface Parameters {
  // defines
  projectType: ProjectType;
  tabType: TabType;

  // selectors
  hasOpenedProjects: (state: AppState) => boolean;
  getOpenedProject: (state: AppState, tabId: string) => OpenedProjectBase;
  getOpenedProjectsIdAndProjectIdList: (state: AppState) => { id: string; projectId: string }[];
  getOpenedProjectIdByNotifierId: (state: AppState, notifierId: string) => string | undefined;

  // action creators
  setNotifier: ({ tabId, notifierId }: { tabId: string; notifierId: string }) => UnknownAction;
  clearAllNotifiers: () => UnknownAction;
  removeOpenedProject: ({ tabId }: { tabId: string }) => UnknownAction;
  updateProject: (updates: { tabId: string; update: UpdateProjectNotification }[]) => UnknownAction;
  updateTab: (tabId: string, data: DesignerTabActionData) => UnknownAction;
}

/**
 * Create the connection between the tabs of a designer and their projects on the server.
 *
 * A project is opened on the server while the studio is online with its tab opened.
 */
export function createProjectConnection({ projectType, tabType, hasOpenedProjects, getOpenedProject, getOpenedProjectsIdAndProjectIdList, getOpenedProjectIdByNotifierId, setNotifier, clearAllNotifiers, removeOpenedProject, updateProject, updateTab }: Parameters) {
  return {
    /** Follow the tabs and the connection, and feed the store with the updates. */
    connect({ dispatch, getState }: AppStore) {
      const openProject = async (tabId: string, projectId: string) => {
        const { notifierId } = await socket.call<{ notifierId: string; }>('project-manager/open', { type: projectType, id: projectId });

        if (!getTab(getState(), tabId)) {
          // the tab has been closed in the meantime
          await socket.call('project-manager/close', { notifierId });
          return;
        }

        const { notifierId: previousNotifierId } = getOpenedProject(getState(), tabId);
        dispatch(setNotifier({ tabId, notifierId }));

        if (previousNotifierId) {
          await socket.call('project-manager/close', { notifierId: previousNotifierId });
        }
      };

      // Opening the project again makes the server send its whole content
      const reloadProject = async (tabId: string) => {
        flushProjectCalls(tabId);
        await openProject(tabId, getOpenedProject(getState(), tabId).projectId);
      };

      const closeProject = async (tabId: string) => {
        flushProjectCalls(tabId);

        try {
          const { notifierId } = getOpenedProject(getState(), tabId);
          if (notifierId) { // else it is not opened on the server
            await socket.call('project-manager/close', { notifierId });
          }
        } finally {
          dispatch(removeOpenedProject({ tabId }));
        }
      };

      const applyNotifications = (notifications: Notification[]) => {
        const updates: { tabId: string; update: UpdateProjectNotification }[] = [];
        for (const { notifierId, data } of notifications) {
          const tabId = getOpenedProjectIdByNotifierId(getState(), notifierId);
          if (tabId) { // else project not found => closed, or opened by another designer
            for (const update of data as UpdateProjectNotification[]) {
              updates.push({ tabId, update });
            }
          }
        }

        if (updates.length === 0) {
          return;
        }

        dispatch(updateProject(updates));

        for (const { tabId, update } of updates) {
          if (update.operation === 'set-name') {
            dispatch(updateTab(tabId, { projectId: (update as SetNameProjectNotification).name }));
          }
        }
      };

      const batcher = new Batcher<Notification>(BATCH_DELAY, notifications =>
        reportFailure(dispatch, async () => applyNotifications(notifications))
      );

      listenerMiddleware.startListening({
        actionCreator: newTab,
        effect: ({ payload: { id, type, data } }) => {
          if (type === tabType) {
            reportFailure(dispatch, () => openProject(id, (data as DesignerTabActionData).projectId));
          }
        },
      });

      listenerMiddleware.startListening({
        actionCreator: closeTab,
        effect: ({ payload: { id } }) => {
          if (getOpenedProject(getState(), id)) { // else it was another tab type
            reportFailure(dispatch, () => closeProject(id));
          }
        },
      });

      listenerMiddleware.startListening({
        actionCreator: optimisticEditFailed,
        effect: ({ payload: { tabId } }) => {
          // without notifier, the project is about to be opened: its content will come anyway
          if (getTab(getState(), tabId) && getOpenedProject(getState(), tabId)?.notifierId) {
            reportFailure(dispatch, () => reloadProject(tabId));
          }
        },
      });

      listenerMiddleware.startListening({
        actionCreator: online,
        effect: ({ payload: isOnline }) => {
          if (!hasOpenedProjects(getState())) {
            return;
          }

          if (!isOnline) {
            dispatch(clearAllNotifiers());
            return;
          }

          for (const { id, projectId } of getOpenedProjectsIdAndProjectIdList(getState())) {
            reportFailure(dispatch, () => openProject(id, projectId));
          }
        },
      });

      socket.onNotification(notification => {
        if (notification.notifierType === 'project-manager/opened-project') {
          batcher.add(notification);
        }
      });
    },
  };
}
