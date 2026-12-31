import { UnknownAction, isAnyOf } from '@reduxjs/toolkit';
import type { Notification } from '../../api/protocol';
import { AppState, AppStore } from '../types';
import { closeTab, newTab } from '../tabs/slice';
import { online, setError } from '../status/slice';
import { isOnline } from '../status/selectors';
import { Batcher } from './batcher';
import { createCoalescedTask } from './coalesced-task';
import { listenerMiddleware } from './listeners';
import { socket } from './socket';

const BATCH_DELAY = 100;

interface Parameters<TUpdateData, TUpdate> {
  // defines
  notificationType: string;
  startNotifierService: string;
  stopNotifierService: string;

  // selectors
  getNotifierId: (state: AppState) => string | null;
  hasTypedTab: (state: AppState) => boolean;

  // action creators
  setNotification: (notifierId: string) => UnknownAction;
  clearNotification: () => UnknownAction;
  applyUpdates: (updates: TUpdate[]) => UnknownAction;

  // parse
  parseUpdate: (updateData: TUpdateData) => TUpdate | TUpdate[];
}

/**
 * Create a notifier shared by all the tabs of a type.
 *
 * It runs on the server while the studio is online with at least one of these tabs opened.
 */
export function createNotifier<TUpdateData, TUpdate>({ notificationType, startNotifierService, stopNotifierService, getNotifierId, hasTypedTab, setNotification, clearNotification, applyUpdates, parseUpdate }: Parameters<TUpdateData, TUpdate>) {
  return {
    /** Follow the tabs and the connection, and feed the store with the updates. */
    connect({ dispatch, getState }: AppStore) {
      const batcher = new Batcher<TUpdate>(BATCH_DELAY, updates => dispatch(applyUpdates(updates)));

      const synchronize = createCoalescedTask(async () => {
        try {
          const connected = isOnline(getState());
          const wanted = connected && hasTypedTab(getState());
          const notifierId = getNotifierId(getState());

          if (wanted && !notifierId) {
            const result = await socket.call<{ notifierId: string; }>(startNotifierService, null);
            dispatch(setNotification(result.notifierId));
          } else if (!wanted && notifierId) {
            if (connected) {
              await socket.call(stopNotifierService, { notifierId });
            }
            batcher.clear(); // else the last updates would be applied on the cleared store
            dispatch(clearNotification());
          }
        } catch (error) {
          dispatch(setError(error));
        }
      });

      const handleNotification = ({ notifierType, notifierId, data }: Notification) => {
        if (notifierType !== notificationType || notifierId !== getNotifierId(getState())) {
          return;
        }

        try {
          const updates = parseUpdate(data);
          for (const update of Array.isArray(updates) ? updates : [updates]) {
            batcher.add(update);
          }
        } catch (error) {
          dispatch(setError(error));
        }
      };

      listenerMiddleware.startListening({ matcher: isAnyOf(newTab, closeTab, online), effect: synchronize });
      socket.onNotification(handleNotification);
    },
  };
}
