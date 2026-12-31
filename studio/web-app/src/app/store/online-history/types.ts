export type HistoryItem = InstanceHistoryItem | ComponentHistoryItem | StateHistoryItem;
export type HistoryItemType = HistoryItem['type'];

interface BaseHistoryItem {
  id: number; // grows with time
  timestamp: number;
  instanceName: string;
}

export interface InstanceHistoryItem extends BaseHistoryItem {
  type: 'instance-set' | 'instance-clear';
}

export interface ComponentHistoryItem extends BaseHistoryItem {
  type: 'component-set' | 'component-clear';
  componentId: string;
  values: ArrivalValue[]; // received with the arrival, ordered by name
}

export interface ArrivalValue {
  name: string;
  value: any;
}

export interface StateHistoryItem extends BaseHistoryItem {
  type: 'state-set';
  componentId: string;
  stateName: string;
  value: any;
  previous: StateValue | null; // null for the first value known
}

export interface StateValue {
  value: any;
  changedAt: number;
  receivedAt: number; // after changedAt if the same value was received again
}

/** What is known of a component after the last item */
export interface ComponentStatus {
  arrival: { id: number; timestamp: number } | null; // null if it arrived before the history
  states: { [name: string]: StateValue };
}

export interface History {
  nextId: number;
  items: HistoryItem[]; // the newest last
  components: { [key: string]: ComponentStatus }; // by instance:component
}

export interface OnlineHistoryState extends History {
  notifierId: string | null;
}
