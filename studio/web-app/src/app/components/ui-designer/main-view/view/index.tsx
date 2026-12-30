import { FunctionComponent } from 'react';
import { useSelector } from 'react-redux';
import { styled } from '@mui/material/styles';

import { Container, Title } from '../../../lib/main-view-layout';
import { WindowIcon, TemplateIcon } from '../../../lib/icons';
import SplitPane from '../../../lib/split-pane';
import { AppState } from '../../../../store/types';
import { getWindow, getTemplate } from '../../../../store/ui-designer/selectors';
import { WindowActions } from '../common/window-actions';
import { TemplateActions } from '../common/template-actions';
import { ViewStateProvider } from './view-state';
import Canvas from './canvas';
import Toolbox from './toolbox';
import { SnapContextProvider } from './snap';

const TitleActions = styled('div')({
  display: 'flex',
  flexDirection: 'row',
  alignItems: 'center',
});

export const Window: FunctionComponent<{ id: string }> = ({ id }) => {
  const window = useSelector((state: AppState) => getWindow(state, id));

  return (
    <Container
      title={
        <>
          <Title text={`Fenêtre ${window.windowId}`} icon={WindowIcon} />

          <TitleActions>
            <WindowActions id={id} />
          </TitleActions>
        </>
      }
    >
      <SnapContextProvider>
        <ViewStateProvider viewType='window' viewId={id}>
          <SplitPane defaultSize={450} minSize={300} primary="second">
            <Canvas />
            <Toolbox />
          </SplitPane>
        </ViewStateProvider>
      </SnapContextProvider>
    </Container>
  );
};

export const Template: FunctionComponent<{ id: string }> = ({ id }) => {
  const template = useSelector((state: AppState) => getTemplate(state, id));

  return (
    <Container
      title={
        <>
          <Title text={`Template ${template.templateId}`} icon={TemplateIcon} />

          <TitleActions>
            <TemplateActions id={id} />
          </TitleActions>
        </>
      }
    >
      <SnapContextProvider>
        <ViewStateProvider viewType='template' viewId={id}>
          <SplitPane defaultSize={450} minSize={300} primary="second">
            <Canvas />
            <Toolbox />
          </SplitPane>
        </ViewStateProvider>
      </SnapContextProvider>
    </Container>
  );
};
