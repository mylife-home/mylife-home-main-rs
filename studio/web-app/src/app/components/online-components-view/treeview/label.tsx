import { FunctionComponent } from 'react';
import { keyframes, styled } from '@mui/material/styles';
import Typography from '@mui/material/Typography';

import { NodeType, ICONS_BY_TYPE } from '../common';

const flash = keyframes({
  '0%': {
    backgroundColor: 'none',
    color: 'inherit',
  },
  '25%': {
    backgroundColor: 'rgba(0,0,0,0.5)',
  },
  '50%': {
    backgroundColor: 'rgba(0,0,0,0.5)',
  },
  '100%': {
    backgroundColor: 'none',
    color: 'inherit',
  }
});

export const LabelContainer = styled('div')(({ theme }) => ({
  display: 'flex',

  '& > svg': {
    marginRight: theme.spacing(3),
  },

  '& > .MuiTypography-root': {
    marginRight: theme.spacing(1),
  },
}));

export const LabelIcon: FunctionComponent<{ type: NodeType }> = ({ type }) => {
  const Icon = ICONS_BY_TYPE[type];
  return <Icon />;
};

export const LabelPart = styled(Typography, { shouldForwardProp: (prop) => prop !== 'flashing' && prop !== 'bold' })<{ flashing?: boolean; bold?: boolean }>(({ flashing, bold }) => ({
  fontWeight: bold ? 'bold' : undefined,
  animation: flashing ? `${flash} 0.5s` : undefined,
}));
