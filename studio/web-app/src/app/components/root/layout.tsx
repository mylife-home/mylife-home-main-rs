import { FunctionComponent, useMemo } from 'react';
import { useSelector } from 'react-redux';
import { styled } from '@mui/material/styles';

import { useAppDispatch } from '../lib/use-app-dispatch';
import TabPanel from '../lib/tab-panel';
import Panel from './panel';
import Status from './status';

import { closeTab, activateTab, moveTab } from '../../store/tabs/slice';
import { getTabList, getSelectedTabId } from '../../store/tabs/selectors';

const Root = styled('div')({
  minHeight: '100vh',
  display: 'flex',
  flexDirection: 'column',
});

const MainPanel = styled(TabPanel)({
  flex: 1,
});

const Layout: FunctionComponent = () => {
  const { tabs, selectedId, closeTab, activateTab, moveTab } = useConnect();

  return (
    <Root>
      <MainPanel
        items={tabs}
        selectedId={selectedId}
        onClose={closeTab}
        onMove={moveTab}
        onSelect={activateTab}
        panelComponent={Panel}
      />

      <Status />
    </Root>
  );
};

export default Layout;

function useConnect() {
  const dispatch = useAppDispatch();
  return {
    tabs: useSelector(getTabList),
    selectedId: useSelector(getSelectedTabId),
    ...useMemo(() => ({
      closeTab: (id: string) => { dispatch(closeTab({ id })); },
      activateTab: (id: string) => { dispatch(activateTab({ id })); },
      moveTab: (id: string, position: number) => { dispatch(moveTab({ id, position })); },
    }), [dispatch])
  };
}
