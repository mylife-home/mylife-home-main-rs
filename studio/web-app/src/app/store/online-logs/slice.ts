import { createSlice, original, PayloadAction } from '@reduxjs/toolkit';
import { LogItem, OnlineLogsState } from './types';

const initialState: OnlineLogsState = {
  notifierId: null,
  items: []
};

const MAX_LOGS = 10000; // should match backend

const slice = createSlice({
  name: 'online-logs',
  initialState,
  reducers: {
    setNotification(state, action: PayloadAction<string>) {
      state.notifierId = action.payload;
    },

    clearNotification(state) {
      state.notifierId = null;
      state.items = [];
    },

    addLogItems(state, action: PayloadAction<LogItem[]>) {
      // From the original, as changing a long list through the draft is slow
      state.items = original(state)!.items.concat(action.payload).slice(-MAX_LOGS);
    },

    clearLogItems(state) {
      state.items = [];
    },
  },
});

export const { setNotification, clearNotification, addLogItems, clearLogItems } = slice.actions;
export default slice.reducer;
