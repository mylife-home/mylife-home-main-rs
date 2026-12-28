import { UnknownAction, ThunkAction, ThunkDispatch } from '@reduxjs/toolkit';
import reducer from './reducer';

export type AppState = ReturnType<typeof reducer>;

export type AppDispatch = ThunkDispatch<AppState, unknown, UnknownAction>;
export type AppThunk<Result> = ThunkAction<Result, AppState, unknown, UnknownAction>;

export interface AppStore {
  dispatch: AppDispatch;
  getState: () => AppState;
}
