import { FunctionComponent, useCallback } from 'react';
import { useSelector } from 'react-redux';
import { styled } from '@mui/material/styles';

import { useAppDispatch } from '../../lib/use-app-dispatch';
import { Container, Title } from '../../lib/main-view-layout';
import { ProjectIcon } from '../../lib/icons';
import { useTabPanelId } from '../../lib/tab-panel';
import { AppState } from '../../../store/types';
import { getDefaultWindow } from '../../../store/ui-designer/selectors';
import { setDefaultWindow } from '../../../store/ui-designer/actions';
import { type DefaultWindow } from '../../../store/ui-designer/types';
import WindowSelector from './common/window-selector';
import { Group, Item } from '../../lib/properties-layout';

const Content = styled('div')({
  position: 'absolute',
  left: 0,
  width: 450,
  top: 0,
  bottom: 0,

  display: 'flex',
  flexDirection: 'column',
});

const Project: FunctionComponent = () => {
  const { defaultWindow, updateDefaultWindow } = useProjectConnect();

  return (
    <Container title={<Title text="Projet" icon={ProjectIcon} />}>
      <Content>
        <Group title={'Fenêtre par défaut'}>
          <Item title={'Desktop'}>
            <WindowSelector value={defaultWindow.desktop} onChange={(id) => updateDefaultWindow('desktop', id)} />
          </Item>
          <Item title={'Mobile'}>
            <WindowSelector value={defaultWindow.mobile} onChange={(id) => updateDefaultWindow('mobile', id)} />
          </Item>
        </Group>
      </Content>
    </Container>
  );
};

export default Project;

function useProjectConnect() {
  const tabId = useTabPanelId();
  const defaultWindow = useSelector((state: AppState) => getDefaultWindow(state, tabId));
  const dispatch = useAppDispatch();

  const updateDefaultWindow = useCallback(
    (type: string, windowId: string | null) => {
      const newDefaultWindow: DefaultWindow = { ...defaultWindow, [type]: windowId };
      dispatch(setDefaultWindow({ tabId, defaultWindow: newDefaultWindow }));
    },
    [defaultWindow, dispatch]
  );

  return { defaultWindow, tabId, updateDefaultWindow };
}
