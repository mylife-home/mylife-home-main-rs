import type { HistoryRecord } from '../../api/online';
import type { ArrivalValue, History, HistoryItem, StateHistoryItem } from './types';

const ARRIVAL_DELAY = 5000; // ms

export const EMPTY_HISTORY: History = { nextId: 1, items: [], components: {} };

/**
 * Add the records at the end, and keep the newest items.
 *
 * - Each state change is linked to the previous value.
 * - The first values of a component which arrives are put on its arrival, not in items.
 */
export function addRecords(history: History, records: HistoryRecord[], maxItems: number): History {
  let { nextId } = history;
  const items = [...history.items];
  const components = { ...history.components };

  for (const record of records) {
    const { timestamp, instanceName } = record;

    switch (record.type) {
      case 'instance-set':
      case 'instance-clear':
        items.push({ id: nextId++, type: record.type, timestamp, instanceName });
        break;

      case 'component-set': {
        const id = nextId++;
        items.push({ id, type: record.type, timestamp, instanceName, componentId: record.componentId, values: [] });
        components[`${instanceName}:${record.componentId}`] = { arrival: { id, timestamp }, states: {} };
        break;
      }

      case 'component-clear':
        items.push({ id: nextId++, type: record.type, timestamp, instanceName, componentId: record.componentId, values: [] });
        delete components[`${instanceName}:${record.componentId}`];
        break;

      case 'state-set': {
        const { componentId, stateName, stateValue: value } = record;
        const key = `${instanceName}:${componentId}`;
        const component = components[key] ?? { arrival: null, states: {} };
        const previous = component.states[stateName] ?? null;
        const changedAt = previous && previous.value === value ? previous.changedAt : timestamp;
        components[key] = { ...component, states: { ...component.states, [stateName]: { value, changedAt, receivedAt: timestamp } } };

        const { arrival } = component;
        const isArrival = !previous && !!arrival && timestamp - arrival.timestamp <= ARRIVAL_DELAY;

        if (!isArrival || !addArrivalValue(items, arrival.id, { name: stateName, value })) {
          items.push({ id: nextId++, type: record.type, timestamp, instanceName, componentId, stateName, value, previous });
        }

        break;
      }
    }
  }

  return { nextId, items: items.slice(-maxItems), components };
}

/** False if the arrival is not in the items anymore */
function addArrivalValue(items: HistoryItem[], arrivalId: number, value: ArrivalValue) {
  // It is one of the last items
  for (let index = items.length - 1; index >= 0; --index) {
    const item = items[index];
    if (item.id === arrivalId && item.type === 'component-set') {
      const values = [...item.values, value].sort((a, b) => a.name < b.name ? -1 : 1);
      items[index] = { ...item, values };
      return true;
    }
  }

  return false;
}

/** The value was received again, without a change */
export function isUnchanged({ value, previous }: StateHistoryItem) {
  return !!previous && previous.value === value;
}
