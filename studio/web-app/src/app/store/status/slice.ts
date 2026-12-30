import { createSlice, PayloadAction } from '@reduxjs/toolkit';
import { createTable, tableAdd, tableRemove } from '../common/reducer-tools';
import { StatusState, RunningRequest } from './types';

const initialState: StatusState = {
  online: false,
  runningRequests: createTable<RunningRequest>(),
  error: null,
};

const slice = createSlice({
  name: 'status',
  initialState,
  reducers: {
    online(state, action: PayloadAction<boolean>) {
      state.online = action.payload;
    },

    beginRequest(state, action: PayloadAction<{ id: string; service: string; }>) {
      const { id, service } = action.payload;
      const begin = new Date();
      tableAdd(state.runningRequests, { id, service, begin }, true);
    },

    endRequest(state, action: PayloadAction<string>) {
      tableRemove(state.runningRequests, action.payload);
    },

    setError(state, action: PayloadAction<unknown>) {
      state.error = action.payload as Error; // a caught value has no type, but only errors are thrown
    },

    clearError(state) {
      state.error = null;
    },
  },
});

export const { online, beginRequest, endRequest, setError, clearError } = slice.actions;
export default slice.reducer;
