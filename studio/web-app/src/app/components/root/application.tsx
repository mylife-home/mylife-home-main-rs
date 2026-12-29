import React, { FunctionComponent } from 'react';
import { ThemeProvider } from '@mui/material/styles';
import CssBaseline from '@mui/material/CssBaseline';
import { DndProvider } from 'react-dnd';
import { HTML5Backend } from 'react-dnd-html5-backend';

import StoreProvider from '../lib/store-provider';
import { theme } from '../lib/theme';
import DialogProvider from '../dialogs/provider';
import Layout from './layout';

import { store } from '../../store/store';
import { newTab } from '../../store/tabs/actions';
import { TabType } from '../../store/tabs/types';

store.dispatch(newTab({
  id: 'start-page',
  type: TabType.START_PAGE,
  title: 'Démarrage',
  closable: false,
  data: null
}));

const Application: FunctionComponent = () => (
  <StoreProvider>
    <ThemeProvider theme={theme}>
      <CssBaseline />

      <DndProvider backend={HTML5Backend}>
        <DialogProvider>
          <Layout />
        </DialogProvider>
      </DndProvider>
    </ThemeProvider>
  </StoreProvider>
);

export default Application;
