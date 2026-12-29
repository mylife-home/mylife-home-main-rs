import React, { FunctionComponent, createContext, useContext } from 'react';
import { makeStyles } from 'tss-react/mui';

import Box from '@mui/material/Box';
import { Title } from './layout';

const None: FunctionComponent = () => {
  return (
    <Box sx={{ p: 3 }}>
      <Title title='<Aucune sélection>' />
    </Box>
  );
};

export default None;
