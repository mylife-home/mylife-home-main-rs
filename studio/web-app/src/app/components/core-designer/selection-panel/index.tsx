import { FunctionComponent, useMemo } from 'react';
import { useSelector } from 'react-redux';
import { styled } from '@mui/material/styles';
import Box from '@mui/material/Box';

import { useTabSelector } from '../../lib/use-tab-selector';
import QuickAccess from '../../lib/quick-access';
import { useSelectComponent } from '../selection';
import Component from './component';
import Binding from './binding';
import Multiple from './multiple';
import { getComponentIds, getComponentsMap, getSelectionType } from '../../../store/core-designer/selectors';

const SelectionPanel: FunctionComponent = () => {
  const selectComponent = useSelectComponent();
  const componentsIds = useTabSelector(getComponentIds);
  const componentsMap = useSelector(getComponentsMap);

  const list = useMemo(() => componentsIds.map(id => {
    const component = componentsMap[id];
    return { id, label: component.componentId };
  }), [componentsIds, componentsMap]);

  return (
    <Box sx={{ display: 'flex', flexDirection: 'column' }}>
      <QuickAccess sx={{ m: 2 }} list={list} onSelect={selectComponent} />
      <Display />
    </Box>
  );
};

export default SelectionPanel;

const DisplayDispatcher: FunctionComponent<{ className?: string; }> = ({ className }) => {
  const type = useTabSelector(getSelectionType);

  switch (type) {
    case 'binding':
      return (
        <Binding className={className} />
      );

    case 'component':
      return (
        <Component className={className} />
      );

    case 'components':
      return (
        <Multiple className={className} />
      );

    default:
      return null;
  }
};

const Display = styled(DisplayDispatcher)({
  flex: 1,
  overflow: 'auto',
});
