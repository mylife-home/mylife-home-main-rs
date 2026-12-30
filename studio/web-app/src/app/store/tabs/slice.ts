import { createSlice, PayloadAction } from '@reduxjs/toolkit';
import { DesignerTabActionData } from '../common/designer-types';
import { TabActionData, TabType, TabsState, TabState } from './types';
import { createTable } from '../common/reducer-tools';

const initialState: TabsState = {
  ...createTable<TabState>(),
  activeId: null
};

const slice = createSlice({
  name: 'tabs',
  initialState,
  reducers: {
    newTab(state, action: PayloadAction<{ id: string; type: TabType; title: string; closable: boolean; data: TabActionData | null; }>) {
      const { id, type, title, closable } = action.payload;
      const tab: TabState = {
        id,
        type,
        title,
        closable,
        active: false,
        index: state.allIds.length
      };

      state.byId[id] = tab;
      state.allIds.push(id);

      activate(state, id);
    },

    closeTab(state, action: PayloadAction<{ id: string; }>) {
      const tab = state.byId[action.payload.id];

      delete state.byId[tab.id];
      state.allIds.splice(tab.index, 1);

      reindex(state);

      if (state.activeId === tab.id) {
        // activate new tab
        state.activeId = null;

        if (state.allIds.length === 0) {
          return;
        }

        const newActiveIndex = Math.min(tab.index, state.allIds.length - 1);
        activate(state, state.allIds[newActiveIndex]);
      }
    },

    moveTab(state, action: PayloadAction<{ id: string; position: number; }>) {
      const { id, position } = action.payload;
      const sourceIndex = state.byId[id].index;
      const targetIndex = position;
    
      state.allIds.splice(sourceIndex, 1);
      state.allIds.splice(targetIndex, 0, id);

      reindex(state);
    },

    activateTab(state, action: PayloadAction<{ id: string; }>) {
      activate(state, action.payload.id);
    },

    updateTab(state, action: PayloadAction<{ id: string; title: string; data: TabActionData; }>) {
      const { id, title } = action.payload;
      const tab = state.byId[id];
      tab.title = title;
    },
  },
});

export const { newTab, closeTab, moveTab, activateTab, updateTab } = slice.actions;
export default slice.reducer;

function activate(state: TabsState, id: string) {
  if (state.activeId) {
    const oldTab = state.byId[state.activeId];
    oldTab.active = false;
  }

  state.activeId = id;
  state.byId[id].active = true;
}

function reindex(state: TabsState) {
  for(const [index, id] of state.allIds.entries()) {
    state.byId[id].index = index;
  }
}

let idCounter = 0;

export const newCoreDesignerTab = (data: DesignerTabActionData) => newTab({
  id: `core-designer-${++idCounter}`,
  title: `Designer Core '${data.projectId}'`,
  type: TabType.CORE_DESIGNER,
  closable: true,
  data
});

export const newUiDesignerTab = (data: DesignerTabActionData) => newTab({
  id: `ui-designer-${++idCounter}`,
  title: `Designer UI '${data.projectId}'`,
  type: TabType.UI_DESIGNER,
  closable: true,
  data
});

export const newOnlineComponentsViewTab = () => newTab({
  id: `online-components-view-${++idCounter}`,
  title: `Vue des composants`,
  type: TabType.ONLINE_COMPONENTS_VIEW,
  closable: true,
  data: null
});

export const newOnlineHistoryTab = () => newTab({
  id: `online-history-${++idCounter}`,
  title: `Historique`,
  type: TabType.ONLINE_HISTORY,
  closable: true,
  data: null
});

export const newOnlineInstancesViewTab = () => newTab({
  id: `online-instances-view-${++idCounter}`,
  title: `Vue des instances`,
  type: TabType.ONLINE_INSTANCES_VIEW,
  closable: true,
  data: null
});

export const newOnlineLogsTab = () => newTab({
  id: `online-logs-${++idCounter}`,
  title: `Logs`,
  type: TabType.ONLINE_LOGS,
  closable: true,
  data: null
});

export const updateCoreDesignerTab = (id: string, data: DesignerTabActionData) => updateTab({
  id,
  title: `Designer Core '${data.projectId}'`,
  data
});

export const updateUiDesignerTab = (id: string, data: DesignerTabActionData) => updateTab({
  id,
  title: `Designer UI '${data.projectId}'`,
  data
});
