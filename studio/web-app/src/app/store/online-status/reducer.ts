import { createReducer, PayloadAction } from '@reduxjs/toolkit';
import { OnlineStatusState, ActionTypes, Status } from './types';

const DEFAULT_STATUS: Status = {
  transportConnected: null
};

const initialState: OnlineStatusState = {
  notifierId: null,
  status: DEFAULT_STATUS
};

export default createReducer(initialState, (builder) => {
  builder.addCase(ActionTypes.SET_NOTIFICATION, (state, action: PayloadAction<string, ActionTypes.SET_NOTIFICATION>) => {
    state.notifierId = action.payload;
  });

  builder.addCase(ActionTypes.CLEAR_NOTIFICATION, (state) => {
    state.notifierId = null;
    state.status = DEFAULT_STATUS;
  });

  builder.addCase(ActionTypes.SET_STATUS, (state, action: PayloadAction<Status, ActionTypes.SET_STATUS>) => {
    state.status = action.payload;
  });
});
