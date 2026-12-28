import { createAction } from '@reduxjs/toolkit';
import { createSocketCall } from '../common/socket-call';
import { ActionTypes, Update } from './types';

export const setNotification = createAction<string>(ActionTypes.SET_NOTIFICATION);
export const clearNotification = createAction(ActionTypes.CLEAR_NOTIFICATION);
export const pushUpdates = createAction<Update[]>(ActionTypes.PUSH_UPDATES);
export const executeComponentAction = createSocketCall<{ componentId: string, action: string, value: any }>(ActionTypes.EXECUTE_COMPONENT_ACTION, 'online/execute-component-action');
