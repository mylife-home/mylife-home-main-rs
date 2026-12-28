import { createReducer, PayloadAction } from '@reduxjs/toolkit';
import { ActionTypes, OnlineLogsState, LogItem } from './types';

const initialState: OnlineLogsState = {
  notifierId: null,
  items: []
};

const MAX_LOGS = 1000; // should match backend

export default createReducer(initialState, (builder) => {
  builder.addCase(ActionTypes.SET_NOTIFICATION, (state, action: PayloadAction<string, ActionTypes.SET_NOTIFICATION>) => {
    state.notifierId = action.payload;
  });

  builder.addCase(ActionTypes.CLEAR_NOTIFICATION, (state) => {
    state.notifierId = null;
    state.items = [];
  });

  builder.addCase(ActionTypes.ADD_LOG_ITEMS, (state, action: PayloadAction<LogItem[], ActionTypes.ADD_LOG_ITEMS>) => {
    for (const item of action.payload) {
      if (state.items.length === MAX_LOGS) {
        state.items.shift();
      }

      state.items.push(item);
    }
  });
});
