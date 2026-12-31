import type { HistoryRecord } from '../../api/online';
import { setNotification, clearNotification, addHistoryRecords } from './slice';
import { hasOnlineHistoryTab, getNotifierId } from './selectors';
import { createNotifier } from '../common/notifier';

export default createNotifier({
  notificationType: 'online/history',
  startNotifierService: 'online/start-notify-history',
  stopNotifierService: 'online/stop-notify-history',
  getNotifierId,
  hasTypedTab: hasOnlineHistoryTab,
  setNotification,
  clearNotification,
  applyUpdates: addHistoryRecords,
  parseUpdate: (record: HistoryRecord) => record,
});
