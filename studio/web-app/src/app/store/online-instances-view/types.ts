import type { InstanceInfo } from '../../api/online';

export { InstanceInfo }

export interface OnlineInstancesViewState {
  notifierId: string | null;
  instances: { [name: string]: InstanceInfo };
  offlineSince: { [name: string]: number }; // timestamp, only for the instances which went offline
}

export interface NamedInstanceInfo extends InstanceInfo {
  instanceName: string;
  offlineSince: number | null; // null if online
}

export interface Update {
  type: 'set' | 'clear';
  instanceName: string;
}

export interface SetUpdate extends Update {
  type: 'set';
  data: InstanceInfo;
}

export interface ClearUpdate extends Update {
  type: 'clear';
  timestamp: number;
}
