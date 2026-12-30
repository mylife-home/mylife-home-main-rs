import { createSlice, PayloadAction } from '@reduxjs/toolkit';
import { OnlineStatusState, Status } from './types';

const DEFAULT_STATUS: Status = {
  transportConnected: false
};

const initialState: OnlineStatusState = {
  notifierId: null,
  status: DEFAULT_STATUS
};

const slice = createSlice({
  name: 'online-status',
  initialState,
  reducers: {
    setNotification(state, action: PayloadAction<string>) {
      state.notifierId = action.payload;
    },

    clearNotification(state) {
      state.notifierId = null;
      state.status = DEFAULT_STATUS;
    },

    setStatus(state, action: PayloadAction<Status>) {
      state.status = action.payload;
    },
  },
});

export const { setNotification, clearNotification, setStatus } = slice.actions;
export default slice.reducer;
