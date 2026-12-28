import { asyncScheduler, from, Observable } from 'rxjs';
import { observeOn } from 'rxjs/operators';
import type { Notification } from '../../api/protocol';
import { socket as plainSocket } from './socket';

// The socket as the epics consume it
export const socket = {
  notifications() {
    return new Observable<Notification>(subscriber =>
      plainSocket.onNotification(notification => subscriber.next(notification))
    ).pipe(observeOn(asyncScheduler));
  },

  call(service: string, payload: unknown) {
    return from(plainSocket.call(service, payload));
  },
};
