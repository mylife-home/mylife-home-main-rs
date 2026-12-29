import type { Status } from '../../api/online';

export { Status };

export interface OnlineStatusState {
  notifierId: string;
  status: Status;
}
