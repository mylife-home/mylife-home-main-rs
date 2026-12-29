import { createSlice, PayloadAction } from '@reduxjs/toolkit';
import { AppThunk } from '../types';
import { downloadLogs } from './download';
import { getItems } from './selectors';
import { OnlineLogsState, LogItem } from './types';

const initialState: OnlineLogsState = {
  notifierId: null,
  items: []
};

const MAX_LOGS = 1000; // should match backend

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
      for (const item of action.payload) {
        if (state.items.length === MAX_LOGS) {
          state.items.shift();
        }

        state.items.push(item);
      }
    },
  },
});

export const { setNotification, clearNotification, addLogItems } = slice.actions;
export default slice.reducer;

export const downloadFile = ({ type }: { type: 'csv' | 'jsonl' }): AppThunk<void> => (dispatch, getState) => downloadLogs(type, getItems(getState()));
