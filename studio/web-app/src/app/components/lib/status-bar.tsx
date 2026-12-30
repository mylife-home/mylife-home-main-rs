import { FunctionComponent, PropsWithChildren } from 'react';
import { styled } from '@mui/material/styles';

import Toolbar from '@mui/material/Toolbar';
import Button from '@mui/material/Button';

const STATUS_HEIGHT = 24;

const StatusBarRoot = styled(Toolbar)(({ theme }) => ({
  minHeight: STATUS_HEIGHT,
  height: STATUS_HEIGHT,

  backgroundColor: theme.palette.primary.main,
  color: theme.palette.primary.contrastText,

  '&& > *': {
    marginLeft: theme.spacing(4),
    marginRight: theme.spacing(4),
  },
}));

const StatusBar: FunctionComponent<PropsWithChildren> = ({ children }) => (
  <StatusBarRoot disableGutters>
    {children}
  </StatusBarRoot>
);

export default StatusBar;

export const StatusSeparator = styled('div')({
  flex: 1,
});

export const StatusItem = styled('div')({
  display: 'flex',
  alignItems: 'center',
  height: '100%',
});

export const StatusButton: FunctionComponent<PropsWithChildren<{ onClick?: () => void; }>> = ({ onClick, children }) => (
  <Button color="inherit" onClick={onClick} sx={{ textTransform: 'none' }}>
    {children}
  </Button>
);
