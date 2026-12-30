import { FunctionComponent, useState, useEffect } from 'react';

import { styled } from '@mui/material/styles';
import Box from '@mui/material/Box';
import Tabs from '@mui/material/Tabs';
import Tab from '@mui/material/Tab';
import Divider from '@mui/material/Divider';

import { ComponentMoveProvider } from './component-move';
import { ViewInfoProvider } from './drawing/view-info';
import { CanvasThemeProvider } from './drawing/theme';
import SplitPane from '../lib/split-pane';
import { useTabSelector } from '../lib/use-tab-selector';
import TemplateSelector from './template-selector';
import ZoomSlider from './zoom-slider';
import MiniView from './mini-view';
import MainView from './main-view';
import SelectionPanel from './selection-panel';
import Toolbox from './toolbox';
import TemplateExports from './template-exports';
import Actions from './actions';
import { getActiveTemplateId } from '../../store/core-designer/selectors';

const SideBar = styled('div')({
  display: 'flex',
  flexDirection: 'column',
  height: '100%',
});

const SideBarTabs = styled(Tabs)({
  '& .MuiTab-root': {
    minWidth: 0,
  },
});

// The content fills the panel
const SideBarPanel = styled('div')({
  position: 'relative',
  height: '100%',

  '&& > *': {
    position: 'absolute',
    left: 0,
    right: 0,
    top: 0,
    bottom: 0,
  },
});

const enum SideBarTabValues {
  SELECTION = 'selection',
  TOOLBOX = 'toolbox',
  EXPORTS = 'exports',
};

const CoreDesigner: FunctionComponent = () => {
  const [sideBarTab, setSideBarTab] = useState(SideBarTabValues.SELECTION);
  const activeViewId = useTabSelector(getActiveTemplateId);
  const showExports = !!activeViewId;

  // On view change reset selected tab
  useEffect(() => {
    setSideBarTab(SideBarTabValues.SELECTION);
  }, [activeViewId]);

  // Note: the useEffect will be applied AFTERWARD, so the tabs will be in an inconsistent state when we go from template/exports to main view
  let activeTab = sideBarTab;
  if (activeTab === SideBarTabValues.EXPORTS && !showExports) {
    activeTab = SideBarTabValues.SELECTION;
  }

  return (
    <CanvasThemeProvider>
      <ViewInfoProvider>
        <ComponentMoveProvider>
          <SplitPane defaultSize={450} minSize={300}>

            <SideBar>

              <TemplateSelector />

              <Divider />

              <Box sx={{ mt: 3, mx: 3 }}>
                <MiniView />
                <ZoomSlider />
              </Box>

              <Divider />

              <SideBarTabs value={activeTab} onChange={(e, value) => setSideBarTab(value)} textColor='primary' indicatorColor='primary' variant='fullWidth'>
                <Tab label='Sélection' value={SideBarTabValues.SELECTION} />
                <Tab label='Boîte à outils' value={SideBarTabValues.TOOLBOX} />
                {showExports && (
                  <Tab label='Exports' value={SideBarTabValues.EXPORTS} />
                )}
              </SideBarTabs>

              <SideBarPanel role='tabpanel' hidden={sideBarTab !== SideBarTabValues.SELECTION}>
                <SelectionPanel />
              </SideBarPanel>

              <SideBarPanel role='tabpanel' hidden={sideBarTab !== SideBarTabValues.TOOLBOX}>
                <Toolbox />
              </SideBarPanel>
              
              {showExports && (
                <SideBarPanel role='tabpanel' hidden={sideBarTab !== SideBarTabValues.EXPORTS}>
                  <TemplateExports />
                </SideBarPanel>
              )}

              <Divider />

              <Actions />

            </SideBar>

            <MainView />

          </SplitPane>
        </ComponentMoveProvider>
      </ViewInfoProvider>
    </CanvasThemeProvider>
  );
};

export default CoreDesigner;
