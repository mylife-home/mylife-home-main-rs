import { AnyAction, configureStore } from '@reduxjs/toolkit';
import { createLogger } from 'redux-logger';
import { createEpicMiddleware } from 'redux-observable';
import { asyncActionMiddleware } from './common/async-action';
import { listenerMiddleware } from './common/listeners';
import { socket } from './common/socket';

import rootEpic from './epics';
import reducer from './reducer';
import connectSocketStatus from './status/socket-events';
import projectsListNotifier from './projects-list/notifier';
import onlineStatusNotifier from './online-status/notifier';
import onlineLogsNotifier from './online-logs/notifier';
import onlineHistoryNotifier from './online-history/notifier';
import onlineInstancesViewNotifier from './online-instances-view/notifier';
import onlineComponentsViewNotifier from './online-components-view/notifier';
import gitNotifier from './git/notifier';
import { AppState } from './types';

const notifiers = [
  projectsListNotifier,
  onlineStatusNotifier,
  onlineLogsNotifier,
  onlineHistoryNotifier,
  onlineInstancesViewNotifier,
  onlineComponentsViewNotifier,
  gitNotifier,
];

const epicMiddleware = createEpicMiddleware<AnyAction, AnyAction, AppState>();

export const store = configureStore({
  reducer,
  devTools: import.meta.env.DEV,
  middleware: (getDefaultMiddleware) => {
    // The state holds dates and errors, and is too large to be walked through on each action
    const middleware = getDefaultMiddleware({ serializableCheck: false, immutableCheck: false })
      .prepend(listenerMiddleware.middleware)
      .concat(asyncActionMiddleware, epicMiddleware);

    return import.meta.env.DEV ? middleware.concat(createLogger()) : middleware;
  },
});

epicMiddleware.run(rootEpic);

connectSocketStatus(store);

for (const notifier of notifiers) {
  notifier.connect(store);
}

// Once everything is listening, so that nothing misses the first event
socket.connect();
