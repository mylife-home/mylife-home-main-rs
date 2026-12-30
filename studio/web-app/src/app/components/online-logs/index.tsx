import { FunctionComponent, useMemo, useState } from 'react';
import { styled } from '@mui/material/styles';
import { useSelector } from 'react-redux';
import { isMatch } from 'matcher';

import { useAction } from '../lib/use-actions';
import { downloadFile } from '../../store/online-logs/slice';
import { getItems } from '../../store/online-logs/selectors';
import Criteria, { CriteriaDefinition } from './criteria';
import Console from './console';
import Table from './table';

const Root = styled('div')({
  position: 'absolute',
  left: 0,
  right: 0,
  top: 0,
  bottom: 0,
  display: 'flex',
  flexDirection: 'column',

  // The console or the table
  '& > :last-child': {
    flex: 1,
  },
});

const defaultCriteria: CriteriaDefinition = {
  name: null,
  instance: null,
  message: null,
  error: null,
  levelMin: null,
  levelMax: null,
  display: 'console',
};

const OnlineLogs: FunctionComponent = () => {
  const [criteria, setCriteria] = useState(defaultCriteria);
  const data = useData(criteria);
  const download = useAction(downloadFile);

  return (
    <Root>
      <Criteria criteria={criteria} setCriteria={setCriteria} onDownload={type => download({ type })}/>

      {criteria.display === 'console' && (
        <Console data={data} />
      )}

      {criteria.display === 'table' && (
        <Table data={data} />
      )}
    </Root>
  );
};

export default OnlineLogs;

function useConnect() {
  return {
    data: useSelector(getItems)
  };
}

function useData({ name, instance, message, error, levelMin, levelMax }: CriteriaDefinition) {
  const { data } = useConnect();

  return useMemo(() => {
    let items = data;

    if (name) {
      items = items.filter(item => isMatch(item.name, name));
    }

    if (instance) {
      items = items.filter(item => isMatch(item.instanceName, instance));
    }

    if (message) {
      items = items.filter(item => isMatch(item.msg, message));
    }
    
    if (error !== null) {
      items = items.filter(item => !!item.err === error);
    }

    if (levelMin !== null) {
      items = items.filter(item => item.level >= levelMin);
    }

    if (levelMax !== null) {
      items = items.filter(item => item.level <= levelMax);
    }

    return items;
  }, [data, name, instance, message, error, levelMin, levelMax]);
}
