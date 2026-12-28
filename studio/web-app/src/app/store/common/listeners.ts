import { createListenerMiddleware } from '@reduxjs/toolkit';
import { AppDispatch, AppState } from '../types';

export const listenerMiddleware = createListenerMiddleware<AppState, AppDispatch>();
