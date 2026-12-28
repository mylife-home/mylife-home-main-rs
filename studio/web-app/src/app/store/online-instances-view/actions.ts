import { createAction } from '@reduxjs/toolkit';
import { createSocketCall } from '../common/socket-call';
import { ActionTypes, Update } from './types';

export const setNotification = createAction<string>(ActionTypes.SET_NOTIFICATION);
export const clearNotification = createAction(ActionTypes.CLEAR_NOTIFICATION);
export const pushUpdates = createAction<Update[]>(ActionTypes.PUSH_UPDATES);
export const executeSystemRestart = createSocketCall<{ instanceName: string, failSafe: boolean; }>(ActionTypes.EXECUTE_SYSTEM_RESTART, 'online/execute-system-restart');
