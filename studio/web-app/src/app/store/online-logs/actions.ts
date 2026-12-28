import { createAction } from '@reduxjs/toolkit';
import { AppThunk } from '../types';
import { downloadLogs } from './download';
import { getItems } from './selectors';
import { ActionTypes, LogItem } from './types';

export const setNotification = createAction<string>(ActionTypes.SET_NOTIFICATION);
export const clearNotification = createAction(ActionTypes.CLEAR_NOTIFICATION);
export const addLogItems = createAction<LogItem[]>(ActionTypes.ADD_LOG_ITEMS);

export const downloadFile = ({ type }: { type: 'csv' | 'jsonl' }): AppThunk<void> => (dispatch, getState) => downloadLogs(type, getItems(getState()));
