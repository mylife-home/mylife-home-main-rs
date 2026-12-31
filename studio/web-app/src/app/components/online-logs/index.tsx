import { FunctionComponent, useMemo, useState } from 'react';
import { useSelector } from 'react-redux';

import { styled } from '@mui/material/styles';
import Divider from '@mui/material/Divider';

import { matchTextFilter } from '../lib/text-filter';
import { useAppDispatch } from '../lib/use-app-dispatch';
import { downloadLogs } from '../../store/online-logs/download';
import { getItems } from '../../store/online-logs/selectors';
import { clearLogItems } from '../../store/online-logs/slice';
import Criteria, { CriteriaDefinition } from './criteria';
import List from './list';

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
  instance: '',
  name: '',
  message: '',
  levels: [],
};

const OnlineLogs: FunctionComponent = () => {
  const dispatch = useAppDispatch();
  const [criteria, setCriteria] = useState(defaultCriteria);
  const { items, levelCounts } = useData(criteria);

  return (
    <Root>
      <Criteria
        criteria={criteria}
        onChange={changes => setCriteria(prevState => ({ ...prevState, ...changes }))}
        levelCounts={levelCounts}
        count={items.length}
        onClear={() => dispatch(clearLogItems())}
        onDownload={type => downloadLogs(type, items)}
      />

      <Divider />

      <List items={items} />
    </Root>
  );
};

export default OnlineLogs;

function useData({ instance, name, message, levels }: CriteriaDefinition) {
  const all = useSelector(getItems);

  const matching = useMemo(() => all.filter(item =>
    (!instance || matchTextFilter(item.instanceName, instance)) &&
    (!name || matchTextFilter(item.name, name)) &&
    (!message || matchTextFilter(item.msg, message) || (!!item.err && matchTextFilter(item.err.message, message)))
  ), [all, instance, name, message]);

  const levelCounts = useMemo(() => {
    const counts = new Map<number, number>();
    for (const { level } of matching) {
      counts.set(level, (counts.get(level) ?? 0) + 1);
    }

    return counts;
  }, [matching]);

  const items = useMemo(() => levels.length ? matching.filter(item => levels.includes(item.level)) : matching, [matching, levels]);

  return { items, levelCounts };
}
