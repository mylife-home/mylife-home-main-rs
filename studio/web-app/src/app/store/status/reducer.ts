import { createReducer, PayloadAction } from '@reduxjs/toolkit';
import { createTable, tableAdd, tableRemove } from '../common/reducer-tools';
import { ActionTypes, StatusState, RunningRequest } from './types';

const initialState: StatusState = {
  online: false,
  runningRequests: createTable<RunningRequest>(),
  error: null,
};

export default createReducer(initialState, (builder) => {
  builder.addCase(ActionTypes.ONLINE, (state, action: PayloadAction<boolean, ActionTypes.ONLINE>) => {
    state.online = action.payload;
  });

  builder.addCase(ActionTypes.BEGIN_REQUEST, (state, action: PayloadAction<{ id: string; service: string; }, ActionTypes.BEGIN_REQUEST>) => {
    const { id, service } = action.payload;
    const begin = new Date();
    tableAdd(state.runningRequests, { id, service, begin }, true);
  });

  builder.addCase(ActionTypes.END_REQUEST, (state, action: PayloadAction<string, ActionTypes.END_REQUEST>) => {
    tableRemove(state.runningRequests, action.payload);
  });

  builder.addCase(ActionTypes.SET_ERROR, (state, action: PayloadAction<Error, ActionTypes.SET_ERROR>) => {
    state.error = action.payload;
  });

  builder.addCase(ActionTypes.CLEAR_ERROR, (state) => {
    state.error = null;
  });
});
