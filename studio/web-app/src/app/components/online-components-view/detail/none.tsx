import { FunctionComponent } from 'react';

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
