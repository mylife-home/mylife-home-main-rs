import type * as shared from '../../api/online';
import { setNotification, clearNotification, pushUpdates } from './slice';
import { hasOnlineInstancesViewTab, getNotifierId } from './selectors';
import { Update, SetUpdate, ClearUpdate } from './types';
import { createNotifier } from '../common/notifier';

export default createNotifier({
  notificationType: 'online/instance-info',
  startNotifierService: 'online/start-notify-instance-info',
  stopNotifierService: 'online/stop-notify-instance-info',
  getNotifierId,
  hasTypedTab: hasOnlineInstancesViewTab,
  setNotification,
  clearNotification,
  applyUpdates: pushUpdates,
  parseUpdate: parseUpdate,
});

function parseUpdate(updateData: shared.UpdateInstanceInfoData): Update {
  switch (updateData.operation) {
    case 'set': {
      return { type: 'set', instanceName: updateData.instanceName, data: updateData.data } as SetUpdate;
    }
    
    case 'clear':
      return { type: 'clear', instanceName: updateData.instanceName, timestamp: Date.now() } as ClearUpdate;

    default:
      throw new Error(`Unsupported server operation: ${(updateData as any).operation}`);
  }
}
