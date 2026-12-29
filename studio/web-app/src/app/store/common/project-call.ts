import { createAction, PayloadActionCreator } from '@reduxjs/toolkit';
import type { ProjectCall } from '../../api/project-manager';
import { AppState, AppThunk } from '../types';
import { OpenedProjectBase } from './designer-types';
import { KeyedDebouncer } from './keyed-debouncer';
import { socket } from './socket';
import { reportFailure } from './socket-call';

const DEBOUNCE_DELAY = 3000;

// Grouped by tab, so that the calls made on a project are sent in order
const debouncer = new KeyedDebouncer(DEBOUNCE_DELAY);

/** An edit already visible in the store has failed: the store does not match the project anymore. */
export const optimisticEditFailed = createAction<{ tabId: string; }>('common/optimisticEditFailed');

interface ProjectCallOptions<TPayload, TServiceResult, TResult> {
  mapper: (payload: TPayload) => { tabId: string; callData: ProjectCall; };
  /** Build the result given to the caller, which is the service result by default. */
  resultMapper?: (serviceResult: TServiceResult) => TResult;
  /** Delay the call, and merge it with the next ones as long as they have the same key. */
  debounce?: {
    keyBuilder: (payload: TPayload) => string;
    valueMerger: (prevValue: TPayload, newValue: TPayload) => TPayload;
  };
}

/**
 * Create the function which declares the calls on the opened projects of a designer.
 *
 * As with createSocketCall, the action creators give a promise of the result when dispatched.
 *
 * With an action of the slice instead of a type, the edit is optimistic: the slice applies it right away,
 * without waiting for the server, even if the call is delayed.
 */
export function createProjectCallFactory(getOpenedProject: (state: AppState, tabId: string) => OpenedProjectBase) {
  return <TPayload, TServiceResult = void, TResult = TServiceResult>(typeOrAction: string | PayloadActionCreator<TPayload>, { mapper, resultMapper, debounce }: ProjectCallOptions<TPayload, TServiceResult, TResult>) => {
    const optimistic = typeof typeOrAction !== 'string';
    const type = optimistic ? typeOrAction.type : typeOrAction;

    return (payload: TPayload): AppThunk<Promise<TResult>> => (dispatch, getState) => {
      dispatch({ type, payload });

      const send = async (payload: TPayload): Promise<TResult> => {
        const { tabId, callData } = mapper(payload);
        const openedProject = getOpenedProject(getState(), tabId);
        if (!openedProject) {
          throw new Error(`No opened project on tab '${tabId}'`);
        }

        const { notifierId } = openedProject;

        try {
          const result = await socket.call('project-manager/call-opened', { notifierId, callData });
          return resultMapper ? resultMapper(result) : result;
        } catch (error) {
          if (optimistic) {
            dispatch(optimisticEditFailed({ tabId }));
          }

          throw error;
        }
      };

      return reportFailure(dispatch, async () => {
        const { tabId } = mapper(payload);

        if (!debounce) {
          flushProjectCalls(tabId);
          return await send(payload);
        }

        const { keyBuilder, valueMerger } = debounce;
        return await debouncer.push(tabId, { key: `${type}$${keyBuilder(payload)}`, payload, merge: valueMerger, send });
      });
    };
  };
}

/**
 * Send now the delayed call of the tab, if there is one.
 */
export function flushProjectCalls(tabId: string) {
  debouncer.flush(tabId);
}
