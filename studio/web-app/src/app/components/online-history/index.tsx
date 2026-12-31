import { FunctionComponent, useCallback, useMemo, useState } from 'react';
import { useSelector } from 'react-redux';

import { styled } from '@mui/material/styles';
import Divider from '@mui/material/Divider';

import { findOption, listOptions } from '../lib/criteria-options';
import { matchTextFilter } from '../lib/text-filter';
import { isUnchanged } from '../../store/online-history/history';
import { getItems } from '../../store/online-history/selectors';
import { HistoryItem } from '../../store/online-history/types';
import Criteria, { CriteriaDefinition, CriteriaOptions } from './criteria';
import List, { ListTarget } from './list';
import { getSubject, Subject } from './types';

const Root = styled('div')({
  position: 'absolute',
  left: 0,
  right: 0,
  top: 0,
  bottom: 0,
  display: 'flex',
  flexDirection: 'column',
});

const defaultCriteria: CriteriaDefinition = {
  text: '',
  instance: null,
  component: null,
  subjects: [],
  unchanged: false,
};

const OnlineHistory: FunctionComponent = () => {
  const [selectedCriteria, setCriteria] = useState(defaultCriteria);
  const { criteria, options, subjectCounts, items } = useData(selectedCriteria);

  // Replaces the other filters
  const handleSelect = useCallback((target: ListTarget) => {
    setCriteria(({ unchanged }) => ({ ...defaultCriteria, unchanged, ...target }));
  }, []);

  return (
    <Root>
      <Criteria
        criteria={criteria}
        onChange={changes => setCriteria(prevState => ({ ...prevState, ...changes }))}
        options={options}
        subjectCounts={subjectCounts}
        count={items.length}
      />

      <Divider />

      <List items={items} onSelect={handleSelect} />
    </Root>
  );
};

export default OnlineHistory;

function useData(selectedCriteria: CriteriaDefinition) {
  const all = useSelector(getItems);

  return useMemo(() => {
    const { text, subjects, unchanged } = selectedCriteria;

    // An option can disappear with its last item
    const instances = listOptions(all.map(item => item.instanceName));
    const instance = findOption(instances, selectedCriteria.instance);
    const components = listOptions(all.filter(item => !instance || item.instanceName === instance).map(item => 'componentId' in item ? item.componentId : ''));
    const component = findOption(components, selectedCriteria.component);

    const matching = all.filter(item =>
      (unchanged || item.type !== 'state-set' || !isUnchanged(item)) &&
      (!instance || item.instanceName === instance) &&
      (!component || ('componentId' in item && item.componentId === component)) &&
      (!text || getTexts(item).some(value => matchTextFilter(value, text)))
    );

    const subjectCounts = new Map<Subject, number>();
    for (const { type } of matching) {
      const subject = getSubject(type);
      subjectCounts.set(subject, (subjectCounts.get(subject) ?? 0) + 1);
    }

    const criteria: CriteriaDefinition = { text, instance, component, subjects, unchanged };
    const options: CriteriaOptions = { instances, components };
    const items = matching.filter(item => !subjects.length || subjects.includes(getSubject(item.type))).reverse(); // the newest first

    return { criteria, options, subjectCounts, items };
  }, [all, selectedCriteria]);
}

function getTexts(item: HistoryItem) {
  switch (item.type) {
    case 'instance-set':
    case 'instance-clear':
      return [item.instanceName];
    case 'component-set':
    case 'component-clear':
      return [item.instanceName, item.componentId, ...item.values.map(({ name }) => name)];
    case 'state-set':
      return [item.instanceName, item.componentId, item.stateName];
  }
}
