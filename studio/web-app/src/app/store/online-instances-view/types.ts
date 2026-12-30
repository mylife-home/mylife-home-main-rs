import type { InstanceInfo } from '../../api/online';

export { InstanceInfo }

export interface OnlineInstancesViewState {
  notifierId: string | null;
  instances: { [name: string]: InstanceInfo };
}

export interface NamedInstanceInfo extends InstanceInfo {
  instanceName: string;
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
}
