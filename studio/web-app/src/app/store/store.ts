import { configureStore } from '@reduxjs/toolkit';
import { createLogger } from 'redux-logger';
import { listenerMiddleware } from './common/listeners';
import { socket } from './common/socket';

import reducer from './reducer';
import connectSocketStatus from './status/socket-events';
import projectsListNotifier from './projects-list/notifier';
import onlineStatusNotifier from './online-status/notifier';
import onlineLogsNotifier from './online-logs/notifier';
import onlineHistoryNotifier from './online-history/notifier';
import onlineInstancesViewNotifier from './online-instances-view/notifier';
import onlineComponentsViewNotifier from './online-components-view/notifier';
import gitNotifier from './git/notifier';
import coreDesignerConnection from './core-designer/connection';
import uiDesignerConnection from './ui-designer/connection';

const notifiers = [
  projectsListNotifier,
  onlineStatusNotifier,
  onlineLogsNotifier,
  onlineHistoryNotifier,
  onlineInstancesViewNotifier,
  onlineComponentsViewNotifier,
  gitNotifier,
];

const projectConnections = [
  coreDesignerConnection,
  uiDesignerConnection,
];

export const store = configureStore({
  reducer,
  devTools: import.meta.env.DEV,
  middleware: (getDefaultMiddleware) => {
    // The state holds dates and errors, and is too large to be walked through on each action
    const middleware = getDefaultMiddleware({ serializableCheck: false, immutableCheck: false })
      .prepend(listenerMiddleware.middleware);

    return import.meta.env.DEV ? middleware.concat(createLogger()) : middleware;
  },
});

connectSocketStatus(store);

for (const notifier of notifiers) {
  notifier.connect(store);
}

for (const connection of projectConnections) {
  connection.connect(store);
}

// Once everything is listening, so that nothing misses the first event
socket.connect();
