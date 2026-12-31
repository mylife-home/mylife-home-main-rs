import { createSlice, PayloadAction } from '@reduxjs/toolkit';
import { createSocketCall } from '../common/socket-call';
import { OnlineInstancesViewState, Update, SetUpdate, ClearUpdate } from './types';

const initialState: OnlineInstancesViewState = {
  notifierId: null,
  instances: {},
  offlineSince: {},
};

const slice = createSlice({
  name: 'online-instances-view',
  initialState,
  reducers: {
    setNotification(state, action: PayloadAction<string>) {
      state.notifierId = action.payload;
    },

    clearNotification(state) {
      state.notifierId = null;
      state.instances = {};
      state.offlineSince = {};
    },

    pushUpdates(state, action: PayloadAction<Update[]>) {
      for (const update of action.payload) {
        switch (update.type) {
          case 'set': {
            const { instanceName, data } = update as SetUpdate;
            state.instances[instanceName] = data;
            delete state.offlineSince[instanceName];
            break;
          }

          case 'clear': {
            // Kept, to notice the ones which do not come back after a restart
            const { instanceName, timestamp } = update as ClearUpdate;
            if (state.instances[instanceName]) {
              state.offlineSince[instanceName] = timestamp;
            }
            break;
          }
        }
      }
    },
  },
});

export const { setNotification, clearNotification, pushUpdates } = slice.actions;
export default slice.reducer;

export const executeSystemRestart = createSocketCall<{ instanceName: string, failSafe: boolean; }>('online-instances-view/executeSystemRestart', 'online/execute-system-restart');
