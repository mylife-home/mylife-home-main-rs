import { Action, AnyAction, ThunkAction, ThunkDispatch } from '@reduxjs/toolkit';
import reducer from './reducer';

export type AppState = ReturnType<typeof reducer>;

export type AppDispatch = ThunkDispatch<AppState, unknown, AnyAction>;
export type AppThunk<Result> = ThunkAction<Result, AppState, unknown, AnyAction>;

export interface AppStore {
  dispatch: AppDispatch;
  getState: () => AppState;
}

export type AsyncDispatch<Result = void> = (action: Action) => Promise<Result>;
