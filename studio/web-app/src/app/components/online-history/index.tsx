import { FunctionComponent, useMemo, useState } from 'react';
import { styled } from '@mui/material/styles';
import { useSelector } from 'react-redux';

import { AppState } from '../../store/types';
import { CriteriaDefinition } from '../../store/online-history/types';
import { makeGetFilteredItemsIds } from '../../store/online-history/selectors';
import Criteria from './criteria';
import List from './list';

const Root = styled('div')({
  position: 'absolute',
  left: 0,
  right: 0,
  top: 0,
  bottom: 0,
  display: 'flex',
  flexDirection: 'column',

  // The list
  '& > :last-child': {
    flex: 1,
  },
});

const defaultCriteria: CriteriaDefinition = {
  types: null,
  instance: null,
  component: null,
  state: null,
};

const OnlineHistory: FunctionComponent = () => {
  const [criteria, setCriteria] = useState(defaultCriteria);
  const itemsIds = useData(criteria);

  return (
    <Root>
      <Criteria criteria={criteria} setCriteria={setCriteria} />
      <List itemsIds={itemsIds} />
    </Root>
  );
};

export default OnlineHistory;

function useData(criteria: CriteriaDefinition) {
  const getFilteredItemsIds = useMemo(() => makeGetFilteredItemsIds(), []);
  return useSelector((state: AppState) => getFilteredItemsIds(state, criteria));
}
