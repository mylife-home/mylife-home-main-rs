import type { GitStatusNotification } from '../../api/git';
import { createNotifier } from '../common/notifier';
import { setNotification, clearNotification, setStatus } from './actions';
import { getNotifierId } from './selectors';
import { GitStatus } from './types';

export default createNotifier({
  notificationType: 'git/status',
  startNotifierService: 'git/start-notify',
  stopNotifierService: 'git/stop-notify',
  getNotifierId,
  hasTypedTab: () => true, // on status bar, always present
  setNotification,
  clearNotification,
  applyUpdates,
  parseUpdate,
});

function applyUpdates(updates: GitStatus[]) {
  // Only the last one is relevant anyway
  const update = updates.pop();
  return setStatus(update);
}

function parseUpdate(update: GitStatusNotification): GitStatus {
  return update.status;
}
