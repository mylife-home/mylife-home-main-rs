import { createSlice, original, PayloadAction } from '@reduxjs/toolkit';
import type { HistoryRecord } from '../../api/online';
import { addRecords, EMPTY_HISTORY } from './history';
import { OnlineHistoryState } from './types';

const initialState: OnlineHistoryState = {
  notifierId: null,
  ...EMPTY_HISTORY,
};

const MAX_ITEMS = 10000; // should match backend

const slice = createSlice({
  name: 'online-history',
  initialState,
  reducers: {
    setNotification(state, action: PayloadAction<string>) {
      state.notifierId = action.payload;
    },

    clearNotification() {
      return initialState;
    },

    addHistoryRecords(state, action: PayloadAction<HistoryRecord[]>) {
      // From the original, as changing a long list through the draft is slow
      Object.assign(state, addRecords(original(state)!, action.payload, MAX_ITEMS));
    },
  },
});

export const { setNotification, clearNotification, addHistoryRecords } = slice.actions;
export default slice.reducer;
