import { createReducer, PayloadAction } from '@reduxjs/toolkit';
import { ActionTypes, NewTabAction, TabIdAction, MoveTabAction, UpdateTabAction, TabsState, TabState } from './types';
import { createTable } from '../common/reducer-tools';

const initialState: TabsState = {
  ...createTable<TabState>(),
  activeId: null
};

export default createReducer(initialState, (builder) => {
  builder.addCase(ActionTypes.NEW, (state, action: PayloadAction<NewTabAction, ActionTypes.NEW>) => {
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
  });

  builder.addCase(ActionTypes.CLOSE, (state, action: PayloadAction<TabIdAction, ActionTypes.CLOSE>) => {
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
  });

  builder.addCase(ActionTypes.MOVE, (state, action: PayloadAction<MoveTabAction, ActionTypes.MOVE>) => {
    const { id, position } = action.payload;
    const sourceIndex = state.byId[id].index;
    const targetIndex = position;
    
    state.allIds.splice(sourceIndex, 1);
    state.allIds.splice(targetIndex, 0, id);

    reindex(state);
  });

  builder.addCase(ActionTypes.ACTIVATE, (state, action: PayloadAction<TabIdAction, ActionTypes.ACTIVATE>) => {
    activate(state, action.payload.id);
  });

  builder.addCase(ActionTypes.UPDATE, (state, action: PayloadAction<UpdateTabAction, ActionTypes.UPDATE>) => {
    const { id, title } = action.payload;
    const tab = state.byId[id];
    tab.title = title;
  });
});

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