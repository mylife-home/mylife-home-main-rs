import { UnknownAction } from '@reduxjs/toolkit';
import { AppDispatch, AppState, AppThunk } from '../types';
import { setError } from '../status/actions';
import { socket } from './socket';

interface SocketCallOptions<TPayload, TResult> {
  /** Build the service argument, which is the payload by default. */
  mapper?: (payload: TPayload, state: AppState) => unknown;
  /** Build an action to dispatch with the result. */
  resultAction?: (result: TResult) => UnknownAction;
}

/**
 * Create an action creator which calls a service, and gives a promise of its result when dispatched.
 */
export function createSocketCall<TPayload = void, TResult = void>(type: string, service: string, { mapper, resultAction }: SocketCallOptions<TPayload, TResult> = {}) {
  return (payload: TPayload): AppThunk<Promise<TResult>> => (dispatch, getState) => {
    dispatch({ type, payload });

    return reportFailure(dispatch, async () => {
      // services without argument expect an empty object
      const argument = mapper ? mapper(payload, getState()) : payload ?? {};
      const result = await socket.call<TResult>(service, argument);

      if (resultAction) {
        dispatch(resultAction(result));
      }

      return result;
    });
  };
}

/**
 * Show the error of a failed operation. The caller also gets it, but is free to ignore the promise.
 */
export function reportFailure<TResult>(dispatch: AppDispatch, operation: () => Promise<TResult>) {
  const promise = operation();
  promise.catch(error => dispatch(setError(error)));
  return promise;
}
