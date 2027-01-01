import { FunctionComponent, PropsWithChildren, ReactNode } from 'react';
import { styled } from '@mui/material/styles';

import Toolbar from '@mui/material/Toolbar';
import Button from '@mui/material/Button';
import Tooltip from '@mui/material/Tooltip';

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

interface StatusButtonProps {
  onClick?: () => void;
  /** Draw attention, with the reason in a tooltip. */
  warning?: ReactNode;
}

export const StatusButton: FunctionComponent<PropsWithChildren<StatusButtonProps>> = ({ onClick, warning, children }) => (
  <Tooltip title={warning}>
    <Button color={warning ? 'warning' : 'inherit'} variant={warning ? 'contained' : 'text'} disableElevation onClick={onClick} sx={{ textTransform: 'none' }}>
      {children}
    </Button>
  </Tooltip>
);
